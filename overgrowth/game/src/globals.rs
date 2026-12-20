//! External storage shared by game systems and SDK callbacks. A global here
//! has a single address process-wide. Never cache the pointee across engine
//! resets or manufacture a shared Rust reference to mutable storage.
//! Binding units check the storage sizes against the corresponding headers.

use crate::Ptr;

// Mutable storage formerly local to an engine translation unit. Restrict
// this to constant-initialized Copy types without constructors or cleanup.
// Like the original globals, callers must honor the respective thread
// and phase ownership. Accessors never return references with a Rust lifetime.
macro_rules! local {
    ($getter:ident, $ty:ty, $initial:expr) => {
        #[inline(always)]
        pub(super) unsafe extern "C" fn $getter() -> $crate::Ptr {
            static mut STORAGE: $ty = $initial;
            const _: () = {
                const fn plain<T: Copy>() {}
                plain::<$ty>();
            };
            (&raw mut STORAGE).cast()
        }
    };
}
pub(crate) use local;

macro_rules! global {
    ($getter:ident, $symbol:literal, $bytes:literal $(, $qualifier:ident)?) => {
        #[inline(always)]
        pub(crate) unsafe extern "C" fn $getter() -> Ptr {
            unsafe extern "C" {
                #[link_name = $symbol]
                static $($qualifier)? STORAGE: [u8; $bytes];
            }
            (&raw const STORAGE).cast_mut().cast()
        }
    };
}

