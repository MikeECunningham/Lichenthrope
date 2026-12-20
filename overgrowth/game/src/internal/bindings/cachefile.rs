// Imports for Internal/cachefile. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::filesystem::find_file_paths as find_file_paths;
pub(super) use crate::internal::checksum::checksum as checksum;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v7 as std_add;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::assign_c as basic_string_assign;
unsafe extern "C" {
    #[link_name = "lich_latest_cache"] pub(super) fn lich_latest_cache(a0: Ptr, a1: i32) -> i32;
}
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;

pub(super) const init_array_mod_id: unsafe fn(Ptr) = crate::internal::filesystem::clear_mod_ids::<5>;
pub(super) use crate::internal::asset_io::modified as get_date_modified_int64;
