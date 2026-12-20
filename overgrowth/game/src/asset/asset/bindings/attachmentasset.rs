// Imports for Asset/Asset/attachmentasset. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::attachmentasset::attachment_clear as attachment_clear;

pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
