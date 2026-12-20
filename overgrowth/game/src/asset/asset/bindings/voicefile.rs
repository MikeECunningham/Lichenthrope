// Imports for Asset/Asset/voicefile. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::ti_xml_document_error_desc as ti_xml_document_error_desc;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    next_element as ti_xml_node_next_sibling_element,
};
pub(super) use crate::view::tree::init as init_rb_tree_iterator;
pub(super) use crate::view::tree::assign as rb_tree_iterator_assign;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::sound_group_info::open as asset_manager_load_sync;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear;
pub(super) use crate::view::tree_ops::sdk_map_at_v2 as map_at;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::dispatch::resources::asset_info_return_paths as sound_group_info_return_paths;
pub(super) use crate::calls::owned::load_xml as load_xml;
