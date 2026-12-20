pub(super) use crate::internal::cachefile::close as drop_scoped_file_closer;
pub(super) use crate::internal::cachefile::hold as init_scoped_file_closer;
// Imports for Asset/Asset/image_sampler. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::image_sampler::image_sampler_read_cache_file;
pub(super) use crate::asset::asset::image_sampler::image_sampler_write_cache_file;
pub(super) use crate::compat::fileio::my_fopen;
pub(super) use crate::internal::cachefile::cache_file_check_for_cache_2 as cache_file_check_for_cache;
pub(super) use crate::internal::filesystem::find_image_path_2 as find_image_path;

pub(super) use crate::internal::filesystem::get_write_path;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::from_c as init_basic_string_2;
unsafe extern "C" {
    #[link_name = "lich_detail_sample"]
    pub(super) fn lich_detail_sample(
        a0: Ptr,
        a1: u64,
        a2: i32,
        a3: i32,
        a4: f32,
        a5: f32,
        a6: bool,
        a7: Ptr,
    );
    #[link_name = "fread"]
    pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[cfg_attr(unix, link_name = "__errno_location")]
    #[cfg_attr(windows, link_name = "_errno")]
    pub(super) fn errno_location() -> Ptr;
    #[link_name = "strerror"]
    pub(super) fn strerror(a0: i32) -> Ptr;
    #[link_name = "fwrite"]
    pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
}

crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize,
    resize(object: Ptr, a0: u64)
);
pub(super) use crate::internal::printing::fatal_ss as fatal_error;
pub(super) use crate::internal::printing::format_sss as format_string;
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;

crate::globals::local!(
    global_suffix,
    Ptr,
    c"_image_sample_cache".as_ptr().cast_mut().cast()
);

pub(super) use crate::internal::modloading::init_empty_id as init_mod_id;
