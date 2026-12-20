pub(super) use crate::gui::controls::ui_add_image as im_draw_list_add_image;
pub(super) use crate::gui::controls::ui_get_font as im_gui_get_font;
pub(super) use crate::gui::controls::ui_pop_clip_rect as im_draw_list_pop_clip_rect;
pub(super) use crate::gui::controls::ui_add_line as im_draw_list_add_line_2;
pub(super) use crate::gui::controls::ui_add_triangle_filled as im_draw_list_add_triangle_filled;
pub(super) use crate::gui::controls::ui_is_mouse_down as im_gui_is_mouse_down;
pub(super) use crate::gui::controls::ui_add_rect as im_draw_list_add_rect;
pub(super) use crate::gui::controls::ui_get_frame_count as im_gui_get_frame_count;
pub(super) use crate::gui::controls::ui_get_foreground_draw_list as im_gui_get_foreground_draw_list;
pub(super) use crate::gui::controls::ui_get_time as im_gui_get_time;
pub(super) use crate::gui::progression_ui::wallet_projected_held as wallet_projected_held;
pub(super) use crate::gui::progression_ui::wallet_pooled_fraction as wallet_pooled_fraction;
pub(super) use crate::gui::progression_ui::wallet_held_fraction as wallet_held_fraction;
pub(super) use crate::gui::progression_ui::wallet_pulse as wallet_pulse;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_stats_rows as progression_ui_anonymous_namespace_stats_rows;
pub(super) use crate::gui::progression_ui::armor_protection_material_name as armor_protection_material_name;
pub(super) use crate::gui::progression_ui::seat_reset_list as seat_reset_list;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_first_new_key as progression_ui_anonymous_namespace_first_new_key;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_selected as progression_ui_anonymous_namespace_selected;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_visible as progression_ui_anonymous_namespace_visible;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_input_depth as progression_ui_anonymous_namespace_input_depth;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_navigate as progression_ui_anonymous_namespace_navigate;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_paint_heading as progression_ui_anonymous_namespace_paint_heading;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_draw_card_art as progression_ui_anonymous_namespace_draw_card_art;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_dispatch as progression_ui_anonymous_namespace_dispatch;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_gameplay_scale as progression_ui_anonymous_namespace_gameplay_scale;
pub(super) use crate::gui::progression_ui::wallet_update as wallet_update;
pub(super) use crate::graphics::viewport::for_player as local_viewports_for_player;
pub(super) use crate::gui::imgui::draw::clip as im_draw_list_push_clip_rect;
pub(super) use crate::gui::imgui::draw::wrapped as im_draw_list_add_text;
pub(super) use crate::gui::imgui::draw::quad as im_draw_list_add_image_quad;
pub(super) use crate::gui::imgui::draw::image as im_draw_list_add_image_2;
pub(super) use crate::gui::imgui::draw::measure as im_font_calc_text_size_a;
pub(super) use crate::gui::imgui::draw::rounded as im_draw_list_add_rect_filled;
pub(super) use crate::gui::imgui::draw::fill as im_draw_list_add_rect_filled_2;
pub(super) use crate::gui::imgui::draw::line as im_draw_list_add_line;
// Imports for GUI/progression_ui. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::online::friendly_progression::friendly_progression_enabled as friendly_progression_enabled;
pub(super) use crate::online::weapon_categories::weapon_categories_find as weapon_categories_find;
pub(super) use crate::graphics::textures::textures_im_gui_texture_id_2 as textures_im_gui_texture_id;
pub(super) use crate::gui::dimgui::backend::menu_font as im_gui_impl_sdl_gl3_menu_font;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::user_input::input::input_get_keyboard as input_get_keyboard;
pub(super) use crate::user_input::input::input_get_open_joysticks as input_get_open_joysticks;
pub(super) use crate::user_input::input::input_get_local_player_input_id as input_get_local_player_input_id;
pub(super) use crate::online::friendly_progression::friendly_progression_act as friendly_progression_act_2;
pub(super) use crate::gui::dimgui::dimgui::is_writing_online_chat as is_writing_online_chat;
pub(super) use crate::user_input::keyboard::keyboard_is_scancode_down as keyboard_is_scancode_down;
pub(super) use crate::online::lobby::online_local_lobby_player_count as online_local_lobby_player_count;
pub(super) use crate::internal::config::config_at as config_at;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::gui::progression_ui::progression_ui_clear as progression_ui_clear;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::online::friendly_progression::friendly_progression_shop_open as friendly_progression_shop_open;
pub(super) use crate::graphics::textures::textures_ensure_in_vram as textures_ensure_in_vram;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::online::lobby_settings::online_mode_setting as online_mode_setting;
pub(super) use crate::online::lobby::online_is_lobby_host as online_is_lobby_host;
pub(super) use crate::online::online::online_is_client as online_is_client;
pub(super) use crate::user_input::input::input_get_controller as input_get_controller;
pub(super) use crate::main::engine::engine_player_has_menu as engine_player_has_menu;
pub(super) use crate::game::level::level_has_script_focus as level_has_script_focus;
pub(super) use crate::game::level::level_dialogue_camera_control as level_dialogue_camera_control;

