pub(super) use crate::gui::controls::ui_tree_node_ex as im_gui_tree_node_ex;
pub(super) use crate::gui::controls::ui_push_id_int as im_gui_push_id;
pub(super) use crate::gui::controls::ui_checkbox as im_gui_checkbox;
pub(super) use crate::gui::controls::ui_push_style_color as im_gui_push_style_color;
pub(super) use crate::gui::controls::ui_pop_style_color as im_gui_pop_style_color;
pub(super) use crate::gui::controls::ui_pop_id as im_gui_pop_id;
pub(super) use crate::gui::controls::ui_begin_tooltip as im_gui_begin_tooltip;
pub(super) use crate::gui::controls::ui_push_text_wrap_pos as im_gui_push_text_wrap_pos;
pub(super) use crate::gui::controls::ui_pop_text_wrap_pos as im_gui_pop_text_wrap_pos;
pub(super) use crate::gui::controls::ui_end_tooltip as im_gui_end_tooltip;
pub(super) use crate::gui::controls::ui_tree_pop as im_gui_tree_pop;
pub(super) use crate::gui::controls::ui_end_child as im_gui_end_child;
pub(super) use crate::gui::controls::ui_push_style_var_scalar as im_gui_push_style_var;
pub(super) use crate::gui::controls::ui_separator as im_gui_separator;
pub(super) use crate::gui::controls::ui_next_column as im_gui_next_column;
pub(super) use crate::gui::controls::ui_push_id as im_gui_push_id_2;
pub(super) use crate::gui::controls::ui_set_next_window_size as im_gui_set_next_window_size;
pub(super) use crate::gui::controls::ui_end as im_gui_end;
pub(super) use crate::gui::controls::ui_begin_menu_bar as im_gui_begin_menu_bar;
pub(super) use crate::gui::controls::ui_end_menu as im_gui_end_menu;
pub(super) use crate::gui::controls::ui_end_menu_bar as im_gui_end_menu_bar;
pub(super) use crate::gui::dimgui::modmenu::can_activate_mod_instance as can_activate_mod_instance;
pub(super) use crate::gui::dimgui::modmenu::imgui_draw_parameter as imgui_draw_parameter;
pub(super) use crate::gui::dimgui::modmenu::mod_activation_changed as mod_activation_changed;
pub(super) use crate::gui::dimgui::modmenu::draw_advanced_mod_menu as draw_advanced_mod_menu;
pub(super) use crate::gui::dimgui::modmenu::draw_simple_mod_menu as draw_simple_mod_menu;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
// Imports for GUI/dimgui/modmenu. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::modloading::mod_loading_instance as mod_loading_instance;
pub(super) use crate::internal::modloading::mod_instance_is_core as mod_instance_is_core;
pub(super) use crate::internal::modloading::mod_instance_can_activate as mod_instance_can_activate;
pub(super) use crate::internal::modloading::mod_instance_is_active as mod_instance_is_active;
pub(super) use crate::internal::modloading::mod_instance_activate as mod_instance_activate;
pub(super) use crate::internal::modloading::mod_loading_get_mods as mod_loading_get_mods;
pub(super) use crate::internal::modloading::mod_instance_is_installed as mod_instance_is_installed;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::textures::textures_ensure_in_vram_2 as textures_ensure_in_vram;
pub(super) use crate::graphics::textures::textures_im_gui_texture_id_2 as textures_im_gui_texture_id;
pub(super) use crate::internal::modloading::mod_instance_get_modsource_string as mod_instance_get_modsource_string;
pub(super) use crate::internal::modloading::mod_instance_is_valid as mod_instance_is_valid;
pub(super) use crate::main::engine::engine_generate_level_cache as engine_generate_level_cache;
pub(super) use crate::internal::modloading::mod_loading_register_callback as mod_loading_register_callback;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::runtime::length as strlen;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::drop_vector as drop_vector_3;
pub(super) use crate::internal::modloading::mod_instance_get_sid as mod_instance_get_sid;
pub(super) use crate::internal::modloading::mod_instance_get_validity_errors as mod_instance_get_validity_errors;
pub(super) use crate::internal::filesystem::assemble_path as assemble_path;
pub(super) use crate::asset::asset::texture::texture_asset_get_texture_ref as texture_asset_get_texture_ref;
pub(super) use crate::internal::modloading::mod_instance_get_tags_list_string as mod_instance_get_tags_list_string;
pub(super) use crate::internal::modloading::mod_instance_get_validity_errors_arr as mod_instance_get_validity_errors_arr;
pub(super) use crate::view::first_component as fixed_string_as_const_char;
pub(super) use crate::view::first_component as fixed_string_c_str;
pub(super) use crate::view::first_component as fixed_string_c_str_2;
pub(super) use crate::view::first_component as fixed_string_c_str_3;
pub(super) use crate::view::first_component as fixed_string_c_str_4;
pub(super) use crate::globals::global_config;
pub(super) use crate::services::textures_instance;
pub(super) use crate::internal::path::{
    full as path_get_full_path,
    valid as path_is_valid,
};
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;

pub(super) use crate::internal::config::variant::get_ref_c as config_get_ref;
pub(super) use crate::internal::config::variant::assign_bool as string_variant_assign;
pub(super) use crate::internal::printing::format_sss as format_string;
pub(super) use crate::internal::printing::format_ss as format_string_2;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::calls::asset_lookup as find_file_path;
pub(super) use crate::internal::modloading::mod_loading_get_mod_2 as mod_loading_get_mod;
pub(super) use crate::gui::dimgui::modmenu::im_gui_yes_no as im_gui_yes_no;
pub(super) const init_pair_7: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<Ptr, u8>;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) use crate::view::pair::rgba as init_im_vec4;
pub(super) use crate::view::flat::module as sherwood_v3_table_find;
pub(super) const sherwood_v3_table_end: unsafe fn(Ptr, Ptr) = crate::view::flat::end::<24>;
pub(super) use crate::view::iter::equal as ska_detailv3_equal;
pub(super) use crate::view::iter::copy as templated_iterator_as_templated_iterator;
pub(super) const templated_iterator_get: unsafe fn(Ptr) -> Ptr = crate::view::flat::get::<8>;
pub(super) use crate::view::flat::clear_modules as sherwood_v3_table_clear;
pub(super) use crate::view::flat::mutation::insert_module as sherwood_v3_table_insert;

pub(super) static SHOW_MANIFEST: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) static SHOW_UPLOAD_TO_STEAMWORKS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) static SHOW_UPDATE_TO_STEAMWORKS: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) static ADVANCED_MENU: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) use crate::gui::imgui::same_line as im_gui_same_line;
pub(super) use crate::gui::imgui::button as im_gui_button;
pub(super) use crate::gui::imgui::columns as im_gui_columns;
pub(super) use crate::gui::imgui::is_item_hovered as im_gui_is_item_hovered;
pub(super) use crate::gui::imgui::begin_child as im_gui_begin_child;
pub(super) use crate::gui::imgui::image as im_gui_image;
pub(super) use crate::gui::imgui::begin_menu as im_gui_begin_menu;
pub(super) use crate::gui::imgui::pop_style_var as im_gui_pop_style_var;
pub(super) use crate::gui::imgui::text_unformatted as im_gui_text_unformatted;
pub(super) use crate::gui::imgui::selectable_3 as im_gui_selectable;



pub(super) use crate::view::globals::activation_checks as global_mod_can_activate_check_cache_map;
pub(super) use crate::view::globals::activation_listener as global_imgui_mod_loading_callback;
