pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
// Imports for Internal/levelxml_script. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::internal::levelxml::parse_level_xml as parse_level_xml;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::game::levelinfo::storage::init as init_level_info;
pub(super) use crate::game::levelinfo::storage::destroy as level_info_reader_level_info_reader;
