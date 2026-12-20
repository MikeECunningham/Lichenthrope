pub(super) use crate::ai::navmesh::initialize_nav_point_nav_point_3 as init_nav_point;
pub(super) const init_nav_path: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<56>;
pub(super) use crate::view::fields::tile_mesh_set_context as tile_mesh_set_context;
pub(super) use crate::view::fields::tile_mesh_get_nav_mesh_query as tile_mesh_get_nav_mesh_query;
// Imports for AI/navmesh. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::user_input::input::input_get_mouse as input_get_mouse;
pub(super) use crate::user_input::input::input_get_keyboard as input_get_keyboard;
pub(super) use crate::user_input::keyboard::keyboard_is_keycode_down as keyboard_is_keycode_down;
pub(super) use crate::graphics::camera::camera_get_mouse_ray as camera_get_mouse_ray;
pub(super) use crate::ai::input_geom::input_geom_raycast_mesh as input_geom_raycast_mesh;
pub(super) use crate::ai::tilemesh::tile_mesh_apply_settings as tile_mesh_apply_settings;
pub(super) use crate::ai::tilemesh::tile_mesh_handle_mesh_changed as tile_mesh_handle_mesh_changed;
pub(super) use crate::ai::tilemesh::tile_mesh_handle_settings as tile_mesh_handle_settings;
pub(super) use crate::ai::tilemesh::tile_mesh_handle_build as tile_mesh_handle_build;
pub(super) use crate::ai::tilemesh::tile_mesh_get_nav_mesh as tile_mesh_get_nav_mesh;

pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::ai::navmesh::nav_mesh_find_path as nav_mesh_find_path;
pub(super) use crate::ai::navmesh::anonymous_namespace_nav_vector as anonymous_namespace_nav_vector;
pub(super) use crate::ai::navmesh::nav_mesh_ray_cast_slide as nav_mesh_ray_cast_slide;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::input_instance;
pub(super) use crate::ai::sample_interfaces::initialize_build_context_build_context as init_build_context;
unsafe extern "C" {
    #[link_name = "lich_nav_path"] pub(super) fn anonymous_namespace_lich_nav_path(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr) -> i32;
    #[link_name = "lich_nav_cast"] pub(super) fn anonymous_namespace_lich_nav_cast(a0: Ptr, a1: Ptr, a2: Ptr, a3: i32, a4: Ptr);
    #[link_name = "lich_nav_point"] pub(super) fn anonymous_namespace_lich_nav_point(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
    #[link_name = "lich_nav_perimeter"] pub(super) fn anonymous_namespace_lich_nav_perimeter(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr);
}
pub(super) use crate::view::owners::free as drop_vector_6;
pub(super) use crate::view::owners::vector as init_vector_6;
pub(super) use crate::view::owners::take as init_vector_10;

crate::view::vector::bind!(crate::view::records::WORD, vector_reserve_2, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::POSITION, vector_assign, assign(object: Ptr, a0: Ptr) -> Ptr);
crate::view::vector::bind!(crate::view::records::POSITION, vector_push_back_6, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::POSITION, vector_reserve_3, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::BYTE, vector_assign_2, assign_range(object: Ptr, a0: Ptr, a1: Ptr));
pub(super) use crate::view::fields::input_geom_get_mesh as input_geom_get_mesh;
pub(super) use crate::ai::tilemesh::tile_mesh_set_explicit_bounderies as tile_mesh_set_explicit_bounderies;
pub(super) const nav_mesh_parameters_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<28>;

unsafe extern "C" { pub(super) fn lich_query_capacity(q: Ptr) -> i32; }
pub(super) use crate::view::release::virtual_first as drop_build_context;
pub(super) use crate::view::release::nav_path as drop_nav_path;
pub(super) use crate::ai::pathfind::take_path as init_nav_path_2;
