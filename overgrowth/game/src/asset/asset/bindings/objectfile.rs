// Imports for Asset/Asset/objectfile. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::filesystem::find_file_path_3 as find_file_path;
pub(super) use crate::xml::xml_helper::xml_helper_get_node_value as xml_helper_get_node_value;
pub(super) use crate::xml::xml_helper::xml_helper_get_node_value_3 as xml_helper_get_node_value_2;
pub(super) use crate::xml::xml_helper::load_attrib_into_string as load_attrib_into_string;
pub(super) use crate::graphics::textures::textures_set_wrap as textures_set_wrap;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::game::detailobjectlayer::detail_object_layer_return_paths as detail_object_layer_return_paths;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element_v2 as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_element as ti_xml_handle_element;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back;
pub(super) use crate::sdk::vector_push_back_v8 as vector_push_back_2;
pub(super) use crate::sdk::ti_xml_element_query_float_attribute as ti_xml_element_query_float_attribute;
pub(super) use crate::sdk::vector_resize_v2 as vector_resize;
pub(super) use crate::sdk::vector_resize_v4 as vector_resize_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::game::detailobjectlayer::read_detail_object_layer_xml as read_detail_object_layer_xml;
pub(super) use crate::graphics::shaders::get_shader_path as get_shader_path;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::xml::nodes::{
    assign_document as ti_xml_document_assign,
    attribute as ti_xml_element_attribute,
    document as init_ti_xml_document,
    document_named as init_ti_xml_document_2,
    first_text as ti_xml_element_get_text,
    next_element as ti_xml_node_next_sibling_element,
    query_int as ti_xml_element_query_int_attribute,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::material::open as asset_manager_load_sync_3;

crate::view::vector::bind!(crate::game::terraininfo::storage::OBJECTS, vector_push_back_3, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::dispatch::resources::asset_info_return_paths as material_return_paths;
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;
pub(super) use crate::view::release::detail_object_layer as drop_detail_object_layer;

pub(super) use crate::internal::modloading::init_empty_id as init_mod_id;

pub(super) use crate::precision::powf as std_pow;
