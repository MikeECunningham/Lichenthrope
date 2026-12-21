//! External storage shared by game systems and SDK callbacks. A global here
//! has a single address process-wide. Never cache the pointee across engine
//! resets or manufacture a shared Rust reference to mutable storage.
//! Binding units check the storage sizes against the corresponding headers.

use crate::Ptr;
pub(crate) const OVERGROWTH_DDS_CACHE_INTRO: &std::ffi::CStr = c"OVERGROWTH_DDS_CACHE";
pub(crate) const NEW_EMPTY_LEVEL_PATH: &std::ffi::CStr = c"Data/Levels/nothing.xml";
pub(crate) const DEFAULT_PLAYER_SCRIPT: &std::ffi::CStr = c"playercontrol.as";
pub(crate) const DEFAULT_ENEMY_SCRIPT: &std::ffi::CStr = c"enemycontrol.as";
pub(crate) const FONT_PATH: &std::ffi::CStr = c"Data/Fonts/Lato-Regular.ttf";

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
pub(crate) static ALWAYS_DRAW_HOTSPOT_CONNECTIONS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::view::globals::global_active_contexts;
pub(crate) use crate::view::globals::global_global_breakpoints;
pub(crate) static ASDEBUGGER_ENABLED: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::view::globals::global_asprofiler_active_contexts;
pub(crate) static ASPROFILER_ENABLED: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static BREAK_ON_SCRIPT_CHANGE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::internal::config::global_config;
pub(crate) static CORE_GAME_MOD_ID: i32 = -2;
#[inline]
pub(crate) fn global_core_game_mod_id() -> Ptr {
    (&raw const CORE_GAME_MOD_ID).cast_mut().cast()
}
pub(crate) use crate::internal::config::global_default_config;
pub(crate) use crate::view::globals::global_circle_vert_vbo;
pub(crate) use crate::view::globals::global_texture_cache;
pub(crate) use crate::view::globals::global_vbo;
pub(crate) use crate::view::globals::global_vbo_2;
pub(crate) use crate::view::globals::global_wire_box_vbo;
pub(crate) use crate::view::globals::global_wire_cylinder_vbo;
pub(crate) use crate::view::globals::global_wire_sphere_vbo;
pub(crate) static DRAW_GROUP_AND_PREFAB_BOXES: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static ALBEDO_ONLY: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::graphics::text::lifetime::global_g_as_text_context;
pub(crate) static ATTRIB_ENVOBJ_INSTANCING_ENABLED: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static ATTRIB_ENVOBJ_INSTANCING_SUPPORT: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static CHARACTER_DECALS_ENABLED: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static DETAIL_OBJECTS_REDUCED: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static DETAIL_OBJECTS_REDUCED_DIRTY: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static DISABLE_FOG: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static DRAW_COLLISION: crate::switch::Switch = crate::switch::Switch::new(false);

pub(crate) use crate::view::globals::global_g_game_data_dir;
pub(crate) static GAMMA_CORRECT_FINAL_OUTPUT: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) unsafe fn global_g_launch_lobby() -> Ptr {
    static LOBBY: crate::OnceValue<32> = crate::OnceValue::new(Some(crate::text::destroy));
    unsafe { LOBBY.get(|dst| crate::text::empty(dst)) }
}
pub(crate) static LEVEL_SHADOWS: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static MAKE_INVISIBLE_VISIBLE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static NO_DECAL_ELEMENTS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static NO_DECALS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static NO_DETAILMAPS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static NO_REFLECTION_CAPTURE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static OPENGL_CALLBACK_ERROR_DIALOG: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static PARTICLE_FIELD_SIMPLE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static PERFORM_OCCLUSION_QUERY: crate::switch::Switch = crate::switch::Switch::new(false);
/// Selected on the window thread before workers start. Values name
/// the live renderer, including fallback after a failed start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Renderer {
    Gl = 0,
    Vulkan = 1,
    D3d11 = 11,
    D3d12 = 12,
}
impl Renderer {
    pub fn fallback(self) -> Self {
        match self {
            Self::D3d12 => Self::D3d11,
            _ => Self::Gl,
        }
    }

    pub fn from_config(value: &[u8]) -> Self {
        match value {
            b"vulkan" | b"auto" => Self::Vulkan,
            b"d3d11" | b"dx11" if cfg!(windows) => Self::D3d11,
            b"d3d12" | b"dx12" if cfg!(windows) => Self::D3d12,
            _ => Self::Gl,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Gl => "OpenGL",
            Self::Vulkan => "Vulkan",
            Self::D3d11 => "Direct3D 11",
            Self::D3d12 => "Direct3D 12",
        }
    }
}

#[test]
fn renderer_recovery_is_bounded() {
    assert_eq!(Renderer::D3d12.fallback(), Renderer::D3d11);
    for renderer in [Renderer::Gl, Renderer::D3d11, Renderer::Vulkan] {
        assert_eq!(renderer.fallback(), Renderer::Gl);
    }
}

