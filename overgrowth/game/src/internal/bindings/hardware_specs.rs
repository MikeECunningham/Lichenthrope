pub(super) use crate::internal::hardware_specs::lazy_init as lazy_init;
// Imports for Internal/hardware_specs. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::vulkan::vk_backend::vk_backend_vendor_id as vk_backend_vendor_id;
pub(super) use crate::internal::hardware_specs::get_gl_vendor as get_gl_vendor;
pub(super) use crate::internal::hardware_specs::query_vram as query_vram;
pub(super) use crate::compat::linux::linux_hardware_info::get_driver_version as get_driver_version;
pub(super) use crate::internal::filesystem::get_hw_report_path_2 as get_hw_report_path;
pub(super) use crate::compat::fileio::my_fopen as my_fopen;
pub(super) use crate::version::version::get_build_id_string as get_build_id_string;
pub(super) use crate::version::version::get_build_version as get_build_version;
pub(super) use crate::version::version::get_build_timestamp as get_build_timestamp;
pub(super) use crate::version::version::get_platform as get_platform;
pub(super) use crate::version::version::get_arch as get_arch;
pub(super) use crate::internal::hardware_specs::print_gpu as print_gpu;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::find_c as basic_string_find;
pub(super) use crate::text::append_c as basic_string_add_assign;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back;
pub(super) use crate::sdk::std_add_v4 as std_add;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::text::append as basic_string_add_assign_2;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::graphics::vulkan::vk_backend::vk_backend_device_description as vk_backend_device_description;
pub(super) use crate::globals::global_gl_arb_fragment_program;
pub(super) use crate::globals::global_gl_ati_meminfo;
pub(super) use crate::globals::global_gl_nv_gpu_program4;
pub(super) use crate::globals::global_gl_nv_vertex_program3;
pub(super) use crate::globals::global_gl_nvx_gpu_memory_info;
unsafe extern "C" {
    #[link_name = "fgets"] pub(super) fn fgets(a0: Ptr, a1: i32, a2: Ptr) -> Ptr;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "fputs"] pub(super) fn fputs(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::post as rb_tree_iterator_next;
pub(super) use crate::view::tree::begin as map_begin_2;
pub(super) use crate::view::tree::post as rb_tree_iterator_next_2;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_2;
pub(super) use crate::view::tree_ops::sdk_map_at as map_at;
pub(super) use crate::view::tree_ops::internal_hardware_specs_map_at_2 as map_at_2;
pub(super) use crate::view::tree_ops::sdk_init_map_v2 as init_map;
pub(super) use crate::internal::printing::format_text as format_string;
pub(super) use crate::internal::printing::format_i as format_string_2;
pub(super) use crate::internal::printing::format_iiii as format_string_3;
pub(super) use crate::internal::printing::format_s as format_string_4;
pub(super) use crate::internal::printing::format_s as format_string_5;
pub(super) use crate::internal::printing::format_u as format_string_6;
pub(super) use crate::internal::printing::format_si as format_string_7;
pub(super) use crate::internal::printing::format_sii as format_string_8;
pub(super) use crate::view::scan::map_char as std_transform;
pub(super) const strmtch: unsafe extern "C" fn(Ptr,Ptr) -> bool = crate::text::matching::<false, false>;
pub(super) use crate::globals::explicit_renderer as explicit_renderer;
pub(super) use crate::runtime::c_string::to_int as atoi;
pub(super) use crate::math::values::matrix_element as ivec2_at;

pub(super) static INITIALIZED: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) static SUPPORT_S3TC: crate::switch::Switch = crate::switch::Switch::new(false);
pub(super) use crate::view::globals::integer_limits as global_integer_limits;
pub(super) use crate::view::globals::ivec2_limits as global_ivec2_limits;
pub(super) use crate::view::globals::extensions as global_extensions;
