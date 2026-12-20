pub(super) use crate::gui::controls::ui_tree_node as im_gui_tree_node;
pub(super) use crate::gui::controls::ui_tree_pop as im_gui_tree_pop;
// Imports for Scripting/angelscript/asprofiler. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::scripting::angelscript::asprofiler::as_profiler_delete_zone as as_profiler_delete_zone;
pub(super) use crate::scripting::angelscript::asprofiler::as_profiler_move_forward as as_profiler_move_forward;
pub(super) use crate::scripting::angelscript::asprofiler::as_profiler_draw_zone as as_profiler_draw_zone;

pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::assign_c as basic_string_assign_2;
pub(super) use crate::runtime::relocate as memmove;
pub(super) use crate::globals::global_asprofiler_active_contexts as global_active_contexts;
pub(super) use crate::internal::path::original as path_get_original_path;
unsafe extern "C" {

    #[link_name = "_Z16GetPrecisionTimev"] pub(super) fn get_precision_time() -> u64;
    #[link_name = "_Z13ToNanosecondsm"] pub(super) fn to_nanoseconds(a0: u64) -> u64;
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
}
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::vector as init_vector_2;

crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_resize, resize_repeat(object: Ptr, a0: u64, a1: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_resize_2, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::live::PROFILES, vector_push_back_3, push(object: Ptr, a0: Ptr));
pub(super) use crate::internal::printing::plain_sds as sprintf;
pub(super) use crate::internal::printing::plain_sdi as sprintf_2;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) const std_max: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<u64, true>;
pub(super) use crate::gui::imgui::plot_histogram_2 as im_gui_plot_histogram;
pub(super) use crate::view::release::zone_time as drop_zone_time;
pub(super) use crate::view::initial::zone_time as init_zone_time;
pub(super) use crate::view::globals::profiler_buffer as global_buffer;
pub(super) use crate::view::allocations::new_profile_zone as new_zone_time;
pub(super) use crate::view::allocations::delete_profile_zone as delete_as_profiler_zone_time;
