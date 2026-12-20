pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for Graphics/Billboard. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid as vbo_container_valid;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::math::mat4::mat4_set_translation as mat4_set_translation;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec2 as shaders_set_uniform_vec2;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4 as shaders_set_uniform_vec4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_float as shaders_set_uniform_float;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout as graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_set_alpha_to_coverage as graphics_set_alpha_to_coverage;
pub(super) use crate::graphics::vbocontainer::vbo_container_size as vbo_container_size;
pub(super) use crate::graphics::graphics::graphics_draw_arrays as graphics_draw_arrays;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays as graphics_reset_vertex_attrib_arrays;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::graphics::camera::camera_get_view_matrix as camera_get_view_matrix;
pub(super) use crate::math::mat4::mat4_star as mat4_star;
pub(super) use crate::graphics::camera::camera_get_proj_matrix as camera_get_proj_matrix;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::view::first_component as mat4_as_const_float;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::view::borrow::second as reference_counter_get;
pub(super) use crate::calls::shaders_return_program_with_optional as shaders_return_program;
pub(super) use crate::calls::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::calls::vertex_layout_add as vertex_layout_add;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::graphics::camera::camera_check_sphere_in_frustum as camera_check_sphere_in_frustum;

crate::globals::owned!(global_vbo, 16, Some(crate::view::handles::vbo::destroy), crate::view::handles::vbo::new);

pub(super) use crate::graphics::state::init as init_gl_state;

pub(super) use crate::precision::powf as powf;
