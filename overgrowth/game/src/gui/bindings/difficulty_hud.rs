pub(super) use crate::gui::controls::ui_add_image as im_draw_list_add_image;
pub(super) use crate::gui::controls::ui_get_font as im_gui_get_font;
pub(super) use crate::gui::controls::ui_set_next_window_size as im_gui_set_next_window_size;
pub(super) use crate::gui::controls::ui_push_style_var as im_gui_push_style_var;
pub(super) use crate::gui::controls::ui_push_style_var_scalar as im_gui_push_style_var_2;
pub(super) use crate::gui::controls::ui_begin as im_gui_begin;
pub(super) use crate::gui::controls::ui_get_background_draw_list as im_gui_get_background_draw_list;
pub(super) use crate::gui::controls::ui_get_window_draw_list as im_gui_get_window_draw_list;
pub(super) use crate::gui::controls::ui_pop_clip_rect as im_draw_list_pop_clip_rect;
pub(super) use crate::gui::controls::ui_end as im_gui_end;
pub(super) use crate::gui::controls::ui_pop_style_var as im_gui_pop_style_var;
pub(super) use crate::gui::difficulty_hud::difficulty_hud_anonymous_namespace_artwork as difficulty_hud_anonymous_namespace_artwork;
pub(super) use crate::graphics::viewport::for_player as local_viewports_for_player;
pub(super) use crate::gui::imgui::draw::measure as im_font_calc_text_size_a;
pub(super) use crate::gui::imgui::draw::fill as im_draw_list_add_rect_filled;
pub(super) use crate::gui::imgui::draw::clip as im_draw_list_push_clip_rect;
pub(super) use crate::gui::imgui::draw::wrapped as im_draw_list_add_text;
// Imports for GUI/difficulty_hud. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::textures::textures_ensure_in_vram as textures_ensure_in_vram;
pub(super) use crate::graphics::textures::textures_im_gui_texture_id_2 as textures_im_gui_texture_id;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::game::level::level_dialogue_camera_control as level_dialogue_camera_control;
pub(super) use crate::online::lobby::online_is_lobby_host as online_is_lobby_host;
pub(super) use crate::online::lobby::online_local_lobby_player_count as online_local_lobby_player_count;
pub(super) use crate::online::friendly_progression::friendly_progression_shop_open as friendly_progression_shop_open;
pub(super) use crate::user_input::input::input_get_local_player_input_id as input_get_local_player_input_id;
pub(super) use crate::main::engine::engine_player_has_menu as engine_player_has_menu;
pub(super) use crate::game::level::level_has_script_focus as level_has_script_focus;
pub(super) use crate::main::engine::engine_get_split_screen as engine_get_split_screen;
pub(super) use crate::gui::dimgui::backend::menu_font as im_gui_impl_sdl_gl3_menu_font;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::init_value as init_value_5;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::different as std_different;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::sdk::value_get as value_get;
pub(super) use crate::sdk::drop_vector as drop_vector_2;
pub(super) use crate::sdk::value_begin_v2 as value_begin;
pub(super) use crate::sdk::value_end_v2 as value_end;
pub(super) use crate::sdk::value_iterator_next as value_iterator_next;
pub(super) use crate::sdk::value_iterator_base_different as value_iterator_base_different;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::sdk::std_add_v3 as std_add;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::sdk::vector_push_back_v6 as vector_push_back_2;
pub(super) use crate::online::lobby::online_get_local_player_states as online_get_local_player_states;
pub(super) use crate::online::campaign_difficulty::online_difficulty_hud_snapshot as online_difficulty_hud_snapshot;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::json::jsoncpp::api::{
    append as value_append,
    assign as value_assign,
    copy as init_value_3,
    deref as value_iterator_star,
    destroy as drop_value,
};
pub(super) use crate::internal::path::valid as path_is_valid;
unsafe extern "C" {

    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"] pub(super) fn init_value(object: Ptr, a0: u32);
    #[link_name = "_ZN4Json5ValueC1Ed"] pub(super) fn init_value_2(object: Ptr, a0: f64);
    #[link_name = "_ZN4Json5ValueixEPKc"] pub(super) fn value_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1Eb"] pub(super) fn init_value_4(object: Ptr, a0: bool);

    #[link_name = "roundf"] pub(super) fn std_round(a0: f32) -> f32;
    #[link_name = "_ZNK4Json5Value8isObjectEv"] pub(super) fn value_is_object(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value6asBoolEv"] pub(super) fn value_as_bool(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value7isArrayEv"] pub(super) fn value_is_array(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value8isStringEv"] pub(super) fn value_is_string(object: Ptr) -> bool;

    #[link_name = "_ZNK4Json5Value8asDoubleEv"] pub(super) fn value_as_double(object: Ptr) -> f64;




    #[link_name = "_ZN4Json5ValueC1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn init_value_6(object: Ptr, a0: Ptr);

    #[link_name = "_ZN4Json5ValueC1Ej"] pub(super) fn init_value_7(object: Ptr, a0: u32);
    #[link_name = "_ZN4Json5ValueC1Ei"] pub(super) fn init_value_8(object: Ptr, a0: i32);

}
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::clear as asset_ref_clear;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::free as drop_vector_3;
pub(super) use crate::view::owners::vector as init_vector_2;

pub(super) use crate::online::player_state::free as drop_vector;
crate::view::vector::bind!(crate::view::records::TEXT, vector_assign, assign_list(object: Ptr, a0: Ptr) -> Ptr);
pub(super) use crate::internal::printing::count_dd as snprintf;
pub(super) use crate::view::borrow::first as initializer_list_begin;
pub(super) const initializer_list_end: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<4>;
pub(super) use crate::view::fields::engine_is_level_loaded as engine_is_level_loaded;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::view::fields::online_lobby_waiting as online_lobby_waiting;
pub(super) use crate::view::fields::online_lobby_build as online_lobby_build;
pub(super) use crate::view::fields::online_build_session as online_build_session;
pub(super) use crate::view::fields::online_coop_cutscene as online_coop_cutscene;
pub(super) use crate::view::fields::online_remote_cutscene_active as online_remote_cutscene_active;
pub(super) use crate::online::online::online_is_survival_mode as online_is_survival_mode;
pub(super) use crate::calls::filename_lookup as find_file_path;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) use crate::json::jsoncpp::api::as_text as value_as_string;
pub(super) use crate::json::jsoncpp::reader::parse_document as reader_parse;

crate::globals::local!(global_shop_host, u32, 0);
pub(super) use crate::gui::imgui::set_next_window_pos as im_gui_set_next_window_pos;
pub(super) use crate::view::globals::shop_inset as global_shop_inset;
pub(super) use crate::view::globals::hud_payload as global_cached_payload;

crate::globals::owned!(global_layout, 24, Some(crate::json::jsoncpp::api::destroy), crate::globals::empty_json);

crate::globals::owned!(global_cached_snapshot, 24, Some(crate::json::jsoncpp::api::destroy), crate::globals::empty_json);

crate::globals::owned!(global_panel_art, 16, Some(crate::asset::assetref::release), crate::asset::assetmanager::sync::texture_asset::init);

crate::globals::owned!(global_heading_art, 16, Some(crate::asset::assetref::release), crate::asset::assetmanager::sync::texture_asset::init);
