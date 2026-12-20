pub(super) use crate::view::allocations::delete_array as delete_float;
pub(super) use crate::view::allocations::delete_array as delete_int;
pub(super) const new_array_float: unsafe extern "C" fn(u64) -> Ptr = crate::view::allocations::new_array::<4>;
pub(super) const new_array_int: unsafe extern "C" fn(u64) -> Ptr = crate::view::allocations::new_array::<4>;
// Imports for AI/mesh_loader_obj. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::runtime::copy as memcpy;