pub(crate) unsafe extern "C" fn global_active_context_stack() -> Ptr {
    use crate::{OnceValue, view::records::WIDE};
    unsafe extern "C" fn finish(p: Ptr) {
        unsafe { WIDE.deque_release(p) }
    }
    static STACK: OnceValue<80> = OnceValue::new(Some(finish));
    unsafe { STACK.get(|p| WIDE.deque_init(p)) }
}
local!(global_alloc, [u64; 105], [0; 105]);
local!(global_always_draw_hotspot_connections, bool, false);
global!(global_animation_config, "animation_config", 9, mut);
pub(crate) use crate::view::globals::global_active_contexts;
pub(crate) use crate::view::globals::global_global_breakpoints;
local!(global_asdebugger_enabled, bool, false);
pub(crate) use crate::view::globals::global_asprofiler_active_contexts;
local!(global_asprofiler_enabled, bool, false);
local!(global_asundefinedsize, f32, -1.0);
local!(global_asundefinedsizei, i32, -1);
local!(global_break_on_script_change, bool, false);
pub(crate) use crate::internal::config::global_config;
local!(global_conversion_num, i32, 0);
pub(crate) static CORE_GAME_MOD_ID: i32 = -2;
#[inline]
pub(crate) fn global_core_game_mod_id() -> Ptr {
    (&raw const CORE_GAME_MOD_ID).cast_mut().cast()
}
local!(global_debug_line_info, [u8; 512], [0; 512]);
pub(crate) use crate::internal::config::global_default_config;
pub(crate) use crate::view::globals::global_circle_vert_vbo;
pub(crate) use crate::view::globals::global_texture_cache;
pub(crate) use crate::view::globals::global_vbo;
pub(crate) use crate::view::globals::global_vbo_2;
pub(crate) use crate::view::globals::global_wire_box_vbo;
pub(crate) use crate::view::globals::global_wire_cylinder_vbo;
pub(crate) use crate::view::globals::global_wire_sphere_vbo;
global!(global_display_error_mutex, "display_error_mutex", 40, mut);
global!(
    global_display_last_queued_error_mutex,
    "display_last_queued_error_mutex",
    40,
    mut
);
local!(global_draw_group_and_prefab_boxes, bool, true);
local!(global_instance, Ptr, crate::NULL);
pub(crate) use crate::view::globals::global_error_message_history;
pub(crate) use crate::view::globals::global_error_queue;
global!(global_error_queue_mutex, "error_queue_mutex", 40, mut);
pub(crate) use crate::view::globals::global_error_return;
pub(crate) use crate::view::globals::global_file_buf;
pub(crate) use crate::view::globals::global_file_index;
local!(
    global_font_path,
    Ptr,
    c"Data/Fonts/Lato-Regular.ttf".as_ptr().cast_mut().cast()
);
global!(global_g_cpu_zones, "_ZN11FrameTimers11g_cpu_zonesE", 1, mut);
global!(
    global_g_debug_groups,
    "_ZN11FrameTimers14g_debug_groupsE",
    1,
    mut
);
global!(global_g_on, "_ZN11FrameTimers4g_onE", 1, mut);
local!(global_g_albedo_only, bool, false);
pub(crate) use crate::graphics::text::lifetime::global_g_as_text_context;
local!(global_g_attrib_envobj_instancing_enabled, bool, true);
local!(global_g_attrib_envobj_instancing_support, bool, false);
local!(global_g_character_decals_enabled, bool, false);
local!(
    global_g_debug_runtime_disable_blood_surface_pre_draw,
    bool,
    false
);
local!(global_g_debug_runtime_disable_debug_draw, bool, false);
local!(
    global_g_debug_runtime_disable_debug_ribbon_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_decal_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_decal_object_pre_draw_frame,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_detail_object_surface_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_detail_object_surface_pre_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_dynamic_light_object_draw,
    bool,
    false
);
local!(global_g_debug_runtime_disable_env_object_draw, bool, false);
local!(
    global_g_debug_runtime_disable_env_object_draw_depth_map,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_env_object_draw_detail_object_instances,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_env_object_draw_instances,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_env_object_draw_instances_transparent,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_env_object_pre_draw_camera,
    bool,
    false
);
local!(global_g_debug_runtime_disable_flares_draw, bool, false);
local!(
    global_g_debug_runtime_disable_gpu_particle_field_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_group_pre_draw_camera,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_group_pre_draw_frame,
    bool,
    false
);
local!(global_g_debug_runtime_disable_hotspot_draw, bool, false);
local!(
    global_g_debug_runtime_disable_hotspot_pre_draw_frame,
    bool,
    false
);
local!(global_g_debug_runtime_disable_item_object_draw, bool, false);
local!(
    global_g_debug_runtime_disable_item_object_draw_depth_map,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_item_object_pre_draw_frame,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_morph_target_pre_draw_camera,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_movement_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_movement_object_draw_depth_map,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_movement_object_pre_draw_camera,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_movement_object_pre_draw_frame,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_navmesh_connection_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_navmesh_hint_object_draw,
    bool,
    false
);
local!(global_g_debug_runtime_disable_particle_draw, bool, false);
local!(
    global_g_debug_runtime_disable_particle_system_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_pathpoint_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_placeholder_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_reflection_capture_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_rigged_object_draw,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_rigged_object_pre_draw_camera,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_rigged_object_pre_draw_frame,
    bool,
    false
);
local!(global_g_debug_runtime_disable_scene_graph_draw, bool, false);
local!(
    global_g_debug_runtime_disable_scene_graph_draw_depth_map,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_scene_graph_prepare_lights_and_decals,
    bool,
    false
);
local!(global_g_debug_runtime_disable_sky_draw, bool, false);
local!(
    global_g_debug_runtime_disable_terrain_object_draw_depth_map,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_terrain_object_draw_terrain,
    bool,
    false
);
local!(
    global_g_debug_runtime_disable_terrain_object_pre_draw_camera,
    bool,
    false
);
local!(global_g_detail_objects_reduced, bool, true);
local!(global_g_detail_objects_reduced_dirty, bool, false);
local!(global_g_disable_fog, bool, false);
local!(global_g_draw_collision, bool, false);

