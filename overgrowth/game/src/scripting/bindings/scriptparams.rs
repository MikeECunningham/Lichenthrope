pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::scripting::scriptparams::owned::assign as script_param_assign;
pub(super) use crate::scripting::scriptparams::owned::copy as init_script_param;
pub(super) use crate::scripting::scriptparams::owned::destroy as drop_script_param;
pub(super) use crate::scripting::scriptparams::owned::different as std_different_3;
pub(super) use crate::scripting::scriptparams::owned::drop_pair;
pub(super) use crate::scripting::scriptparams::owned::editor as script_param_editor;
pub(super) use crate::scripting::scriptparams::owned::init as init_script_param_2;
pub(super) use crate::scripting::scriptparams::owned::is_float as script_param_is_float;
pub(super) use crate::scripting::scriptparams::owned::is_int as script_param_is_int;
pub(super) use crate::scripting::scriptparams::owned::is_json as script_param_is_json;
pub(super) use crate::scripting::scriptparams::owned::is_string as script_param_is_string;
pub(super) use crate::scripting::scriptparams::owned::pair as init_pair;
// Imports for Scripting/scriptparams. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::game::level::read_level_hook_float_parameter;
pub(super) use crate::json::jsonhelper::simple_json_wrapper_parse_string;
pub(super) use crate::online::online::online_is_active;
pub(super) use crate::online::online::online_send_int_float_script_param;
pub(super) use crate::online::online::online_send_string_script_param;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace;
pub(super) use crate::scripting::angelscript::ascontext::as_context_type_exists;
pub(super) use crate::scripting::scriptparams::editor_equal;
pub(super) use crate::scripting::scriptparams::editor_read_from_ram;
pub(super) use crate::scripting::scriptparams::editor_set_checkbox;
pub(super) use crate::scripting::scriptparams::editor_set_custom_window_launcher;
pub(super) use crate::scripting::scriptparams::editor_set_display_slider;
pub(super) use crate::scripting::scriptparams::editor_set_text_field;
pub(super) use crate::scripting::scriptparams::editor_write_to_ram;
pub(super) use crate::scripting::scriptparams::script_param_get_float;
pub(super) use crate::scripting::scriptparams::script_param_get_int;
pub(super) use crate::scripting::scriptparams::script_param_get_string;
pub(super) use crate::scripting::scriptparams::script_param_read_from_ram;
pub(super) use crate::scripting::scriptparams::script_param_set_float;
pub(super) use crate::scripting::scriptparams::script_param_set_int;
pub(super) use crate::scripting::scriptparams::script_param_set_json;
pub(super) use crate::scripting::scriptparams::script_param_set_json_from_string;
pub(super) use crate::scripting::scriptparams::script_param_set_string;
pub(super) use crate::scripting::scriptparams::script_param_write_to_ram;
pub(super) use crate::scripting::scriptparams::script_param_write_to_xml;
pub(super) use crate::scripting::scriptparams::script_params_as_add_float;
pub(super) use crate::scripting::scriptparams::script_params_as_add_int;
pub(super) use crate::scripting::scriptparams::script_params_as_get_float;
pub(super) use crate::scripting::scriptparams::script_params_has_param;

pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::json::jsoncpp::api::assign as simple_json_wrapper_assign;
pub(super) use crate::json::jsoncpp::api::{
    copy as init_simple_json_wrapper_2, destroy as drop_simple_json_wrapper,
};
pub(super) use crate::json::jsonhelper::object as init_simple_json_wrapper;
pub(super) use crate::json::jsonhelper::simple_json_wrapper_write_string;
pub(super) use crate::runtime::c_string::to_double as atof;
pub(super) use crate::runtime::c_string::to_int as atoi;
pub(super) use crate::scripting::scriptparams::script_param_get_json;
pub(super) use crate::sdk::basic_ostream_append_v3 as basic_ostream_append;
pub(super) use crate::sdk::basic_ostringstream_str;
pub(super) use crate::sdk::basic_string_resize;
pub(super) use crate::sdk::drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_append;
pub(super) use crate::sdk::std_append_v2 as std_append_2;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::write_integer as basic_ostream_append_2;
pub(super) use crate::services::online_instance;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::equal as std_equal_3;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::view::buffers::read_at as memread;
pub(super) use crate::view::buffers::store as memwrite;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::view::globals::null_str as global_null_str;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::equal as std_equal;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree::lookup::find_text as map_find_2;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::size as map_size;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree_ops::scripting_scriptparams_map_assign as map_assign;
pub(super) use crate::view::tree_ops::scripting_scriptparams_map_at as map_at;
pub(super) use crate::view::tree_ops::scripting_scriptparams_map_erase as map_erase;
pub(super) use crate::view::tree_ops::scripting_scriptparams_map_insert as map_insert;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute, first_named as ti_xml_node_first_child_element,
    link as ti_xml_node_link_end_child, next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute, set_int as ti_xml_element_set_attribute_2,
    set_number as ti_xml_element_set_double_attribute, set_text as ti_xml_element_set_attribute,
};
