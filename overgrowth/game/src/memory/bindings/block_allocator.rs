// Imports for Memory/block_allocator. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;



crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
