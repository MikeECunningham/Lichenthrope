// Imports for Asset/Asset/material. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::material::material_get_event_2 as material_get_event;
pub(super) use crate::asset::asset::material::material_load as material_load;

pub(super) use crate::text::different_c as std_different;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::sdk::ti_xml_node_to_element as ti_xml_node_to_element;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::ti_xml_node_value as ti_xml_node_value;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::graphics::shaders::get_shader_path as get_shader_path;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    child as ti_xml_node_first_child,
    document as init_ti_xml_document,
    first_element as ti_xml_node_first_child_element,
    named_after as ti_xml_node_iterate_children,
    next_element as ti_xml_node_next_sibling_element,
};
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different_3;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::view::tree::begin as map_begin_2;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_2;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::different as std_different_4;
pub(super) use crate::view::tree::begin as map_begin_3;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_2;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_3;
pub(super) use crate::view::tree::end as map_end_4;
pub(super) use crate::view::tree::different as std_different_5;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get_2;
pub(super) use crate::view::tree::begin as map_begin_4;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_3;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_4;
pub(super) use crate::view::tree::end as map_end_5;
pub(super) use crate::view::tree::different as std_different_6;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetmanager::sync::material::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::sound_group_info::open as asset_manager_load_sync_2;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at as map_at;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_2 as map_at_2;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_3 as map_at_3;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_4 as map_at_4;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_5 as map_at_5;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_6 as map_at_6;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_7 as map_at_7;
pub(super) use crate::view::tree_ops::asset_asset_material_map_at_8 as map_at_8;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
pub(super) use crate::dispatch::resources::asset_info_return_paths as sound_group_info_return_paths;
pub(super) use crate::view::release::material_event as drop_material_event;
pub(super) use crate::view::release::material_decal as drop_material_decal;
pub(super) use crate::text::destroy as drop_material_particle;
pub(super) use crate::view::initial::material_event as init_material_event;
pub(super) use crate::view::initial::material_decal as init_material_decal;
pub(super) use crate::view::initial::material_particle as init_material_particle;
pub(super) use crate::text::assign as material_particle_assign;
pub(super) use crate::view::records::effects::event as material_event_assign;
pub(super) use crate::view::records::effects::decal as material_decal_assign;
