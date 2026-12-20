pub(super) use crate::objects::object::base_dispose as object_dispose;
// Imports for Objects/lightvolume. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_set_from_desc,
};
