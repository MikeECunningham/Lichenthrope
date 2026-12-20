// Imports for JSON/jsonhelper. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::compat::fileio::my_ifstream_open as my_ifstream_open;
pub(super) use crate::json::jsonhelper::simple_json_wrapper_parse_istream as simple_json_wrapper_parse_istream;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::init_value as init_value;
pub(super) use crate::sdk::reader_parse as reader_parse;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::drop_basic_ifstream as drop_basic_ifstream;
pub(super) use crate::sdk::init_basic_ifstream as init_basic_ifstream;
pub(super) use crate::sdk::fast_writer_write as fast_writer_write;
pub(super) use crate::json::jsoncpp::api::destroy as drop_value;
pub(super) use crate::calls::find_file_path_3_with_required as find_file_path;
pub(super) use crate::json::jsoncpp::writer::pretty as styled_writer_write;
pub(super) use crate::json::jsoncpp::reader::from_stream as json_parse_from_stream;
