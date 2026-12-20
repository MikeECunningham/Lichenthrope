// Imports for Memory/allocation. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::runtime::allocation as malloc;
pub(super) use crate::runtime::release as free;
pub(super) use crate::globals::global_alloc;
unsafe extern "C" {
    #[link_name = "_ZN14StackAllocator4InitEPvm"] pub(super) fn stack_allocator_init(object: Ptr, a0: Ptr, a1: u64);
    #[link_name = "_ZN14StackAllocator7DisposeEv"] pub(super) fn stack_allocator_dispose(object: Ptr);
    #[link_name = "_ZN14StackAllocator4FreeEPv"] pub(super) fn stack_allocator_free(object: Ptr, a0: Ptr);
}
pub(super) use crate::internal::printing::fatal_text as fatal_error;
