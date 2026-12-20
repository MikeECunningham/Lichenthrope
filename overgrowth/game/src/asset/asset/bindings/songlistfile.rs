// Imports for Asset/Asset/songlistfile. Keep the C ABI signatures in sync with the storage bindings.


pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    next_element as ti_xml_node_next_sibling_element,
};
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear;
pub(super) use crate::view::tree_ops::sdk_map_at_v2 as map_at;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
