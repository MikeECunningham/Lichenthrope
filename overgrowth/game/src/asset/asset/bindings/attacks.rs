// Imports for Asset/Asset/attacks. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::attacks::attack_clear as attack_clear;
pub(super) use crate::asset::asset::attacks::attack_load as attack_load;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::ti_xml_element_first_attribute as ti_xml_element_first_attribute;
pub(super) use crate::sdk::ti_xml_attribute_name as ti_xml_attribute_name;
pub(super) use crate::sdk::ti_xml_attribute_value as ti_xml_attribute_value;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_parse as ti_xml_document_parse;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::asset::asset::animation::return_animation_asset_ref as return_animation_asset_ref;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
    first_element as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
    next as ti_xml_attribute_next,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
};
unsafe extern "C" {
    #[link_name = "lich_attack"] pub(super) fn lich_attack(a0: Ptr, a1: Ptr);
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetmanager::sync::reaction::open as asset_manager_load_sync;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
pub(super) use crate::dispatch::resources::asset_info_return_paths as asset_info_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as reaction_return_paths;
