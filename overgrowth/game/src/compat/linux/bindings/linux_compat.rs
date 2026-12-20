pub(super) use crate::compat::linux::linux_compat::open_file as open;
pub(super) use crate::compat::linux::linux_compat::create_file as open_2;
// Imports for Compat/Linux/linux_compat. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

unsafe extern "C" {
    #[link_name = "close"] pub(super) fn close(a0: i32) -> i32;
    #[link_name = "fstat"] pub(super) fn fstat(a0: i32, a1: Ptr) -> i32;
    #[link_name = "sendfile"] pub(super) fn sendfile(a0: i32, a1: i32, a2: Ptr, a3: u64) -> i64;
}