static RENDERER: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(Renderer::Gl as u8);
pub(crate) fn select_renderer(renderer: Renderer) {
    RENDERER.store(renderer as u8, std::sync::atomic::Ordering::Relaxed);
}
#[inline]
pub(crate) fn renderer() -> Renderer {
    match RENDERER.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Renderer::Vulkan,
        11 => Renderer::D3d11,
        12 => Renderer::D3d12,
        _ => Renderer::Gl,
    }
}
#[inline]
pub(crate) fn use_vulkan() -> bool {
    renderer() == Renderer::Vulkan
}
#[inline]
pub(crate) fn direct3d() -> bool {
    cfg!(windows) && matches!(renderer(), Renderer::D3d11 | Renderer::D3d12)
}
/// The non-GL backends use engine-side state tracking and linked SPIR-V.
#[inline]
pub(crate) fn explicit_renderer() -> bool {
    renderer() != Renderer::Gl
}
pub(crate) static S3TC_DXT5_SUPPORT: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static S3TC_DXT5_TEXTURES: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SIMPLE_SHADOWS: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SIMPLE_WATER: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SINGLE_PASS_SHADOW_CASCADE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SOUND_ENABLE_LAYERED_SOUNDTRACK_LIMITER: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::graphics::text::lifetime::global_g_text_atlas;
pub(crate) use crate::graphics::text::lifetime::global_g_text_atlas_renderer;
pub(crate) static UBO_BATCH_MULTIPLIER_FORCE_1X: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::view::globals::global_deletion_schedule;
pub(crate) use crate::view::globals::global_hull_cache;
pub(crate) use crate::view::globals::global_imevents;
pub(crate) use crate::gui::imui::im_support::global_i_mref_count_tracker;
global!(
    global_k_depth_threshold,
    "_ZN8KeyState15kDepthThresholdE",
    4
);
pub(crate) static K_LIGHT_PROBE2PASS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static K_USE_SHADOW_CACHE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static LAST_SHADOW_UPDATE: crate::switch::Scalar = crate::switch::Scalar::new(0.);

pub(crate) use crate::internal::modloading::lifetime::global_modloading_instance;
global!(global_awake, "_ZN14MovementObject6_awakeE", 4);
// A statically initialized Linux mutex and 20 cleared 256-byte rows.
pub(crate) fn global_k_script_text_max() -> Ptr {
    static LIMIT: u64 = 16384;
    (&raw const LIMIT).cast_mut().cast()
}
pub(crate) fn global_k_script_channel_max() -> Ptr {
    static LIMIT: u64 = 64;
    (&raw const LIMIT).cast_mut().cast()
}
pub(crate) use crate::view::globals::global_preview_script_name;
pub(crate) use crate::view::globals::global_quad_index_vbo;
pub(crate) use crate::view::globals::global_quad_vert_vbo;
pub(crate) use crate::view::globals::global_queued_events;
pub(crate) use crate::gui::imui::im_support::global_screen_metrics;
pub(crate) use crate::view::globals::global_scenegraph_filter;
pub(crate) use crate::view::globals::global_script_dir_path;
pub(crate) static SEARCH_CHILDREN_SCENEGRAPH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SELECT_OBJECT_SCRIPT_PARAMS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SELECT_SCENEGRAPH_LEVEL_PARAMS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SELECT_SCENEGRAPH_SEARCH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHADOW_CACHE_DIRTY: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SHADOW_CACHE_DIRTY_LEVEL_LOADED: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SHADOW_CACHE_DIRTY_SUN_MOVED: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) use crate::view::globals::global_shadow_cache_indices;
pub(crate) use crate::view::globals::global_shadow_cache_indices_vbo;
pub(crate) use crate::view::globals::global_shadow_cache_verts;
pub(crate) use crate::view::globals::global_shadow_cache_verts_vbo;
pub(crate) static SHOW_ASDEBUGGER_CONTEXTS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_ASPROFILER: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_BUILD_WATERMARK: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SHOW_CHAT: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SHOW_COLOR_PICKER: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_EVENTS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_FLAT_SCENEGRAPH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_INPUT_DEBUG: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_LOAD_ITEM_SEARCH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_LOG: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_MOD_MENU: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_MOD_MENU_PREVIOUS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_MP_DEBUG: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_MP_INFO: crate::switch::Switch = crate::switch::Switch::new(true);
pub(crate) static SHOW_MP_SETTINGS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_NAMED_ONLY_SCENEGRAPH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_PAINTBRUSH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_PERFORMANCE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_POSE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SAVE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SCENEGRAPH: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SCRIPT: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SELECT_SCRIPT: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SELECTED: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_SOUND: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_STATE: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_TEST_WINDOW: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) static SHOW_WARNINGS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(crate) use crate::view::globals::global_smoke_texture;
pub(crate) use crate::view::globals::global_spawner_global_filter;
pub(crate) use crate::view::globals::global_spawner_tab_filters;
pub(crate) use crate::view::globals::global_spawner_tabs;
pub(crate) use crate::view::globals::global_sphere_points;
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