pub(super) use crate::runtime::magnitude64 as std_abs;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::compare_c as basic_string_compare;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::pointer_std_fixed as pointer_std_fixed;
pub(super) use crate::sdk::basic_ostream_append_v4 as basic_ostream_append;
pub(super) use crate::sdk::std_setprecision as std_setprecision;
pub(super) use crate::sdk::std_append_v4 as std_append;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::sdk::std_to_string as std_to_string_2;
pub(super) use crate::sdk::std_add_v6 as std_add_3;
pub(super) use crate::sdk::value_begin as value_begin;
pub(super) use crate::sdk::value_end as value_end;
pub(super) use crate::sdk::value_const_iterator_next as value_const_iterator_next;
pub(super) use crate::sdk::value_iterator_base_different as value_iterator_base_different;
pub(super) use crate::sdk::std_add_v2 as std_add_4;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::append as basic_string_add_assign;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::text::append_c as basic_string_add_assign_2;
pub(super) use crate::sdk::std_add_v3 as std_add_5;
pub(super) use crate::sdk::std_to_string_v2 as std_to_string_3;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::std_add_v5 as std_add_6;
pub(super) use crate::sdk::value_get as value_get;
pub(super) use crate::text::equal as std_equal_3;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::replace as basic_string_assign_3;
pub(super) use crate::text::first_byte as basic_string_find;
pub(super) use crate::text::suffix as basic_string_substr_2;
pub(super) use crate::runtime::magnitude as std_fabs;
pub(super) use crate::runtime::magnitude as std_abs_2;
pub(super) use crate::text::different_c as std_different_2;
pub(super) use crate::sdk::init_value as init_value_7;
pub(super) use crate::sdk::value_begin_v2 as value_begin_2;
pub(super) use crate::sdk::value_end_v2 as value_end_2;
pub(super) use crate::sdk::value_iterator_next as value_iterator_next;
pub(super) use crate::gui::progression_ui::box_min as box_min;
pub(super) use crate::gui::progression_ui::box_max as box_max;
pub(super) use crate::user_input::input::input_get_joystick_inputs as input_get_joystick_inputs;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_screen_box as progression_ui_anonymous_namespace_screen_box;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_card_art as progression_ui_anonymous_namespace_card_art;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_arena_units as progression_ui_anonymous_namespace_arena_units;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_gameplay_wallet as progression_ui_anonymous_namespace_gameplay_wallet;
pub(super) use crate::online::lobby::online_get_local_player_states as online_get_local_player_states;
pub(super) use crate::online::friendly_progression::friendly_progression_view as friendly_progression_view;
pub(super) use crate::gui::difficulty_hud::difficulty_hud_shop_inset as difficulty_hud_shop_inset;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_gameplay_stats as progression_ui_anonymous_namespace_gameplay_stats_2;
pub(super) use crate::globals::global_config;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::sdk::write_double as basic_ostream_append_2;
pub(super) use crate::json::jsoncpp::api::{
    append as value_append,
    assign as value_assign,
    at as value_at_4,
    at_unsigned as value_at_2,
    deref as value_const_iterator_star,
    deref as value_iterator_star,
    destroy as drop_value,
};
pub(super) use crate::internal::path::valid as path_is_valid;
unsafe extern "C" {
    #[link_name = "lich_material_name"] pub(super) fn armor_protection_lich_material_name(a0: i32) -> Ptr;
    #[link_name = "_ZNK4Json5Value8isMemberEPKc"] pub(super) fn value_is_member(object: Ptr, a0: Ptr) -> bool;
    #[link_name = "_ZNK4Json5ValueixEPKc"] pub(super) fn value_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZNK4Json5Value5asIntEv"] pub(super) fn value_as_int(object: Ptr) -> i32;
    #[link_name = "_ZNK4Json5Value6asBoolEv"] pub(super) fn value_as_bool(object: Ptr) -> bool;

    #[link_name = "_ZNK4Json5Value8asDoubleEv"] pub(super) fn value_as_double(object: Ptr) -> f64;
    #[link_name = "_ZNK4Json5Value6asUIntEv"] pub(super) fn value_as_u_int(object: Ptr) -> u32;


    #[link_name = "llround"] pub(super) fn llround(a0: f64) -> i64;

    #[link_name = "_ZNK4Json5Value4sizeEv"] pub(super) fn value_size(object: Ptr) -> u32;
    #[link_name = "_ZN4Json5ValueC1EPKc"] pub(super) fn init_value(object: Ptr, a0: Ptr);
    #[link_name = "_ZN4Json5ValueC1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn init_value_2(object: Ptr, a0: Ptr);
    #[link_name = "_ZN4Json5ValueixEPKc"] pub(super) fn value_at_3(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"] pub(super) fn init_value_3(object: Ptr, a0: u32);


    #[link_name = "_ZN4Json5ValueixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn value_at_5(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1Ed"] pub(super) fn init_value_4(object: Ptr, a0: f64);

    #[link_name = "_ZN4Json5ValueC1Ej"] pub(super) fn init_value_5(object: Ptr, a0: u32);
    #[link_name = "_ZN4Json5ValueC1Eb"] pub(super) fn init_value_6(object: Ptr, a0: bool);


    #[link_name = "_ZN4Json5ValueC1Ei"] pub(super) fn init_value_8(object: Ptr, a0: i32);
}
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::equal as std_equal_2;
pub(super) use crate::view::tree::assign as rb_tree_iterator_assign;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::begin as map_begin_2;
pub(super) use crate::view::tree::end as map_end_4;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different_3;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_2;
pub(super) use crate::view::tree::assign as rb_tree_iterator_assign_2;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::clear as asset_ref_clear;
pub(super) use crate::asset::assetmanager::sync::texture_asset::init as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::view::owners::tree as init_set;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_3;

