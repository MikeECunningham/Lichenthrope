// Imports for Internal/file_descriptor. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::compat::fileio::my_fopen as my_fopen;

pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::sdk::vector_resize_v5 as vector_resize;
unsafe extern "C" {
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "ferror"] pub(super) fn ferror(a0: Ptr) -> i32;
    #[link_name = "perror"] pub(super) fn perror(s: Ptr);
    #[link_name = "feof"] pub(super) fn feof(a0: Ptr) -> i32;
    #[link_name = "fwrite"] pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "ftell"] pub(super) fn ftell(a0: Ptr) -> i64;
    #[link_name = "fseek"] pub(super) fn fseek(a0: Ptr, a1: i64, a2: i32) -> i32;
}
