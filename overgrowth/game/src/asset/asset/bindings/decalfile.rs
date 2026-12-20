// Imports for Asset/Asset/decalfile. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::xml::xml_helper::xml_helper_get_node_value as xml_helper_get_node_value;
pub(super) use crate::xml::xml_helper::xml_helper_get_node_value_3 as xml_helper_get_node_value_2;

pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v4 as std_add_2;
pub(super) use crate::graphics::shaders::get_shader_path as get_shader_path;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::xml::nodes::{
    assign_document as ti_xml_document_assign,
    document as init_ti_xml_document,
    document_named as init_ti_xml_document_2,
};
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
