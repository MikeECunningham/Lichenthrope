pub(super) use crate::compat::unix::unix_compat::case_correct_filename as case_correct_filename;
// Imports for Compat/UNIX/unix_compat. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::memory::allocation::og_free as og_free;
pub(super) use crate::memory::allocation::og_malloc as og_malloc;
pub(super) use crate::compat::unix::unix_compat::case_correct_2 as case_correct;
pub(super) use crate::compat::unix::unix_compat::get_deep_manifest as get_deep_manifest;
pub(super) use crate::internal::filesystem::check_file_access as check_file_access;

pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::append_c as basic_string_add_assign;
pub(super) use crate::text::move_to as init_basic_string_3;
pub(super) use crate::sdk::std_add_v8 as std_add;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::sdk::std_add_v3 as std_add_2;
pub(super) use crate::sdk::std_add_v6 as std_add_3;
pub(super) use crate::sdk::vector_push_back_v4 as vector_push_back;
unsafe extern "C" {
    #[link_name = "getcwd"] pub(super) fn getcwd(a0: Ptr, a1: u64) -> Ptr;
    #[link_name = "getenv"] pub(super) fn getenv(a0: Ptr) -> Ptr;
    #[link_name = "strcpy"] pub(super) fn strcpy(a0: Ptr, a1: Ptr) -> Ptr;
    #[link_name = "access"] pub(super) fn access(a0: Ptr, a1: i32) -> i32;
    #[link_name = "strrchr"] pub(super) fn strrchr(a0: Ptr, a1: i32) -> Ptr;
    #[link_name = "opendir"] pub(super) fn opendir(a0: Ptr) -> Ptr;
    #[link_name = "readdir"] pub(super) fn readdir(a0: Ptr) -> Ptr;
    #[link_name = "strcasecmp"] pub(super) fn strcasecmp(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "closedir"] pub(super) fn closedir(a0: Ptr) -> i32;
    #[link_name = "strncpy"] pub(super) fn strncpy(a0: Ptr, a1: Ptr, a2: u64) -> Ptr;
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "lstat"] pub(super) fn lstat(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "readdir_r"] pub(super) fn readdir_r(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
    #[link_name = "stat"] pub(super) fn stat(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "mkdir"] pub(super) fn mkdir(a0: Ptr, a1: u32) -> i32;
    #[link_name = "rename"] pub(super) fn rename(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "remove"] pub(super) fn remove(a0: Ptr) -> i32;
    #[link_name = "fopen"] pub(super) fn fopen(a0: Ptr, a1: Ptr) -> Ptr;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
}
pub(super) use crate::internal::printing::format_s as format_string;
