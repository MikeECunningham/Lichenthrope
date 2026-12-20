pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref as init_texture_ref;
// Imports for Asset/Asset/animationeffect. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::animationeffect::animation_effect_clear as animation_effect_clear;
pub(super) use crate::internal::filesystem::file_exists_3 as file_exists;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::animationeffect::animation_effect_reader_dispose as animation_effect_reader_dispose;

pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::init_ti_xml_handle as init_ti_xml_handle;
pub(super) use crate::sdk::ti_xml_handle_first_child_element as ti_xml_handle_first_child_element;
pub(super) use crate::sdk::ti_xml_handle_to_element as ti_xml_handle_to_element;
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document,
    query_int as ti_xml_element_query_int_attribute,
};
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::clear as asset_ref_clear;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_2;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::animation_effect::init as init_asset_ref;

crate::view::vector::bind!(crate::asset::assetref::TEXTURES, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::asset::assetref::TEXTURES, vector_clear, clear(object: Ptr));
pub(super) use crate::internal::printing::format_si as format_string;
pub(super) use crate::internal::printing::format_i as format_string_2;
pub(super) use crate::calls::load_xml_retryable as load_xml_retryable;

pub(super) use crate::precision::logf as logf;
