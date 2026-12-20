// Imports for Compat/UNIX/unix_filepath. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v5 as std_add;
unsafe extern "C" {
    #[link_name = "getcwd"] pub(super) fn getcwd(a0: Ptr, a1: u64) -> Ptr;
}