pub(crate) use crate::view::globals::global_g_game_data_dir;
local!(global_g_gamma_correct_final_output, bool, true);
pub(crate) unsafe fn global_g_launch_lobby() -> Ptr {
    static LOBBY: crate::OnceValue<32> = crate::OnceValue::new(Some(crate::text::destroy));
    unsafe { LOBBY.get(|dst| crate::text::empty(dst)) }
}
local!(global_g_level_shadows, bool, true);
local!(global_g_make_invisible_visible, bool, false);
local!(global_g_no_decal_elements, bool, false);
local!(global_g_no_decals, bool, false);
local!(global_g_no_detailmaps, bool, false);
local!(global_g_no_reflection_capture, bool, false);
local!(global_g_opengl_callback_error_dialog, bool, true);
local!(global_g_particle_field_simple, bool, false);
local!(global_g_perform_occlusion_query, bool, false);
local!(global_g_profiler_ctx, Ptr, crate::NULL);
static VULKAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn select_vulkan(enabled: bool) {
    VULKAN.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Selected on the window thread before spawning workers. Creation can
/// fall back to OpenGL, so query the active renderer, not the preference.
#[inline]
pub(crate) fn use_vulkan() -> bool {
    VULKAN.load(std::sync::atomic::Ordering::Relaxed)
}
local!(global_g_s3tc_dxt5_support, bool, false);
local!(global_g_s3tc_dxt5_textures, bool, true);
local!(global_g_simple_shadows, bool, true);
local!(global_g_simple_water, bool, false);
local!(global_g_single_pass_shadow_cascade, bool, false);
local!(
    global_g_sound_enable_layered_soundtrack_limiter,
    bool,
    false
);
pub(crate) use crate::graphics::text::lifetime::global_g_text_atlas;
pub(crate) use crate::graphics::text::lifetime::global_g_text_atlas_renderer;
local!(global_g_ubo_batch_multiplier_force_1x, bool, false);
pub(crate) use crate::internal::timer::{global_game_timer, global_ui_timer};
global!(
    global_g_contact_added_callback,
    "gContactAddedCallback",
    8,
    mut
);
static mut SHADER_SUFFIX: [u8; 1024] = [0; 1024];
local!(
    global_global_shader_suffix,
    crate::Ptr,
    (&raw mut SHADER_SUFFIX).cast()
);
pub(crate) unsafe extern "C" fn global_global_shader_suffix_storage() -> Ptr {
    (&raw mut SHADER_SUFFIX).cast()
}
local!(global_guicount, i32, 0);
pub(crate) use crate::view::globals::global_deletion_schedule;
pub(crate) use crate::view::globals::global_hull_cache;
pub(crate) use crate::view::globals::global_imevents;
local!(global_imgui_ini_path, [u8; 2048], [0; 2048]);
local!(global_imgui_scale, f32, 1.0);
pub(crate) use crate::gui::imui::im_support::global_i_mref_count_tracker;
pub(crate) use crate::view::globals::global_imgui_text_input_cursor_pos;
pub(crate) use crate::view::globals::global_imgui_text_input_selection_end;
pub(crate) use crate::view::globals::global_imgui_text_input_selection_start;
global!(
    global_k_depth_threshold,
    "_ZN8KeyState15kDepthThresholdE",
    4
);
local!(global_k_light_probe2pass, bool, false);
pub(crate) use crate::view::globals::global_k_use_decal_normals;
local!(global_k_use_shadow_cache, bool, false);
pub(crate) use crate::view::globals::{
    global_last_ofr_is_valid, global_last_ofr_shader_name, global_last_shader,
};
local!(global_last_shadow_update_time, f32, 0.0);
local!(
    global_default_enemy_script,
    crate::Ptr,
    c"enemycontrol.as".as_ptr().cast_mut().cast()
);
local!(
    global_default_player_script,
    crate::Ptr,
    c"playercontrol.as".as_ptr().cast_mut().cast()
);
local!(global_live_update_countdown, i32, 0);

local!(global_sid_counter, i32, 1);
pub(crate) use crate::internal::modloading::lifetime::global_modloading_instance;
global!(global_awake, "_ZN14MovementObject6_awakeE", 4);
// A statically initialized Linux mutex and 20 cleared 256-byte rows.
local!(global_native_loading_text, [u64; 645], [0; 645]);
local!(
    global_new_empty_level_path,
    crate::Ptr,
    c"Data/Levels/nothing.xml".as_ptr().cast_mut().cast()
);
global!(
    global_num_detail_object_draw_calls,
    "num_detail_object_draw_calls",
    4,
    mut
);
pub(crate) fn global_k_script_text_max() -> Ptr {
    static LIMIT: u64 = 16384;
    (&raw const LIMIT).cast_mut().cast()
}
pub(crate) fn global_k_script_channel_max() -> Ptr {
    static LIMIT: u64 = 64;
    (&raw const LIMIT).cast_mut().cast()
}
local!(
    global_overgrowth_dds_cache_intro,
    *const std::ffi::c_char,
    c"OVERGROWTH_DDS_CACHE".as_ptr()
);
local!(global_overgrowth_dds_cache_version, i32, 1);
pub(crate) use crate::view::globals::global_particle_uniform_buffer;
global!(global_phoenix_arch, "phoenix_arch", 8, mut);
global!(global_phoenix_build_id, "phoenix_build_id", 4);
global!(
    global_phoenix_build_timestamp,
    "phoenix_build_timestamp",
    8,
    mut
);
global!(
    global_phoenix_git_version_string,
    "phoenix_git_version_string",
    8,
    mut
);
global!(global_phoenix_platform, "phoenix_platform", 8, mut);
pub(crate) use crate::view::globals::global_preview_script_name;
local!(global_primary_light, Ptr, crate::NULL);
pub(crate) use crate::view::globals::global_quad_index_vbo;
pub(crate) use crate::view::globals::global_quad_vert_vbo;
pub(crate) use crate::view::globals::global_queued_events;
global!(
    global_global_chunk_id_counter,
    "_ZN10SavedChunk23global_chunk_id_counterE",
    4,
    mut
);
global!(
    global_k_current_version,
    "_ZN8SaveFile15kCurrentVersionE",
    2
);
pub(crate) use crate::gui::imui::im_support::global_screen_metrics;
pub(crate) use crate::view::globals::global_scenegraph_filter;
pub(crate) use crate::view::globals::global_script_dir_path;
local!(global_search_children_scenegraph, bool, false);
local!(global_select_object_script_params, bool, false);
local!(global_select_scenegraph_level_params, bool, false);
local!(global_select_scenegraph_search, bool, false);
local!(global_shadow_cache_dirty, bool, true);
local!(global_shadow_cache_dirty_level_loaded, bool, true);
local!(global_shadow_cache_dirty_sun_moved, bool, true);
pub(crate) use crate::view::globals::global_shadow_cache_indices;
pub(crate) use crate::view::globals::global_shadow_cache_indices_vbo;
pub(crate) use crate::view::globals::global_shadow_cache_verts;
pub(crate) use crate::view::globals::global_shadow_cache_verts_vbo;
local!(global_show_asdebugger_contexts, bool, false);
local!(global_show_asprofiler, bool, false);
local!(global_show_build_watermark, bool, true);
local!(global_show_chat, bool, true);
local!(global_show_color_picker, bool, false);
local!(global_show_events, bool, false);
local!(global_show_flat_scenegraph, bool, false);
local!(global_show_input_debug, bool, false);
local!(global_show_load_item_search, bool, false);
local!(global_show_log, bool, false);
local!(global_show_mod_menu, bool, false);
local!(global_show_mod_menu_previous, bool, false);
local!(global_show_mp_debug, bool, false);
local!(global_show_mp_info, bool, true);
local!(global_show_mp_settings, bool, false);
local!(global_show_named_only_scenegraph, bool, false);
local!(global_show_paintbrush, bool, false);
local!(global_show_performance, bool, false);
local!(global_show_pose, bool, false);
local!(global_show_save, bool, false);
local!(global_show_scenegraph, bool, false);
local!(global_show_script, bool, false);
local!(global_show_select_script, bool, false);
local!(global_show_selected, bool, false);
local!(global_show_sound, bool, false);
local!(global_show_state, bool, false);
local!(global_show_test_window, bool, false);
local!(global_show_warnings, bool, false);
pub(crate) use crate::view::globals::global_smoke_texture;
pub(crate) use crate::view::globals::global_spawner_global_filter;
pub(crate) use crate::view::globals::global_spawner_tab_filters;
pub(crate) use crate::view::globals::global_spawner_tabs;
pub(crate) use crate::view::globals::global_sphere_points;
pub(crate) use crate::view::globals::global_stress_levels;
pub(crate) use crate::view::globals::global_the_scenegraph;
local!(global_offset_shift_coefficient_factor, f32, 5.0);
local!(global_target_window_size, i32, 5);
local!(global_undefinedsize, f32, -1.0);
#[inline]
pub(crate) fn global_write_path() -> Ptr {
    crate::c_text(crate::internal::filesystem::write_dir())
}

// HardcodedPaths from Game/hardcoded_assets.h. The array contains
// immutable C strings and requires no raw-pointer global or Sync assertion.
pub(crate) fn asset_path(slot: u32) -> Ptr {
    const PATHS: [&std::ffi::CStr; 5] = [
        c"Data/Animations/retarget.xml",
        c"Data/Models/engine/lightprobe.obj",
        c"Data/Fonts/Inconsolata.otf",
        c"Data/Fonts/OpenSans-Regular.ttf",
        c"Data/Models/engine/light_point.obj",
    ];
    crate::c_text(PATHS[slot as usize])
}

/// Address-stable global objects with nontrivial initialization or teardown.
/// Initialization happens once before publishing the pointer. Access remains
/// subject to each owner's thread affinity, just as for local! above.
macro_rules! owned {
    ($getter:ident, $size:literal, $drop:expr, $init:path) => {
        pub(super) unsafe extern "C" fn $getter() -> $crate::Ptr {
            static STATE: $crate::OnceValue<$size> = $crate::OnceValue::new($drop);
            unsafe { STATE.get(|address| $init(address)) }
        }
    };
}
pub(crate) use owned;

pub(crate) unsafe fn empty_json(dst: Ptr) {
    unsafe {
        dst.cast::<crate::json::jsoncpp::Value>()
            .write(Default::default());
    }
}

owned!(
    global_g_voxel_field,
    64,
    Some(crate::main::engine::voxel::destroy),
    crate::main::engine::voxel::init
);

pub(crate) use crate::internal::modloading::validity::{
    global_k_validity_activation_breaking_error_mask, global_k_validity_active_mod_collision,
    global_k_validity_attribute_id_invalid, global_k_validity_attribute_id_too_long,
    global_k_validity_attribute_value_invalid, global_k_validity_attribute_value_too_long,
    global_k_validity_author_too_long, global_k_validity_broken_xml,
    global_k_validity_campaign_id_missing, global_k_validity_campaign_id_too_long,
    global_k_validity_campaign_is_linear_invalid_enum,
    global_k_validity_campaign_menu_music_missing, global_k_validity_campaign_menu_music_too_long,
    global_k_validity_campaign_menu_script_too_long, global_k_validity_campaign_thumbnail_invalid,
    global_k_validity_campaign_thumbnail_missing, global_k_validity_campaign_thumbnail_too_long,
    global_k_validity_campaign_title_missing, global_k_validity_campaign_title_too_long,
    global_k_validity_campaign_type_missing, global_k_validity_campaign_type_too_long,
    global_k_validity_category_missing, global_k_validity_category_too_long,
    global_k_validity_description_too_long, global_k_validity_id_collision,
    global_k_validity_id_invalid, global_k_validity_id_missing, global_k_validity_id_too_long,
    global_k_validity_invalid_level_hook_file, global_k_validity_invalid_need_restart,
    global_k_validity_invalid_preview_image, global_k_validity_invalid_supported_version,
    global_k_validity_invalid_tag, global_k_validity_invalid_version,
    global_k_validity_item_category_missing, global_k_validity_item_category_too_long,
    global_k_validity_item_path_file_missing, global_k_validity_item_path_missing,
    global_k_validity_item_path_too_long, global_k_validity_item_thumbnail_file_missing,
    global_k_validity_item_thumbnail_missing, global_k_validity_item_thumbnail_too_long,
    global_k_validity_item_title_missing, global_k_validity_item_title_too_long,
    global_k_validity_level_id_too_long, global_k_validity_level_parameter_name_missing,
    global_k_validity_level_parameter_name_too_long,
    global_k_validity_level_parameter_type_too_long,
    global_k_validity_level_parameter_value_missing,
    global_k_validity_level_parameter_value_too_long, global_k_validity_level_path_invalid,
    global_k_validity_level_path_missing, global_k_validity_level_path_too_long,
    global_k_validity_level_thumbnail_invalid, global_k_validity_level_thumbnail_missing,
    global_k_validity_level_thumbnail_too_long, global_k_validity_level_title_missing,
    global_k_validity_level_title_too_long, global_k_validity_main_script_too_long,
    global_k_validity_menu_item_category_missing, global_k_validity_menu_item_category_too_long,
    global_k_validity_menu_item_path_invalid, global_k_validity_menu_item_path_missing,
    global_k_validity_menu_item_path_too_long, global_k_validity_menu_item_thumbnail_invalid,
    global_k_validity_menu_item_thumbnail_too_long, global_k_validity_menu_item_title_missing,
    global_k_validity_menu_item_title_too_long, global_k_validity_missing_author,
    global_k_validity_missing_description, global_k_validity_missing_name,
    global_k_validity_missing_read_rights, global_k_validity_missing_thumbnail,
    global_k_validity_missing_thumbnail_file, global_k_validity_missing_version,
    global_k_validity_missing_xml, global_k_validity_name_too_long,
    global_k_validity_no_data_on_disk, global_k_validity_not_installed,
    global_k_validity_not_subscribed, global_k_validity_pose_command_missing,
    global_k_validity_pose_command_too_long, global_k_validity_pose_name_missing,
    global_k_validity_pose_name_too_long, global_k_validity_pose_path_missing,
    global_k_validity_pose_path_too_long, global_k_validity_steamworks_error,
    global_k_validity_tags_list_too_long, global_k_validity_thumbnail_max_length,
    global_k_validity_unloaded, global_k_validity_unsupported_overgrowth_version,
    global_k_validity_valid, global_k_validity_version_too_long,
};

pub(crate) use crate::graphics::drivers::*;
