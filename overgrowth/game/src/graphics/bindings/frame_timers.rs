pub(super) use crate::gui::controls::ui_set_next_window_size as im_gui_set_next_window_size;
pub(super) use crate::gui::controls::ui_separator as im_gui_separator;
pub(super) use crate::gui::controls::ui_next_column as im_gui_next_column;
pub(super) use crate::gui::controls::ui_end as im_gui_end;
pub(super) use crate::graphics::frame_timers::frame_timers_anonymous_namespace_parent_zone as frame_timers_anonymous_namespace_parent_zone;
pub(super) use crate::graphics::frame_timers::frame_timers_anonymous_namespace_queries_available as frame_timers_anonymous_namespace_queries_available;
pub(super) use crate::graphics::frame_timers::frame_timers_anonymous_namespace_collect as frame_timers_anonymous_namespace_collect;
pub(super) use crate::graphics::frame_timers::frame_timers_anonymous_namespace_zone_id as frame_timers_anonymous_namespace_zone_id;
pub(super) use crate::graphics::frame_timers::frame_timers_anonymous_namespace_next_query as frame_timers_anonymous_namespace_next_query;
pub(super) const init_acc: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<40>;
pub(super) const init_open: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<24>;
// Imports for Graphics/frame_timers. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::vulkan::vk_backend::vk_backend_timestamp_valid_bits as vk_backend_timestamp_valid_bits;
pub(super) use crate::graphics::graphics::graphics_create_query as graphics_create_query;
pub(super) use crate::graphics::graphics::graphics_query_available as graphics_query_available;
pub(super) use crate::graphics::graphics::graphics_query_result as graphics_query_result;
pub(super) use crate::graphics::frame_timers::frame_timers_set_cpu_zones as frame_timers_set_cpu_zones;
pub(super) use crate::graphics::frame_timers::frame_timers_set_enabled as frame_timers_set_enabled;
pub(super) use crate::graphics::graphics::graphics_push_debug_group as graphics_push_debug_group;
pub(super) use crate::graphics::graphics::graphics_write_timestamp as graphics_write_timestamp;
pub(super) use crate::graphics::graphics::graphics_pop_debug_group as graphics_pop_debug_group;
pub(super) use crate::graphics::frame_timers::frame_timers_on_render_thread as frame_timers_on_render_thread;
pub(super) use crate::graphics::frame_timers::frame_timers_begin_cpu as frame_timers_begin_cpu;
pub(super) use crate::graphics::frame_timers::frame_timers_end_cpu as frame_timers_end_cpu;

pub(super) use crate::sdk::vector_resize_v3 as vector_resize;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::append_byte as basic_string_add_assign;
pub(super) use crate::text::move_to as init_basic_string_2;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::sdk::std_add_v3 as std_add;
pub(super) use crate::sdk::std_add_v5 as std_add_2;
pub(super) use crate::sdk::vector_push_back_v4 as vector_push_back;
pub(super) use crate::sdk::vector_push_back_v3 as vector_push_back_2;
pub(super) use crate::sdk::vector_assign_v2 as vector_assign;
pub(super) use crate::sdk::init_vector_v19 as init_vector;
pub(super) use crate::sdk::vector_push_back as vector_push_back_3;
pub(super) use crate::sdk::std_less as std_less;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::sdk::std_add_v4 as std_add_3;
pub(super) use crate::sdk::std_add as std_add_4;
pub(super) use crate::sdk::std_add_v6 as std_add_5;
pub(super) use crate::text::last_byte as basic_string_find_last_of;
pub(super) use crate::text::suffix as basic_string_substr_2;
pub(super) use crate::sdk::std_add_v2 as std_add_6;
pub(super) use crate::text::append as basic_string_add_assign_2;
pub(super) use crate::sdk::vector_push_back_v8 as vector_push_back_5;
pub(super) use crate::globals::global_g_cpu_zones;
pub(super) use crate::globals::global_g_debug_groups;
pub(super) use crate::globals::global_g_on;
pub(super) use crate::globals::global_gl_arb_timer_query;
pub(super) use crate::globals::global_gl_khr_debug;
pub(super) use crate::globals::global_gl_version_3_3;
pub(super) use crate::services::graphics_instance;
unsafe extern "C" {



    #[link_name = "strchr"] pub(super) fn strchr(a0: Ptr, a1: i32) -> Ptr;
}
pub(super) use crate::view::iter::chain_end as unordered_map_end;
pub(super) use crate::view::iter::chain_value as node_iterator_get;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::iter::different as std_detail_different;
pub(super) use crate::view::iter::chain_end as unordered_map_end_2;
pub(super) use crate::view::iter::different as std_detail_different_2;
pub(super) use crate::view::iter::chain_value as node_iterator_get_2;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::owners::clear as vector_clear_2;
pub(super) use crate::view::owners::clear as vector_clear_3;

