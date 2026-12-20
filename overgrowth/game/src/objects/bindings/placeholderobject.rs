pub(super) use crate::dispatch::object::get_type as placeholder_object_get_type;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
// Imports for Objects/placeholderobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::objects::placeholderobject::placeholder_object_dispose_preview_objects as placeholder_object_dispose_preview_objects;
pub(super) use crate::editors::actors_editor::actors_editor_load_entities_from_file as actors_editor_load_entities_from_file;
pub(super) use crate::editors::actors_editor::create_object_from_desc as create_object_from_desc;
pub(super) use crate::objects::placeholderobject::placeholder_object_clear_editor_label as placeholder_object_clear_editor_label;
pub(super) use crate::editors::map_editor::map_editor_is_type_enabled as map_editor_is_type_enabled;
pub(super) use crate::graphics::camera::camera_get_flags as camera_get_flags;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_set_visible as debug_draw_set_visible;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_billboard as debug_draw_add_billboard;
pub(super) use crate::objects::placeholderobject::placeholder_object_draw_editor_label as placeholder_object_draw_editor_label;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_add_int as entity_description_add_int;
pub(super) use crate::game::entity_description::entity_description_add_int_vec as entity_description_add_int_vec;
pub(super) use crate::scripting::scriptparams::script_params_has_param as script_params_has_param;
pub(super) use crate::scripting::scriptparams::script_params_is_param_string as script_params_is_param_string;
pub(super) use crate::scripting::scriptparams::script_params_get_string_val as script_params_get_string_val;
pub(super) use crate::scripting::scriptparams::script_params_as_remove as script_params_as_remove;
pub(super) use crate::scripting::scriptparams::script_params_as_add_string as script_params_as_add_string;
pub(super) use crate::objects::placeholderobject::placeholder_object_set_billboard as placeholder_object_set_billboard;
pub(super) use crate::game::entity_description::entity_description_field_read_string as entity_description_field_read_string;
pub(super) use crate::objects::placeholderobject::placeholder_object_set_preview as placeholder_object_set_preview;
pub(super) use crate::game::entity_description::entity_description_field_read_int_vec as entity_description_field_read_int_vec;
pub(super) use crate::graphics::textures::textures_set_wrap_2 as textures_set_wrap;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::objects::placeholderobject::placeholder_object_connectable as placeholder_object_connectable;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_set_position as debug_draw_set_position;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_remove as debug_draw_remove;

pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::sdk::vector_push_back as vector_push_back_2;
pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::text::assign_c as basic_string_assign_2;
pub(super) use crate::text::different as std_different;
pub(super) use crate::asset::asset::texture::texture_asset_get_texture_ref as texture_asset_get_texture_ref;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::globals::global_g_debug_runtime_disable_placeholder_object_draw;
pub(super) use crate::globals::global_shadow_cache_dirty;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::scale as object_get_scale;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_notify_deleted,
    object_set_from_desc,
};
pub(super) use crate::internal::path::new as init_path;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::owners::vector as init_vector;

crate::view::vector::bind!(crate::view::records::ENTITY, drop_vector, free(object: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::sdk_map_at_v4 as map_at;
pub(super) use crate::internal::printing::plain_i as sprintf;
pub(super) use crate::internal::printing::format_is as format_string;
pub(super) use crate::internal::printing::format_ss as format_string_2;
pub(super) use crate::internal::printing::format_i as format_string_3;
pub(super) use crate::internal::printing::format_s as format_string_4;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::calls::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::initialize as object_initialize;
pub(super) use crate::dispatch::object::set_transformation_matrix as object_set_transformation_matrix;
pub(super) use crate::dispatch::object::get_prefab_parent as object_get_prefab_parent;
pub(super) use crate::objects::message::notify as object_receive_object_message;
pub(super) use crate::objects::object::object_connect_to as object_connect_to;
pub(super) use crate::objects::object::object_disconnect as object_disconnect;
pub(super) use crate::view::allocations::lich_delete_scene_object as delete_object;
pub(super) use crate::graphics::pxdebugdraw::add_white_text as debug_draw_add_text;
pub(super) use crate::view::buffers::read_first as memread;
