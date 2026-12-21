use crate::Ptr;
pub(super) use crate::main::engine::{engine_instance, engine_get_asset_manager};
pub(super) use crate::sdk::{drop_ti_xml_document, init_ti_xml_handle, ti_xml_handle_first_child_element, ti_xml_handle_to_element};
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document,
    query_int as ti_xml_element_query_int_attribute,
};
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::calls::load_xml_retryable;
crate::view::vector::bind!(crate::asset::assetref::TEXTURES, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::asset::assetref::TEXTURES, vector_clear, clear(object: Ptr));
