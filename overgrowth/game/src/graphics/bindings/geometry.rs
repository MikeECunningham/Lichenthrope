pub(super) use crate::graphics::geometry::circle_table as circle_table;
// Imports for Graphics/geometry. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::memory::allocation::og_free as og_free;

pub(super) use crate::runtime::zeroed as calloc;
pub(super) use crate::sdk::vector_push_back_v8 as vector_push_back_2;

crate::view::vector::bind!(crate::view::records::POSITION, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::POSITION, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::internal::printing::fatal_text as fatal_error;

pub(super) use crate::precision::sin as sin;
pub(super) use crate::precision::cos as cos;
pub(super) use crate::precision::cosf as std_cos;
pub(super) use crate::precision::sinf as std_sin;
