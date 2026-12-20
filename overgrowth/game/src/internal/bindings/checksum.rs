// Imports for Internal/checksum. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

unsafe extern "C" {
    #[link_name = "lich_file_sum"] pub(super) fn lich_file_sum(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::internal::printing::format_s as format_string;
pub(super) use crate::internal::printing::prompt_kind as display_error;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
