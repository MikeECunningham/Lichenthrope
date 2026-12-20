pub(super) use crate::view::allocations::delete_array as delete_unsigned_char;
// Imports for Images/nv_image. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::WIDE, vector_pop_back, pop(object: Ptr));
