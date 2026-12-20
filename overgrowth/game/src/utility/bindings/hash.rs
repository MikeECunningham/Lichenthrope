// Imports for Utility/hash. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::text::from_bytes as init_basic_string;
unsafe extern "C" {
    #[link_name = "lich_file_hash"] pub(super) fn lich_file_hash(a0: Ptr, a1: Ptr);
    #[link_name = "lich_hash_text"] pub(super) fn lich_hash_text(a0: Ptr, a1: Ptr) -> u64;
}
