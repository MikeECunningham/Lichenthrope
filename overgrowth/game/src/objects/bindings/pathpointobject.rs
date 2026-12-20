pub(super) use crate::dispatch::object::disconnect_origin as path_point_object_disconnect;
pub(super) use crate::dispatch::object::connect_to as path_point_object_connect_to;
pub(super) use crate::dispatch::object::disconnect as path_point_object_disconnect_2;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
// Imports for Objects/pathpointobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_add_int_vec as entity_description_add_int_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_int_vec as entity_description_field_read_int_vec;
pub(super) use crate::scripting::scriptparams::script_params_as_add_float as script_params_as_add_float;
pub(super) use crate::scripting::scriptparams::script_params_as_add_string as script_params_as_add_string;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;
pub(super) use crate::editors::map_editor::map_editor_is_type_enabled as map_editor_is_type_enabled;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_wire_sphere as debug_draw_add_wire_sphere;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;

pub(super) use crate::sdk::vector_push_back as vector_push_back;
pub(super) use crate::sdk::vector_erase as vector_erase;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::globals::global_g_debug_runtime_disable_pathpoint_object_draw;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_notify_deleted,
    object_set_from_desc,
};
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::iter::copy as init_normal_iterator;

crate::view::vector::bind!(crate::view::records::WORD, vector_insert, insert(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr));
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::sdk_map_at_v4 as map_at;
pub(super) use crate::view::scan::word as std_find;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::calls::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::connect_to as object_connect_to;
pub(super) use crate::dispatch::object::disconnect as object_disconnect;
pub(super) use crate::objects::object::object_connect_to as object_connect_to_2;
pub(super) use crate::objects::object::object_disconnect as object_disconnect_2;
