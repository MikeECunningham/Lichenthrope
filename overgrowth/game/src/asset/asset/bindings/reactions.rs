// Imports for Asset/Asset/reactions. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::reactions::reaction_load as reaction_load;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::vector_clear_v4 as vector_clear;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::different_c as std_different;
pub(super) use crate::sdk::vector_emplace_back as vector_emplace_back;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::asset::asset::animation::return_animation_asset_ref as return_animation_asset_ref;
pub(super) use crate::xml::nodes::document as init_ti_xml_document;
unsafe extern "C" {
    #[link_name = "lich_reaction"] pub(super) fn lich_reaction(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
    #[link_name = "lich_reaction_choice"] pub(super) fn lich_reaction_choice(a0: f32, a1: u64) -> u64;
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
