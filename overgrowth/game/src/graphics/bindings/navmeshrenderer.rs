pub(super) use crate::ai::navmesh::polygon_type as dt_poly_get_type;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_vert_count as rc_mesh_loader_obj_get_vert_count;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_verts as rc_mesh_loader_obj_get_verts;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_tri_count as rc_mesh_loader_obj_get_tri_count;
pub(super) use crate::view::fields::rc_mesh_loader_obj_get_tris as rc_mesh_loader_obj_get_tris;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for Graphics/navmeshrenderer. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::vbocontainer::initialize_vbo_container_vbo_container as init_vbo_container;
pub(super) use crate::graphics::navmeshrenderer::nav_mesh_renderer_draw_collision as nav_mesh_renderer_draw_collision;
pub(super) use crate::graphics::navmeshrenderer::nav_mesh_renderer_draw_nav_mesh as nav_mesh_renderer_draw_nav_mesh;
pub(super) use crate::ai::navmesh::nav_mesh_get_collision_mesh as nav_mesh_get_collision_mesh;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::memory::allocation::og_malloc as og_malloc;
pub(super) use crate::graphics::navmeshrenderer::nav_mesh_renderer_is_collision_mesh_visible as nav_mesh_renderer_is_collision_mesh_visible;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid as vbo_container_valid;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::camera::camera_get_facing as camera_get_facing;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3 as shaders_set_uniform_vec3;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout_2 as graphics_begin_vertex_layout;
pub(super) use crate::graphics::vbocontainer::vbo_container_size as vbo_container_size;
pub(super) use crate::graphics::graphics::graphics_draw_elements as graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays as graphics_reset_vertex_attrib_arrays;
pub(super) use crate::ai::navmesh::nav_mesh_get_nav_mesh as nav_mesh_get_nav_mesh;
pub(super) use crate::graphics::navmeshrenderer::nav_mesh_renderer_is_nav_mesh_visible as nav_mesh_renderer_is_nav_mesh_visible;
pub(super) use crate::graphics::graphics::graphics_draw_arrays as graphics_draw_arrays;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4 as shaders_set_uniform_vec4;
pub(super) use crate::graphics::graphics::graphics_set_line_width as graphics_set_line_width;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::vector_push_back_v6 as vector_push_back;
pub(super) use crate::graphics::camera::camera_get_proj_matrix as camera_get_proj_matrix;
pub(super) use crate::graphics::camera::camera_get_view_matrix as camera_get_view_matrix;
pub(super) use crate::math::mat4::mat4_star as mat4_star;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::view::first_component as mat4_as_const_float;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::shaders_instance;
unsafe extern "C" {
    #[link_name = "lich_tiles_capacity"] pub(super) fn dt_nav_mesh_get_max_tiles(object: Ptr) -> i32;
    #[link_name = "lich_tiles_get"] pub(super) fn dt_nav_mesh_get_tile(object: Ptr, a0: i32) -> Ptr;
}
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::calls::shaders_return_program_with_optional as shaders_return_program;
pub(super) use crate::calls::vertex_layout_add as vertex_layout_add;
pub(super) use crate::calls::shaders_return_program as shaders_return_program_2;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
