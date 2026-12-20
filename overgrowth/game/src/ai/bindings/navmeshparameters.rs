// Imports for AI/navmeshparameters. Keep the C ABI signatures in sync with the storage bindings.


pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::sdk::ti_xml_element_query_string_attribute as ti_xml_element_query_string_attribute;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::xml::nodes::{
    set_number as ti_xml_element_set_double_attribute,
    set_text as ti_xml_element_set_attribute,
};
