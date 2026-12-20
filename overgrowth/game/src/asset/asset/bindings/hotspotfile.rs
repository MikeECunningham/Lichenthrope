// Imports for Asset/Asset/hotspotfile. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::xml::xml_helper::xml_helper_get_node_value as xml_helper_get_node_value;

pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file as ti_xml_document_load_file;
pub(super) use crate::xml::nodes::document_named as init_ti_xml_document;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
