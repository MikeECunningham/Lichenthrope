pub(super) use crate::internal::cachefile::close as drop_scoped_file_closer;
pub(super) use crate::internal::cachefile::hold as init_scoped_file_closer;
// Imports for Asset/Asset/averagecolorasset. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::cachefile::cache_file_check_for_cache_2 as cache_file_check_for_cache;
pub(super) use crate::asset::asset::averagecolorasset::average_color_read_cache_file as average_color_read_cache_file;
pub(super) use crate::internal::filesystem::find_image_path_2 as find_image_path;
pub(super) use crate::asset::asset::averagecolorasset::average_color_write_cache_file as average_color_write_cache_file;
pub(super) use crate::compat::fileio::my_fopen as my_fopen;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::sdk::std_add_v5 as std_add;
pub(super) use crate::graphics::textures::get_average_color as get_average_color;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
unsafe extern "C" {
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fwrite"] pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
}
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;

pub(super) use crate::internal::modloading::init_empty_id as init_mod_id;
