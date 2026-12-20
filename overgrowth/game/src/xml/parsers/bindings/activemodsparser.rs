pub(super) use crate::dispatch::resources::parser_clear as active_mods_parser_clear;
// Imports for XML/Parsers/activemodsparser. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::checksum::checksum as checksum;
pub(super) use crate::xml::parsers::activemodsparser::active_mods_parser_serialize_into as active_mods_parser_serialize_into;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::xml::parsers::activemodsparser::{
    initialize_mod_instance_mod_instance as init_mod_instance,
    initialize_mod_instance_mod_instance_2 as init_mod_instance_2,
};
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document_2,
    document_named as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_named as ti_xml_node_first_child_element,
    link as ti_xml_node_link_end_child,
    next_element as ti_xml_node_next_sibling_element,
    save as ti_xml_document_save_file,
    set_text as ti_xml_element_set_attribute,
};
unsafe extern "C" {
    #[link_name = "_Z8saysTruePKc"] pub(super) fn says_true(a0: Ptr) -> i32;
}
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::assets::ACTIVE_MODS, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::ACTIVE_MODS, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::runtime::c_string::copy_terminated as strscpy;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) use crate::view::factory::ti_xml_declaration as new_ti_xml_declaration;

pub(super) const mod_instance_assign: unsafe fn(Ptr,Ptr)->Ptr=crate::view::fixed::assign::<108>;
