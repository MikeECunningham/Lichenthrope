pub(super) use crate::scripting::scriptparams::owned::init as init_script_param;
pub(super) use crate::scripting::scriptparams::owned::destroy as drop_script_param;
pub(super) use crate::scripting::scriptparams::owned::assign as script_param_assign;
// Imports for Internal/levelxml. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::levelxml::handle_detail_maps as handle_detail_maps;
pub(super) use crate::internal::levelxml::handle_detail_objects as handle_detail_objects;
pub(super) use crate::internal::levelxml::get_bool_field_attribute as get_bool_field_attribute;
pub(super) use crate::internal::levelxml::get_int_field_attribute as get_int_field_attribute;
pub(super) use crate::internal::filesystem::check_file_access as check_file_access;
pub(super) use crate::game::levelinfo::level_info_set_defaults as level_info_set_defaults;
pub(super) use crate::internal::levelxml::get_xml_version_from_doc as get_xml_version_from_doc;
pub(super) use crate::internal::levelxml::extract_level_name as extract_level_name;
pub(super) use crate::internal::levelxml::handle_ambient_sounds as handle_ambient_sounds;
pub(super) use crate::game::entity_description::load_entity_description_list_from_xml as load_entity_description_list_from_xml;
pub(super) use crate::scripting::scriptparams::script_param_set_string as script_param_set_string;
pub(super) use crate::scripting::scriptparams::read_script_parameters_from_xml as read_script_parameters_from_xml;
pub(super) use crate::internal::levelxml::handle_loading_screen as handle_loading_screen;
pub(super) use crate::ai::navmeshparameters::read_nav_mesh_parameters_from_xml as read_nav_mesh_parameters_from_xml;
pub(super) use crate::internal::levelxml::handle_out_of_date as handle_out_of_date;
pub(super) use crate::internal::levelxml::handle_recent_items as handle_recent_items;
pub(super) use crate::internal::levelxml::handle_sky as handle_sky;
pub(super) use crate::internal::levelxml::handle_terrain as handle_terrain;
pub(super) use crate::ai::navmeshparameters::hash_nav_mesh_parameters as hash_nav_mesh_parameters;

pub(super) use crate::text::last_byte as basic_string_rfind;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::assign_c as basic_string_assign_2;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back_2;
pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file_v2 as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::sdk::ti_xml_document_error_row as ti_xml_document_error_row;
pub(super) use crate::text::assign as basic_string_assign_3;
pub(super) use crate::internal::filesystem::sanitize_path_2 as sanitize_path;
pub(super) use crate::game::detailobjectlayer::read_detail_object_layer_xml as read_detail_object_layer_xml;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_element as ti_xml_node_first_child_element,
    first_named as ti_xml_node_first_child_element_2,
    first_text as ti_xml_element_get_text,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
    sibling as ti_xml_node_next_sibling_element_2,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}

crate::view::vector::bind!(crate::game::terraininfo::storage::MAPS, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::game::terraininfo::storage::MAPS, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::game::terraininfo::storage::OBJECTS, vector_clear_2, clear(object: Ptr));
crate::view::vector::bind!(crate::game::terraininfo::storage::OBJECTS, vector_push_back, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::editor::SPAWNERS, vector_push_back_4, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree_ops::gui_dimgui_dimgui_map_at as map_at;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::internal::printing::fatal_s as fatal_error_2;
pub(super) use crate::internal::printing::fatal_ssi as fatal_error_3;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::runtime::c_string::to_double as atof;
pub(super) use crate::view::release::detail_object_layer as drop_detail_object_layer;
pub(super) use crate::view::release::spawner_item as drop_spawner_item;
