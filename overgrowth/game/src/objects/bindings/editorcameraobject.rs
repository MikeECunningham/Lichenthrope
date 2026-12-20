// Imports for Objects/editorcameraobject. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::internal::printing::format_i as format_string;
pub(super) use crate::internal::printing::format_s as format_string_2;
