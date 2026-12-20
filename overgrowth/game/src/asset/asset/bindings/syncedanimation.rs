pub(super) use crate::dispatch::values::animation_events as animation_asset_get_events;
pub(super) use crate::dispatch::resources::animation_asset_is_looping as animation_asset_is_looping;
pub(super) use crate::dispatch::resources::animation_asset_get_matrices as animation_asset_get_matrices;
pub(super) use crate::dispatch::resources::animation_asset_get_frequency as animation_asset_get_frequency;
pub(super) use crate::dispatch::resources::animation_asset_get_ground_speed as animation_asset_get_ground_speed;
pub(super) use crate::dispatch::resources::animation_asset_get_frequency as synced_animation_group_get_frequency;
pub(super) use crate::dispatch::resources::animation_asset_get_active_id as animation_asset_get_active_id;
pub(super) use crate::dispatch::resources::animation_asset_absolute_time_from_normalized as animation_asset_absolute_time_from_normalized;
// Imports for Asset/Asset/syncedanimation. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::animation::retarget as retarget;
pub(super) use crate::asset::asset::syncedanimation::synced_animation_group_clear as synced_animation_group_clear;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::syncedanimation::synced_animation_group_load as synced_animation_group_load;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::equal as std_equal_2;
pub(super) use crate::text::equal_c as std_equal_3;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_first_child as ti_xml_handle_first_child;
pub(super) use crate::sdk::ti_xml_handle_element as ti_xml_handle_element;
pub(super) use crate::text::assign_c as basic_string_assign_3;
pub(super) use crate::sdk::ti_xml_handle_first_child_v2 as ti_xml_handle_first_child_2;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::text::empty as init_basic_string_3;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::asset::asset::animation::mix as mix;
pub(super) use crate::asset::asset::animation::extension as extension;
pub(super) use crate::globals::global_animation_config;
pub(super) use crate::services::physics_instance;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document_named as init_ti_xml_document,
    first_text as ti_xml_element_get_text,
    next_element as ti_xml_node_next_sibling_element,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::asset::assetref::equal as asset_ref_equal;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_star;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_star_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_3;
pub(super) use crate::asset::assetref::get as asset_ref_star_3;
pub(super) use crate::asset::assetref::get as asset_ref_star_4;
pub(super) use crate::asset::assetmanager::sync::animation_asset::init as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::synced_animation_group::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::animation_asset::acquire as init_asset_ref_2;
pub(super) use crate::asset::assetmanager::sync::animation::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::animation_asset::copy as init_asset_ref_3;
pub(super) use crate::view::iter::init as init_normal_iterator;
pub(super) use crate::view::iter::assign as normal_iterator_assign;
pub(super) use crate::view::iter::copy as init_normal_iterator_2;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::take as init_vector_2;

crate::view::vector::bind!(crate::view::records::assets::SAMPLES, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::assets::SAMPLES, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::blend::channels::EVENTS, drop_vector, free(object: Ptr));
crate::view::vector::bind!(crate::blend::channels::EVENTS, vector_assign, assign_move(object: Ptr, a0: Ptr) -> Ptr);
crate::view::vector::bind!(crate::blend::channels::EVENTS, vector_insert, insert_iter(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr));
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::order_ops::asset_asset_syncedanimation_std_sort as std_sort;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::dispatch::resources::asset_info_return_paths as asset_info_return_paths;
pub(super) use crate::view::initial::anim_output as init_anim_output;
pub(super) use crate::calls::owned::synced_animation_group_add_animation as synced_animation_group_add_animation;
pub(super) use crate::blend::output::destroy as drop_anim_output;
pub(super) use crate::blend::output::replace as anim_output_assign;
