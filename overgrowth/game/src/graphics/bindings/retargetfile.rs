// Imports for Graphics/retargetfile. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::retargetfile::animation_retargeter_load as animation_retargeter_load;
pub(super) use crate::xml::xml_helper::load_text as load_text;
pub(super) use crate::memory::allocation::og_free as og_free;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_parse as ti_xml_document_parse;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::sdk::ti_xml_document_error_row as ti_xml_document_error_row;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::sdk::drop_vector as drop_vector;
pub(super) use crate::sdk::vector_push_back_v4 as vector_push_back;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
    next_element as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::equal as std_equal_2;
pub(super) use crate::view::tree::assign as rb_tree_iterator_assign;
pub(super) use crate::view::tree::begin as map_begin_2;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::take as init_vector_2;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear;
pub(super) use crate::view::tree_ops::sdk_map_at_v5 as map_at;
pub(super) use crate::view::tree_ops::graphics_retargetfile_map_at_2 as map_at_2;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::internal::printing::fatal_text as fatal_error_2;
pub(super) use crate::view::scan::string as std_find;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::internal::asset_io::modified as get_date_modified_int64;
