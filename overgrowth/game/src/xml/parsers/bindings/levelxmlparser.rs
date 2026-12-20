pub(super) use crate::dispatch::resources::level_xml_parser_clear as level_xml_parser_clear;
// Imports for XML/Parsers/levelxmlparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::internal::filesystem::create_parent_dirs as create_parent_dirs;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::utility::hash::murmur_hash_to_string as murmur_hash_to_string;
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document_2,
    document_named as init_ti_xml_document,
    first_named as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
    link as ti_xml_node_link_end_child,
    save as ti_xml_document_save_file,
};
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::file_hash_asset::open as asset_manager_load_sync;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::view::factory::ti_xml_declaration as new_ti_xml_declaration;
pub(super) const new_ti_xml_text: unsafe fn(Ptr) -> Ptr = crate::view::factory::xml_text::<false>;
pub(super) const new_ti_xml_text_2: unsafe fn(Ptr) -> Ptr = crate::view::factory::xml_text::<true>;
