pub(super) use crate::objects::hotspot::set_script_file as hotspot_set_script_file;
pub(super) use crate::dispatch::object::reset as hotspot_reset;
pub(super) use crate::dispatch::object::disconnect_local as hotspot_disconnect;
pub(super) use crate::dispatch::object::connect as hotspot_connect_to;
pub(super) use crate::view::fields::object_set_enabled as object_set_enabled;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
pub(super) use crate::scripting::angelscript::arguments::destroy as drop_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::init as init_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::object as as_arglist_add_object;
pub(super) use crate::scripting::angelscript::arguments::float as as_arglist_add;
pub(super) use crate::scripting::angelscript::arguments::boolean as as_arglist_add_2;
pub(super) use crate::scripting::angelscript::arguments::destroy_arg as drop_as_arg;
pub(super) use crate::scripting::angelscript::arguments::init_arg as init_as_arg;
pub(super) use crate::scripting::angelscript::arguments::clear as as_arglist_clear;
pub(super) use crate::scripting::angelscript::arguments::integer as as_arglist_add_3;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
// Imports for Objects/hotspot. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::physics::bulletworld::bullet_world_remove_object as bullet_world_remove_object;
pub(super) use crate::physics::bulletworld::bullet_world_create_box as bullet_world_create_box;
pub(super) use crate::physics::bulletobject::bullet_object_set_transform as bullet_object_set_transform;
pub(super) use crate::physics::bulletobject::bullet_object_set_visibility as bullet_object_set_visibility;
pub(super) use crate::physics::bulletobject::bullet_object_fix_discontinuity as bullet_object_fix_discontinuity;
pub(super) use crate::physics::bulletobject::bullet_object_sleep as bullet_object_sleep;
pub(super) use crate::objects::hotspot::hotspot_update_collision_shape as hotspot_update_collision_shape;
pub(super) use crate::internal::filesystem::file_exists_3 as file_exists;
pub(super) use crate::scripting::angelscript::asfuncs::attach_ui_queries as attach_ui_queries;
pub(super) use crate::scripting::angelscript::asfuncs::attach_active_camera as attach_active_camera;
pub(super) use crate::scripting::angelscript::asfuncs::attach_screen_width as attach_screen_width;
pub(super) use crate::scripting::angelscript::asfuncs::attach_physics as attach_physics;
pub(super) use crate::scripting::angelscript::asfuncs::attach_engine as attach_engine;
pub(super) use crate::scripting::angelscript::asfuncs::attach_scenegraph as attach_scenegraph;
pub(super) use crate::graphics::text::attach_text_canvas_texture_to_as_context as attach_text_canvas_texture_to_as_context;
pub(super) use crate::scripting::angelscript::asfuncs::attach_level as attach_level;
pub(super) use crate::scripting::angelscript::asfuncs::attach_interlevel_data as attach_interlevel_data;
pub(super) use crate::scripting::angelscript::asfuncs::attach_placeholder_object as attach_placeholder_object;
pub(super) use crate::scripting::angelscript::asfuncs::attach_token_iterator as attach_token_iterator;
pub(super) use crate::scripting::angelscript::asfuncs::attach_string_convert as attach_string_convert;
pub(super) use crate::scripting::angelscript::asfuncs::attach_messages as attach_messages;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::game::savefile_script::attach_save_file as attach_save_file;
pub(super) use crate::scripting::angelscript::asfuncs::attach_imgui as attach_imgui;
pub(super) use crate::scripting::angelscript::asfuncs::attach_online as attach_online;
pub(super) use crate::graphics::hudimage::hud_images_attach_to_context as hud_images_attach_to_context;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_attach_to_context as as_collisions_attach_to_context;
pub(super) use crate::scripting::scriptparams::script_params_register_script_type as script_params_register_script_type;
pub(super) use crate::scripting::scriptparams::script_params_register_script_instance as script_params_register_script_instance;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_expected_function as as_context_register_expected_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_export_docs as as_context_export_docs;
pub(super) use crate::scripting::angelscript::ascontext::as_context_load_script as as_context_load_script;
pub(super) use crate::graphics::billboard::draw_billboard as draw_billboard;
pub(super) use crate::graphics::hudimage::hud_images_draw as hud_images_draw;
pub(super) use crate::objects::object::object_line_check_editor_cube as object_line_check_editor_cube;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_add_int_vec as entity_description_add_int_vec;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::scripting::angelscript::ascontext::as_context_call_script_function as as_context_call_script_function_3;
pub(super) use crate::scripting::angelscript::ascontext::as_context_get_var_ptr as as_context_get_var_ptr;
pub(super) use crate::game::entity_description::entity_description_field_read_string as entity_description_field_read_string;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::objects::hotspot::hotspot_set_billboard_color_map as hotspot_set_billboard_color_map;
pub(super) use crate::game::entity_description::entity_description_field_read_int_vec as entity_description_field_read_int_vec;
pub(super) use crate::scripting::angelscript::ascontext::as_context_reload as as_context_reload;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_get_element as debug_draw_get_element;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_ribbon_add_point as debug_draw_ribbon_add_point;
pub(super) use crate::scripting::angelscript::ascontext::as_context_has_function as as_context_has_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_get_engine as as_context_get_engine;
pub(super) use crate::scripting::angelscript::ascontext::as_context_has_function_2 as as_context_has_function_2;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;

