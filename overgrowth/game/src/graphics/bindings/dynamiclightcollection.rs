// Imports for Graphics/dynamiclightcollection. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::view::iter::copy as init_normal_iterator;

crate::view::vector::bind!(crate::view::records::geometry::DYNAMIC_LIGHT, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::DYNAMIC_LIGHT, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