crate::view::vector::bind!(crate::gui::progression_ui::panel::BUTTONS, vector_push_back, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back_2, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::gui::progression_ui::panel::SECTIONS, vector_push_back_3, push_move(object: Ptr, a0: Ptr));
crate::view::vector::construct!(crate::gui::progression_ui::panel::EDGES, vector_emplace_back(object: Ptr, a0: Ptr, a1: Ptr), |dst| {
        std::ptr::copy_nonoverlapping(a0, dst, 4);
        std::ptr::copy_nonoverlapping(a1, dst.add(4), 4);
});
crate::view::vector::construct!(crate::gui::progression_ui::panel::EDGES, vector_emplace_back_2(object: Ptr, a0: Ptr, a1: Ptr), |dst| {
        std::ptr::copy_nonoverlapping(a0, dst, 4);
        std::ptr::copy_nonoverlapping(a1, dst.add(4), 4);
});
pub(super) use crate::online::player_state::free as drop_vector_3;
pub(super) use crate::internal::config::variant::boolean as string_variant_to_bool;
pub(super) use crate::view::tree::lookup::count_unsigned as set_count;
pub(super) use crate::view::tree::lookup::find_literal as map_find;
pub(super) use crate::view::tree::lookup::find_text as map_find_2;
pub(super) use crate::view::tree_ops::sdk_drop_set_v3 as drop_set;
pub(super) use crate::view::tree_ops::sdk_set_insert_v5 as set_insert;
pub(super) use crate::view::tree_ops::gui_progression_ui_map_emplace as map_emplace;
pub(super) use crate::view::tree_ops::gui_progression_ui_map_clear as map_clear;
pub(super) use crate::view::tree_ops::gui_progression_ui_map_clear_2 as map_clear_2;
pub(super) use crate::view::tree_ops::gui_progression_ui_map_at as map_at;
pub(super) use crate::view::tree_ops::gui_progression_ui_map_erase as map_erase;
pub(super) use crate::view::order_ops::gui_progression_ui_std_sort as std_sort;
pub(super) use crate::view::select_ops::gui_progression_ui_std_any_of as std_any_of;
pub(super) use crate::view::borrow::first as initializer_list_begin;
pub(super) const initializer_list_end: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<4>;
pub(super) use crate::view::borrow::first as initializer_list_begin_3;
pub(super) const initializer_list_end_3: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<4>;
pub(super) use crate::view::borrow::first as initializer_list_begin_2;
pub(super) const initializer_list_end_2: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<16>;
pub(super) use crate::view::borrow::second as reference_counter_get;
pub(super) use crate::view::fields::online_lobby_waiting as online_lobby_waiting;
pub(super) use crate::view::fields::engine_is_level_loaded as engine_is_level_loaded;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::view::fields::online_lobby_host_player_id as online_lobby_host_player_id;
pub(super) use crate::view::fields::input_local_keyboard_player_index as input_local_keyboard_player_index;
pub(super) use crate::view::fields::online_time_frozen as online_time_frozen;
pub(super) use crate::view::fields::online_coop_cutscene as online_coop_cutscene;
pub(super) use crate::view::fields::online_remote_cutscene_active as online_remote_cutscene_active;
pub(super) use crate::calls::filename_lookup as find_file_path;
pub(super) use crate::online::online::online_is_survival_mode as online_is_survival_mode;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_font as progression_ui_anonymous_namespace_font;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_reward_shortcut as progression_ui_anonymous_namespace_reward_shortcut;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_draw_tier_bar as progression_ui_anonymous_namespace_draw_tier_bar;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_label as progression_ui_anonymous_namespace_label_3;
pub(super) use crate::calls::copied::box_contains as box_contains;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_shop_shortcut as progression_ui_anonymous_namespace_shop_shortcut;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_balance as progression_ui_anonymous_namespace_balance;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_shop as progression_ui_anonymous_namespace_shop;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_stats_column as progression_ui_anonymous_namespace_stats_column_2;
pub(super) use crate::gui::progression_ui::progression_ui_anonymous_namespace_checkpoint_reward as progression_ui_anonymous_namespace_checkpoint_reward;
pub(super) use crate::calls::defaults::progression_ui_anonymous_namespace_label_default1 as progression_ui_anonymous_namespace_label;
pub(super) use crate::calls::defaults::progression_ui_anonymous_namespace_label_default2 as progression_ui_anonymous_namespace_label_2;
pub(super) use crate::calls::defaults::friendly_progression_act_default1 as friendly_progression_act;
pub(super) use crate::calls::defaults::progression_ui_anonymous_namespace_gameplay_stats_default1 as progression_ui_anonymous_namespace_gameplay_stats;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_stats_column_default as progression_ui_anonymous_namespace_stats_column;
pub(super) use crate::calls::copied::progression_ui_anonymous_namespace_gameplay_viewport as progression_ui_anonymous_namespace_gameplay_viewport;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<u32, crate::view::pair::Address>;
pub(super) const init_pair_2: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<u32, crate::view::pair::Address>;
pub(super) const std_min: unsafe fn(Ptr) -> f32 = crate::view::fixed::list_min::<f32>;
pub(super) const std_min_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<f32, false>;
pub(super) const array_size: unsafe fn(Ptr) -> u64 = crate::view::fixed::length::<7>;
pub(super) const array_size_2: unsafe fn(Ptr) -> u64 = crate::view::fixed::length::<2>;
pub(super) const box_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
pub(super) const box_assign_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
pub(super) use crate::json::jsoncpp::api::as_text as value_as_string;

