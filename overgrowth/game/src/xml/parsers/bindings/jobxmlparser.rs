pub(super) use crate::dispatch::resources::parser_clear as job_xml_parser_clear;
// Imports for XML/Parsers/jobxmlparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child as ti_xml_handle_first_child;
pub(super) use crate::sdk::ti_xml_handle_element as ti_xml_handle_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::sdk::ti_xml_node_to_element as ti_xml_node_to_element;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::sdk::ti_xml_base_row as ti_xml_base_row;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::xml::nodes::{
    after as ti_xml_node_iterate_children,
    attribute as ti_xml_element_attribute,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_text as ti_xml_element_get_text,
};
unsafe extern "C" {
    #[link_name = "_ZN11CommonRegexC1Ev"] pub(super) fn init_common_regex(object: Ptr);
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "_ZN11CommonRegex8saysTrueEPKc"] pub(super) fn common_regex_says_true(object: Ptr, a0: Ptr) -> bool;
}

crate::view::vector::bind!(crate::view::records::assets::PROCESSORS, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::ITEMS, vector_push_back_3, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::PROCESSORS, vector_push_back_4, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::GENERATORS, vector_push_back_5, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::PROCESSORS, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::view::records::assets::ITEMS, vector_clear_2, clear(object: Ptr));
crate::view::vector::bind!(crate::view::records::assets::PROCESSORS, vector_clear_3, clear(object: Ptr));
pub(super) use crate::dispatch::tools::ti_xml_node_to_comment as ti_xml_node_to_comment;
pub(super) use crate::view::release::searcher as drop_searcher;
pub(super) use crate::view::release::job_item as drop_item;
pub(super) use crate::view::release::builder as drop_builder;
pub(super) use crate::view::release::generator as drop_generator;
pub(super) use crate::view::initial::searcher as init_searcher;
pub(super) use crate::view::initial::job_item as init_item;
pub(super) use crate::view::initial::builder as init_builder;
pub(super) use crate::view::initial::generator as init_generator;
