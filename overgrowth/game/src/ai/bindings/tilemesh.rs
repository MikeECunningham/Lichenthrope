pub(super) use crate::view::fields::rc_mesh_loader_obj_get_verts as rc_mesh_loader_obj_get_verts;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_vert_count as rc_mesh_loader_obj_get_vert_count;
// Imports for AI/tilemesh. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::ai::tilemesh::tile_mesh_reset_common_settings as tile_mesh_reset_common_settings;
pub(super) use crate::ai::tilemesh::tile_mesh_cleanup as tile_mesh_cleanup;
pub(super) use crate::ai::navmeshparameters::initialize_nav_mesh_parameters_nav_mesh_parameters as init_nav_mesh_parameters;
pub(super) use crate::ai::tilemesh::tile_mesh_apply_settings as tile_mesh_apply_settings;
pub(super) use crate::ai::tilemesh::tile_mesh_build_all_tiles as tile_mesh_build_all_tiles;
pub(super) use crate::gui::widgetframework::add_loading_text as add_loading_text;
pub(super) use crate::ai::tilemesh::tile_mesh_handle_common_settings as tile_mesh_handle_common_settings;

pub(super) use crate::runtime::fill as memset;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::ai::tilemesh::tile_mesh_get_boundaries as tile_mesh_get_boundaries;
pub(super) use crate::nav_chunks::rect as rc_get_chunks_overlapping_rect;
unsafe extern "C" {
    #[link_name = "time"] pub(super) fn time(a0: Ptr) -> i64;
    #[link_name = "difftime"] pub(super) fn difftime(a0: i64, a1: i64) -> f64;
}
pub(super) use crate::internal::printing::plain_id as sprintf;
pub(super) use crate::internal::printing::count_d as snprintf;
pub(super) use crate::internal::printing::count_ii as snprintf_2;
pub(super) use crate::view::fields::input_geom_get_mesh as input_geom_get_mesh;
pub(super) use crate::view::fields::input_geom_get_chunky_mesh as input_geom_get_chunky_mesh;
pub(super) use crate::view::fields::input_geom_get_convex_volumes as input_geom_get_convex_volumes;
pub(super) use crate::view::fields::input_geom_get_convex_volume_count as input_geom_get_convex_volume_count;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_verts as input_geom_get_off_mesh_connection_verts;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_rads as input_geom_get_off_mesh_connection_rads;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_dirs as input_geom_get_off_mesh_connection_dirs;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_areas as input_geom_get_off_mesh_connection_areas;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_flags as input_geom_get_off_mesh_connection_flags;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_id as input_geom_get_off_mesh_connection_id;
pub(super) use crate::view::fields::input_geom_get_off_mesh_connection_count as input_geom_get_off_mesh_connection_count;
pub(super) use crate::view::fields::input_geom_get_mesh_bounds_min as input_geom_get_mesh_bounds_min;
pub(super) use crate::view::fields::input_geom_get_mesh_bounds_max as input_geom_get_mesh_bounds_max;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<[f32; 3], [f32; 3]>;
pub(super) const init_pair_2: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<[f32; 3], [f32; 3]>;
