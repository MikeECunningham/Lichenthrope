// Imports for Objects/envobjectattach. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::connections::ATTACHED, vector_resize, resize(object: Ptr, a0: u64));
pub(super) use crate::view::buffers::store as memwrite;
pub(super) use crate::view::buffers::read_at as memread;
