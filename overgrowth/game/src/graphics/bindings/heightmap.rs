// Imports for Graphics/heightmap. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::cachefile::cache_file_check_for_cache_2 as cache_file_check_for_cache;
pub(super) use crate::graphics::heightmap::heightmap_image_read_cache_file as heightmap_image_read_cache_file;
pub(super) use crate::internal::filesystem::find_file_path_3 as find_file_path;
pub(super) use crate::graphics::heightmap::heightmap_image_write_cache_file as heightmap_image_write_cache_file;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::append_c as basic_string_add_assign;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::internal::printing::fatal_text as fatal_error_2;
pub(super) use crate::internal::printing::format_sss as format_string;
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;

pub(super) use crate::internal::modloading::init_empty_id as init_mod_id;
