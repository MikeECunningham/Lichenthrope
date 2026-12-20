pub(super) use crate::view::fields::skeleton_asset_checksum as skeleton_asset_checksum;
// Imports for Asset/Asset/skeletonasset. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::checksum::checksum as checksum;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::models::models_get_model as models_get_model;
pub(super) use crate::compat::fileio::my_fopen as my_fopen;
pub(super) use crate::asset::asset::skeletonasset::skeleton_asset_get_data as skeleton_asset_get_data;

pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::from_bytes as init_basic_string;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::ti_xml_document_error as ti_xml_document_error;
pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::services::models_instance;
pub(super) use crate::sdk::write_unsigned as basic_ostream_append;
pub(super) use crate::xml::nodes::{
    attribute as ti_xml_element_attribute,
    document_named as init_ti_xml_document,
};
unsafe extern "C" {
    #[link_name = "fseek"] pub(super) fn fseek(a0: Ptr, a1: i64, a2: i32) -> i32;
    #[link_name = "ftell"] pub(super) fn ftell(a0: Ptr) -> i64;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::skeleton_asset::init as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::skeleton_asset::open as asset_manager_load_sync;

crate::view::vector::bind!(crate::view::records::MATRIX, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::construct!(crate::view::records::MATRIX, vector_emplace_back(object: Ptr, a0: Ptr), |dst| {
        crate::math::mat4::initialize_mat4_mat4_3(dst, a0.cast::<Ptr>().read());
});
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::calls::models_load_model_with_flags as models_load_model;
pub(super) use crate::text::stream_vec3 as append;
pub(super) use crate::view::flat::mutation::bone as flat_hash_map_at;
