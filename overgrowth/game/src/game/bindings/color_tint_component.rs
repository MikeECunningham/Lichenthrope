// Imports for Game/color_tint_component. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::game::entity_description::entity_description_add_vec3 as entity_description_add_vec3;
pub(super) use crate::game::entity_description::entity_description_add_float as entity_description_add_float;

pub(super) use crate::xml::nodes::{
    query_double as ti_xml_element_query_double_attribute,
    set_number as ti_xml_element_set_double_attribute,
};
pub(super) use crate::objects::message::next_pointer as next_vec3;
pub(super) use crate::objects::message::next_pointer as next_float;
pub(super) use crate::view::buffers::read_first as memread;
