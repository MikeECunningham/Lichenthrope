pub(super) use crate::ai::tilemeshtestertool::in_range as in_range;
pub(super) use crate::ai::tilemeshtestertool::get_steer_target as get_steer_target;
pub(super) use crate::ai::tilemeshtestertool::fixup_corridor as fixup_corridor;
pub(super) use crate::dispatch::tools::sample_get_nav_mesh as sample_get_nav_mesh;
pub(super) use crate::dispatch::tools::sample_get_nav_mesh_query as sample_get_nav_mesh_query;
pub(super) use crate::dispatch::tools::sample_get_agent_radius as sample_get_agent_radius;
pub(super) use crate::dispatch::tools::sample_get_agent_height as sample_get_agent_height;
pub(super) use crate::internal::printing::path_endpoints as printf;
pub(super) use crate::internal::printing::path_segment as printf_2;
pub(super) use crate::internal::printing::path_quad as printf_3;
// Imports for AI/tilemeshtestertool. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::ai::tilemeshtestertool::tile_mesh_tester_tool_recalc as tile_mesh_tester_tool_recalc;

pub(super) use crate::runtime::relocate as memmove;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::runtime::fill as memset;
unsafe extern "C" {
    #[link_name = "lich_query_straight"] pub(super) fn dt_nav_mesh_query_find_straight_path(object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr, a3: i32, a4: Ptr, a5: Ptr, a6: Ptr, a7: Ptr, a8: i32) -> u32;
    #[link_name = "lich_query_path"] pub(super) fn dt_nav_mesh_query_find_path(object: Ptr, a0: u32, a1: u32, a2: Ptr, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: i32) -> u32;
    #[link_name = "lich_query_boundary"] pub(super) fn dt_nav_mesh_query_closest_point_on_poly_boundary(object: Ptr, a0: u32, a1: Ptr, a2: Ptr) -> u32;
    #[link_name = "lich_query_move"] pub(super) fn dt_nav_mesh_query_move_along_surface(object: Ptr, a0: u32, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: i32) -> u32;
    #[link_name = "lich_query_height"] pub(super) fn dt_nav_mesh_query_get_poly_height(object: Ptr, a0: u32, a1: Ptr, a2: Ptr) -> u32;
    #[link_name = "lich_query_endpoints"] pub(super) fn dt_nav_mesh_get_off_mesh_connection_poly_end_points(object: Ptr, a0: u32, a1: u32, a2: Ptr, a3: Ptr) -> u32;
    #[link_name = "lich_query_advance"] pub(super) fn dt_nav_mesh_query_update_sliced_find_path(object: Ptr, a0: i32, a1: Ptr) -> u32;
    #[link_name = "lich_query_finish"] pub(super) fn dt_nav_mesh_query_finalize_sliced_find_path(object: Ptr, a0: Ptr, a1: Ptr, a2: i32) -> u32;
    #[link_name = "lich_query_closest"] pub(super) fn dt_nav_mesh_query_closest_point_on_poly(object: Ptr, a0: u32, a1: Ptr, a2: Ptr, a3: Ptr) -> u32;
    #[link_name = "lich_query_nearest"] pub(super) fn dt_nav_mesh_query_find_nearest_poly(object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr) -> u32;
    #[link_name = "lich_query_start"] pub(super) fn dt_nav_mesh_query_init_sliced_find_path(object: Ptr, a0: u32, a1: u32, a2: Ptr, a3: Ptr, a4: Ptr) -> u32;
    #[link_name = "lich_query_ray"] pub(super) fn dt_nav_mesh_query_raycast(object: Ptr, a0: u32, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: Ptr, a8: i32) -> u32;
    #[link_name = "lich_query_wall"] pub(super) fn dt_nav_mesh_query_find_distance_to_wall(object: Ptr, a0: u32, a1: Ptr, a2: f32, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr) -> u32;
    #[link_name = "lich_query_circle"] pub(super) fn dt_nav_mesh_query_find_polys_around_circle(object: Ptr, a0: u32, a1: Ptr, a2: f32, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: Ptr, a8: i32) -> u32;
    #[link_name = "lich_query_shape"] pub(super) fn dt_nav_mesh_query_find_polys_around_shape(object: Ptr, a0: u32, a1: Ptr, a2: i32, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: Ptr, a8: i32) -> u32;
    #[link_name = "lich_query_local"] pub(super) fn dt_nav_mesh_query_find_local_neighbourhood(object: Ptr, a0: u32, a1: Ptr, a2: f32, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: i32) -> u32;
}
pub(super) use crate::calls::defaults::get_steer_target_default2 as get_steer_target_2;

pub(super) use crate::ai::inspector::dt_vcopy;
pub(super) use crate::ai::inspector::dt_query_filter_set_area_cost;
pub(super) use crate::ai::inspector::dt_vsub;
pub(super) use crate::ai::inspector::dt_vdot;
pub(super) use crate::ai::inspector::dt_vmad;
pub(super) use crate::ai::inspector::dt_query_filter_get_include_flags;
pub(super) use crate::ai::inspector::dt_query_filter_get_exclude_flags;