pub(crate) use crate::view::vector::rbegin as vector_rbegin;
pub(crate) use crate::view::vector::rend as vector_rend;
crate::view::vector::bind!(crate::view::records::live::TOTALS, vector_emplace_back, emplace(object: Ptr));
crate::view::vector::bind!(crate::view::records::live::ZONES, vector_push_back_4, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::live::TIMINGS, vector_push_back_6, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::live::TIMINGS, vector_pop_back, pop(object: Ptr));
crate::view::vector::bind!(crate::view::records::live::TIMINGS, vector_push_back_7, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::view::hash::find_text as unordered_map_find;
pub(super) use crate::view::hash::find_word as unordered_map_find_2;
pub(super) use crate::view::hash_ops::sdk_unordered_map_at as unordered_map_at;
pub(super) use crate::view::hash_ops::graphics_frame_timers_unordered_map_at_2 as unordered_map_at_2;
pub(super) use crate::internal::printing::vsnprintf as vsnprintf;
pub(super) use crate::view::order_ops::graphics_frame_timers_std_sort as std_sort;
pub(super) use crate::view::select_ops::graphics_frame_timers_std_nth_element as std_nth_element;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) use crate::globals::use_vulkan as use_vulkan;
pub(super) const acc_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<40>;

crate::globals::local!(global_window_frames, i32, 0);
crate::globals::local!(global_window_start, i64, 0);
crate::globals::local!(global_wall_frames, i32, 0);
crate::globals::local!(global_frame_sum_ms, f64, 0.0);
crate::globals::local!(global_frame_max_ms, f64, 0.0);
crate::globals::local!(global_cpu_frames, i32, 0);
crate::globals::local!(global_windows_since_log, i32, 0);
crate::globals::local!(global_window_started, bool, false);
crate::globals::local!(global_have_last_frame, bool, false);
crate::globals::local!(global_last_frame, i64, 0);
pub(super) use crate::gui::imgui::columns as im_gui_columns_2;
pub(super) use crate::gui::imgui::begin_2 as im_gui_begin;
pub(super) use crate::gui::imgui::columns_2 as im_gui_columns;
pub(super) use crate::text::destroy as drop_zone;
pub(super) use crate::view::release::timer_snapshot as drop_snapshot;
pub(super) use crate::view::initial::timer_snapshot as init_snapshot;
pub(super) use crate::view::initial::timer_zone as init_zone;
pub(super) use crate::view::globals::timer_stack as global_stack;
pub(super) use crate::view::globals::timer_zone_paths as global_zone_paths;
pub(super) use crate::view::globals::timer_zone_ids as global_zone_ids;
pub(super) use crate::view::globals::timer_zone_depths as global_zone_depths;
pub(super) use crate::view::globals::timer_acc as global_acc;
pub(super) use crate::view::globals::timer_frame_list as global_frame_list;
pub(super) use crate::view::globals::timer_last as global_last;
pub(super) use crate::view::globals::timer_cpu_zone_keys as global_cpu_zone_keys;

crate::globals::local!(global_slot, i32, 0);

crate::globals::owned!(global_slots, 256, Some(crate::graphics::frame_timers::release_slots), crate::view::construct::cleared::<256>);
pub(super) use crate::text::edit::decimal_double as std_to_string;
pub(super) use crate::graphics::frame_timers::init_snapshot_2 as init_snapshot_2;
pub(super) use crate::graphics::frame_timers::snapshot_assign as snapshot_assign;
