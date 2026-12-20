pub(super) use crate::dispatch::xml::ti_xml_element_first_attribute as ti_xml_element_first_attribute;
// Imports for Asset/Asset/item. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::item::item_load as item_load;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::sdk::ti_xml_attribute_value as ti_xml_attribute_value;
pub(super) use crate::sdk::ti_xml_attribute_name as ti_xml_attribute_name;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::first_byte as basic_string_find;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::replace as basic_string_assign_3;
pub(super) use crate::text::suffix as basic_string_substr_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::asset::asset::animation::return_animation_asset_ref as return_animation_asset_ref;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
    next as ti_xml_attribute_next,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_2;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_3;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::different as std_different_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_3;
pub(super) use crate::asset::assetref::get as asset_ref_get_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref_4;
pub(super) use crate::asset::assetref::get as asset_ref_get_4;
pub(super) use crate::asset::assetmanager::sync::object_file::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::attack::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::reaction::open as asset_manager_load_sync_3;

crate::view::vector::bind!(crate::view::records::geometry::WEAPON_LINES, vector_resize, resize(object: Ptr, a0: u64));
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree::lookup::find_text as map_find_2;
pub(super) use crate::view::tree::lookup::find_text as map_find_3;
pub(super) use crate::view::tree_ops::sdk_map_at_v5 as map_at_2;
pub(super) use crate::view::tree_ops::sdk_map_at_v2 as map_at_3;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::tree_ops::asset_asset_item_map_clear as map_clear;
pub(super) use crate::view::tree_ops::asset_asset_item_map_at as map_at;
pub(super) use crate::view::tree_ops::asset_asset_item_map_insert as map_insert;
pub(super) use crate::view::tree_ops::asset_asset_item_map_at_4 as map_at_4;
pub(super) use crate::view::tree_ops::asset_asset_item_map_at_5 as map_at_5;
pub(super) use crate::view::list_ops::sdk_list_push_back as list_push_back;
pub(super) use crate::view::scan::map_char as std_transform;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<crate::view::pair::Text, [f32; 3]>;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, [f32; 3]>;
pub(super) use crate::dispatch::resources::asset_info_return_paths as asset_info_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as object_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as attack_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as reaction_return_paths;
pub(super) use crate::runtime::c_string::to_double as atof;