pub(super) use crate::runtime::magnitude as std_fabs;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::sdk::std_add_v7 as std_add;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::text::empty as init_basic_string_3;
pub(super) use crate::text::different as std_different;
pub(super) use crate::text::different_c as std_different_2;
pub(super) use crate::sdk::vector_push_back_v3 as vector_push_back;
pub(super) use crate::sdk::vector_erase_v2 as vector_erase;
pub(super) use crate::math::quaternions::mat4_from_quaternion as mat4_from_quaternion;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::asset::asset::texture::texture_asset_get_texture_ref as texture_asset_get_texture_ref;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::math::values::normalize as normalize;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_g_debug_runtime_disable_hotspot_draw;
pub(super) use crate::globals::global_g_debug_runtime_disable_hotspot_pre_draw_frame;
pub(super) use crate::globals::global_preview_script_name;
pub(super) use crate::globals::global_script_dir_path;
pub(super) use crate::globals::global_show_script;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::rotation as object_get_rotation;
pub(super) use crate::objects::object::scale as object_get_scale;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_notify_deleted,
    object_receive_object_message_va_list,
    object_set_from_desc,
    object_set_script_params,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    at as c_script_array_at,
    empty as c_script_array_create,
    len as c_script_array_get_size,
    push as c_script_array_insert_last,
    resize as c_script_array_resize,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::reserve as c_script_array_reserve;
unsafe extern "C" {
    #[link_name = "_ZN16btCollisionWorld16updateSingleAabbEP17btCollisionObject"] pub(super) fn bt_collision_world_update_single_aabb(object: Ptr, a0: Ptr);
}
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::valid as asset_ref_valid_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetmanager::sync::hotspot_file::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync_2;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::deque_ops::testing_test_bridge_deque_push_back_2 as queue_push;
pub(super) use crate::view::deque::empty as queue_empty;
pub(super) use crate::view::deque::front as queue_front;
pub(super) use crate::view::deque_ops::testing_test_bridge_deque_pop_front as queue_pop;
pub(super) use crate::internal::printing::format_is as format_string;
pub(super) use crate::internal::printing::format_ss as format_string_2;
pub(super) use crate::internal::printing::format_s as format_string_3;
pub(super) use crate::view::scan::word as std_find;
pub(super) use crate::view::scan_ops::sdk_std_remove as std_remove;
pub(super) use crate::view::borrow::first as unique_ptr_get;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::calls::as_context_call_script_function as as_context_call_script_function;
pub(super) use crate::calls::asset_in as find_file_path;
pub(super) use crate::calls::as_context_call_script_function_with_args as as_context_call_script_function_2;
pub(super) use crate::calls::as_context_call_script_function_2_with_args_reply as as_context_call_script_function_4;
pub(super) use crate::dispatch::object::connected_from as object_connected_from;
pub(super) use crate::dispatch::object::disconnected_from as object_disconnected_from;
pub(super) use crate::physics::body::world as bt_collision_object_get_world_transform;
pub(super) use crate::physics::body::set_previous as bt_collision_object_set_interpolation_world_transform;
pub(super) use crate::physics::body::flags as bt_collision_object_get_collision_flags;
pub(super) use crate::physics::body::set_flags as bt_collision_object_set_collision_flags;
pub(super) use crate::dispatch::script::object_get_address_of_property as as_i_script_object_get_address_of_property;
pub(super) use crate::dispatch::script::object_copy_from as as_i_script_object_copy_from;
pub(super) use crate::dispatch::script::engine_get_type_info_by_decl as as_i_script_engine_get_type_info_by_decl;
pub(super) use crate::dispatch::script::engine_register_interface as as_i_script_engine_register_interface;
pub(super) use crate::objects::message::next_pointer as next_std_string;
pub(super) use crate::objects::message::with_pointer as object_receive_object_message;
pub(super) use crate::calls::defaults::debug_draw_add_ribbon_2_default1 as debug_draw_add_ribbon;
pub(super) use crate::objects::hotspot::get_wind as get_wind;
pub(super) use crate::host_callbacks::ranged_random_float;
pub(super) use crate::view::fixed::as_data as init_as_data;
pub(super) use crate::view::allocations::context::delete as delete_as_context;
pub(super) use crate::view::allocations::collisions::reset as unique_ptr_reset;
pub(super) use crate::gui::imgui::same_line as im_gui_same_line;
pub(super) use crate::gui::imgui::button as im_gui_button;
pub(super) use crate::view::factory::as_context as new_as_context;
pub(super) use crate::view::factory::as_collisions as new_as_collisions;

pub(super) use crate::precision::sinf as std_sin;
pub(super) use crate::precision::cosf as std_cos;
pub(super) use crate::precision::powf as std_pow;
pub(super) use crate::precision::powf as powf;
