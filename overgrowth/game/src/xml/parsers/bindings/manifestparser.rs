pub(super) use crate::dispatch::xml::next_sibling as ti_xml_node_next_sibling;
pub(super) use crate::dispatch::resources::manifest_xml_parser_clear as manifest_xml_parser_clear;
// Imports for XML/Parsers/manifestparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::text::copy as init_basic_string;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_v2 as ti_xml_handle_first_child;
pub(super) use crate::sdk::ti_xml_handle_to_node as ti_xml_handle_to_node;
pub(super) use crate::sdk::ti_xml_node_to_element as ti_xml_node_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::from_c as init_basic_string_3;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    child as ti_xml_node_first_child,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    sibling as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "_ZN11CommonRegexC1Ev"] pub(super) fn init_common_regex(object: Ptr);
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "_ZN11CommonRegex8saysTrueEPKc"] pub(super) fn common_regex_says_true(object: Ptr, a0: Ptr) -> bool;
}
pub(super) use crate::view::owners::vector as init_vector_4;
pub(super) use crate::view::owners::vector as init_vector_5;
pub(super) use crate::view::owners::vector as init_vector_6;

crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::ITEMS, init_vector, init_copy(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::BUILT, init_vector_2, init_copy(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::GENERATED, init_vector_3, init_copy(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::BUILT, drop_vector, free(object: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::GENERATED, drop_vector_2, free(object: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::ITEMS, drop_vector_3, free(object: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::ITEMS, vector_push_back, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::BUILT, vector_push_back_2, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::xml::parsers::manifestparser::descriptors::GENERATED, vector_push_back_3, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::view::release::manifest_item as drop_item;
pub(super) use crate::view::release::generator_result as drop_generator_result;
pub(super) use crate::calls::owned::initialize_item_item as init_item;
pub(super) use crate::calls::owned::initialize_generator_result_generator_result as init_generator_result;
pub(super) use crate::xml::parsers::manifestparser::descriptors::builder as init_builder_result;
pub(super) use crate::xml::parsers::manifestparser::descriptors::drop_builder as drop_builder_result;
pub(super) use crate::xml::parsers::manifestparser::descriptors::manifest as init_manifest;
pub(super) use crate::xml::parsers::manifestparser::descriptors::destroy as drop_manifest;
pub(super) use crate::xml::parsers::manifestparser::descriptors::assign as manifest_assign;

pub(super) use super::descriptors::empty as init_manifest_2;
