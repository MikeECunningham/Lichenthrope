// Imports for Asset/Asset/particletype. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::particletype::particle_type_clear as particle_type_clear;
pub(super) use crate::xml::xml_helper::get_range as get_range;
pub(super) use crate::asset::asset::particletype::particle_type_load as particle_type_load;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::asset::asset::particletype::load_xmlae_ref as load_xmlae_ref;
pub(super) use crate::asset::asset::particletype::load_xml_tex as load_xml_tex;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    next_element as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_2;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::texture_asset::init as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::animation_effect::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::animation_effect::init as init_asset_ref_2;
pub(super) use crate::internal::printing::format_s as format_string;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
