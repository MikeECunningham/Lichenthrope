// Imports for Graphics/lipsyncsystem. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::sdk::drop_basic_ifstream as drop_basic_ifstream;
pub(super) use crate::sdk::init_basic_ifstream as init_basic_ifstream;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::cast_basic_ios as cast_basic_ios;
pub(super) use crate::sdk::basic_ios_fail as basic_ios_fail;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::basic_ios_eof as basic_ios_eof;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::basic_string_push_back as basic_string_push_back;
pub(super) use crate::sdk::stream_get as basic_istream_get;

crate::view::vector::bind!(crate::view::records::containers::BY_NAME, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::containers::BY_ID, vector_resize_2, resize(object: Ptr, a0: u64));
pub(super) use crate::view::tree_ops::sdk_map_at_v3 as map_at;
pub(super) use crate::view::tree_ops::sdk_map_at_v8 as map_at_2;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::calls::defaults::my_ifstream_open_default1 as my_ifstream_open;
