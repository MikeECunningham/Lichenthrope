pub(super) use crate::ai::input_geom::copy_position as rc_vcopy;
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
unsafe extern "C" {
    #[link_name = "lich_query_new"] pub(super) fn dt_alloc_nav_mesh_query() -> Ptr;
    #[link_name = "lich_tiles_new"] pub(super) fn dt_alloc_nav_mesh() -> Ptr;
    #[link_name = "lich_query_delete"] pub(super) fn dt_free_nav_mesh_query(a0: Ptr);
    #[link_name = "lich_tiles_free"] pub(super) fn dt_free_nav_mesh(a0: Ptr);
    #[link_name = "lich_tiles_get"] pub(super) fn dt_nav_mesh_get_tile(object: Ptr, a0: i32) -> Ptr;
    #[link_name = "lich_tiles_ref"] pub(super) fn dt_nav_mesh_get_tile_ref(object: Ptr, a0: Ptr) -> u32;
    #[link_name = "lich_tiles_params"] pub(super) fn dt_nav_mesh_get_params(object: Ptr) -> Ptr;
    #[link_name = "lich_tiles_capacity"] pub(super) fn dt_nav_mesh_get_max_tiles(object: Ptr) -> i32;
    #[link_name = "lich_tiles_init"] pub(super) fn dt_nav_mesh_init(object: Ptr, a0: Ptr) -> u32;
    #[link_name = "lich_tiles_allocate"] pub(super) fn dt_alloc(a0: u64, a1: u32) -> Ptr;
    #[link_name = "lich_tiles_add"] pub(super) fn dt_nav_mesh_add_tile(object: Ptr, a0: Ptr, a1: i32, a2: i32, a3: u32, a4: Ptr) -> u32;
    #[link_name = "lich_tiles_release"] pub(super) fn dt_free(a0: Ptr);
    #[link_name = "lich_query_init"] pub(super) fn dt_nav_mesh_query_init(object: Ptr, a0: Ptr, a1: i32) -> u32;
    #[link_name = "lich_tiles_at"] pub(super) fn dt_nav_mesh_get_tile_ref_at(object: Ptr, a0: i32, a1: i32, a2: i32) -> u32;
    #[link_name = "lich_tiles_remove"] pub(super) fn dt_nav_mesh_remove_tile(object: Ptr, a0: u32, a1: Ptr, a2: Ptr) -> u32;
    #[link_name = "time"] pub(super) fn time(a0: Ptr) -> i64;
    #[link_name = "difftime"] pub(super) fn difftime(a0: i64, a1: i64) -> f64;
    #[link_name = "_Z26rcGetChunksOverlappingRectPK15rcChunkyTriMeshPfS2_Pii"] pub(super) fn rc_get_chunks_overlapping_rect(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: i32) -> i32;
    #[link_name = "lich_tiles_build"] pub(super) fn dt_create_nav_mesh_data(a0: Ptr, a1: Ptr, a2: Ptr) -> bool;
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
