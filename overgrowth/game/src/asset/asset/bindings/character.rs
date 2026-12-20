// Imports for Asset/Asset/character. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::character::character_load as character_load;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::internal::filesystem::get_morph_path as get_morph_path;
pub(super) use crate::asset::asset::animation::return_animation_asset_ref as return_animation_asset_ref;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document,
    first_element as ti_xml_document_root_element,
};
unsafe extern "C" {
    #[link_name = "lich_character"] pub(super) fn lich_character(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr);
}
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_3;
pub(super) use crate::asset::assetref::get as asset_ref_get_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref_4;
pub(super) use crate::asset::assetref::get as asset_ref_get_4;
pub(super) use crate::asset::assetref::release as drop_asset_ref_5;
pub(super) use crate::asset::assetref::get as asset_ref_get_5;
pub(super) use crate::asset::assetmanager::sync::object_file::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::material::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::attack::open as asset_manager_load_sync_3;
pub(super) use crate::asset::assetmanager::sync::voice_file::open as asset_manager_load_sync_4;

crate::view::vector::bind!(crate::view::records::geometry::MORPHS, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::MORPHS, vector_push_back, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::MORPH_RANGES, vector_push_back_2, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear;
pub(super) use crate::view::tree_ops::sdk_set_clear_v3 as set_clear;
pub(super) use crate::view::tree_ops::sdk_map_at_v5 as map_at;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::tree_ops::sdk_map_at_v2 as map_at_2;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;
pub(super) use crate::dispatch::resources::asset_info_return_paths as object_file_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as material_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as asset_info_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as attack_return_paths;
pub(super) use crate::dispatch::resources::asset_info_return_paths as voice_file_return_paths;
pub(super) use crate::text::destroy as drop_morph_info;
pub(super) use crate::text::destroy as drop_morph_meta_info;
