// Imports for Asset/Asset/filehash. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::utility::hash::get_file_hash as get_file_hash;
pub(super) use crate::internal::path::valid as path_is_valid;
pub(super) use crate::calls::asset_in as find_file_path;
pub(super) use crate::internal::path::absolute_string as path_get_abs_path_str;
