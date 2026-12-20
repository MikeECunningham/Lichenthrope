// Imports for Compat/platformsetup. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::filesystem::add_path as add_path;
pub(super) use crate::compat::unix::unix_compat::are_same as are_same;
pub(super) use crate::compat::unix::unix_compat::init_write_dir as init_write_dir;
pub(super) use crate::internal::filesystem::create_parent_dirs_2 as create_parent_dirs;
pub(super) use crate::compat::unix::unix_compat::working_dir as working_dir;
pub(super) use crate::internal::filesystem::check_file_access as check_file_access;
pub(super) use crate::internal::filesystem::check_write_permissions as check_write_permissions;

pub(super) use crate::runtime::length as strlen;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::append_c as basic_string_add_assign;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::sdk::basic_string_pop_back as basic_string_pop_back;
pub(super) use crate::text::last_of as basic_string_find_last_of;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::sdk::std_add_v3 as std_add_2;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_g_game_data_dir;
pub(super) use crate::globals::global_write_path;
unsafe extern "C" {
    #[link_name = "setenv"] pub(super) fn setenv(a0: Ptr, a1: Ptr, a2: i32) -> i32;
    #[link_name = "chdir"] pub(super) fn chdir(a0: Ptr) -> i32;
    #[link_name = "dirname"] pub(super) fn dirname(a0: Ptr) -> Ptr;
    #[link_name = "getcwd"] pub(super) fn getcwd(a0: Ptr, a1: u64) -> Ptr;
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::internal::printing::fatal_s as fatal_error;
