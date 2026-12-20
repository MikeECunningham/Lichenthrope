// Imports for XML/Parsers/assetloadwarningparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document_2,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_named as ti_xml_node_first_child_element,
    link as ti_xml_node_link_end_child,
    save as ti_xml_document_save_file,
    set_text as ti_xml_element_set_attribute,
    sibling as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "_Z11nullAsEmptyPKc"] pub(super) fn null_as_empty(a0: Ptr) -> Ptr;
    #[link_name = "_Z22string_flags_to_uint32PjPKc"] pub(super) fn string_flags_to_uint32(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "_Z15flags_to_stringPcj"] pub(super) fn flags_to_string(a0: Ptr, a1: u32) -> i32;
}
pub(super) use crate::view::tree::begin as set_begin;
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::view::factory::ti_xml_declaration as new_ti_xml_declaration;
