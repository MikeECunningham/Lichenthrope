// Imports for Graphics/palette. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::sdk::basic_string_resize as basic_string_resize;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    first_named as ti_xml_node_first_child_element,
    link as ti_xml_node_link_end_child,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
    set_int as ti_xml_element_set_attribute_2,
    set_number as ti_xml_element_set_double_attribute,
    set_text as ti_xml_element_set_attribute,
};

crate::view::vector::bind!(crate::view::records::live::COLORS, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::live::COLORS, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::text::destroy as drop_labeled_color;
pub(super) use crate::view::initial::labeled_color as init_labeled_color;
pub(super) use crate::view::buffers::read_at as memread;
pub(super) use crate::view::buffers::store as memwrite;
