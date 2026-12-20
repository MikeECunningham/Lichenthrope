// Imports for Compat/fileio. Keep the C ABI signatures in sync with the storage bindings.
#[cfg(unix)]
use crate::Ptr;

pub(super) use crate::internal::filesystem::create_parent_dirs_2 as create_parent_dirs;

pub(super) use crate::sdk::open_input as basic_ifstream_open;
pub(super) use crate::sdk::open_output as basic_ofstream_open;
unsafe extern "C" {
    #[cfg(unix)]
    #[link_name = "fopen"]
    pub(super) fn fopen(a0: Ptr, a1: Ptr) -> Ptr;
}

#[cfg(windows)]
pub(super) use crate::compat::windows::fopen;
