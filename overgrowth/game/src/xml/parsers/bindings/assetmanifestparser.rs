// Imports for XML/Parsers/assetmanifestparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::xml::parsers::assetmanifestparser::initialize_asset_asset as init_asset;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_named as ti_xml_node_first_child_element,
    sibling as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "_Z11nullAsEmptyPKc"] pub(super) fn null_as_empty(a0: Ptr) -> Ptr;
    #[link_name = "_Z17GetAssetTypeValuePKc"] pub(super) fn get_asset_type_value(a0: Ptr) -> u32;
    #[link_name = "_Z8saysTruePKc"] pub(super) fn says_true(a0: Ptr) -> i32;
    #[link_name = "_Z22string_flags_to_uint32PjPKc"] pub(super) fn string_flags_to_uint32(a0: Ptr, a1: Ptr) -> i32;
}

crate::view::vector::bind!(crate::view::records::assets::MANIFEST, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::MANIFEST, vector_clear, clear(object: Ptr));
pub(super) use crate::runtime::c_string::copy_terminated as strscpy;
pub(super) use crate::view::release::manifest_asset as drop_asset;