crate::globals::local!(global_arena_score_frame, i32, -1);
crate::globals::local!(global_arena_announcement_frame, i32, -1);
pub(super) use crate::gui::imgui::is_mouse_clicked as im_gui_is_mouse_clicked;
pub(super) use crate::view::release::button as drop_button;
pub(super) use crate::view::globals::progression_thumbnails as global_thumbnails;
pub(super) use crate::view::globals::progression_seats as global_seats;
pub(super) use crate::view::globals::arena_score as global_arena_score;
pub(super) use crate::view::globals::arena_announcement as global_arena_announcement;

crate::globals::owned!(global_layout, 24, Some(crate::json::jsoncpp::api::destroy), crate::globals::empty_json);

crate::globals::owned!(global_brush, 16, Some(crate::asset::assetref::release), crate::asset::assetmanager::sync::texture_asset::init);

pub(super) const init_array: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<168>;
pub(super) use crate::view::release::offer_groups as drop_array;
pub(super) use crate::gui::progression_ui::panel::transfer as init_panel;
pub(super) use crate::gui::progression_ui::panel::destroy as drop_panel;
pub(super) const std_to_string: unsafe fn(Ptr, i64) = crate::text::edit::decimal::<i64>;

pub(super) use crate::precision::log1p as log1p;
pub(super) use crate::precision::sin as sin;
