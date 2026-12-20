pub(super) use crate::graphics::texture_passes::init_batch as init_array_texture_ref;
// Imports for Graphics/drawbatch. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::textureref::texture_ref_clear as texture_ref_clear;
pub(super) use crate::graphics::shaders::shaders_return_shader_variable as shaders_return_shader_variable;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat3_2 as shaders_set_uniform_mat3;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4_2 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3_3 as shaders_set_uniform_vec3;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4_3 as shaders_set_uniform_vec4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_float_2 as shaders_set_uniform_float;
pub(super) use crate::graphics::vbocontainer::vbo_container_dispose as vbo_container_dispose;
pub(super) use crate::graphics::graphics::graphics_set_depth_func as graphics_set_depth_func;
pub(super) use crate::graphics::graphics::graphics_set_polygon_offset as graphics_set_polygon_offset;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::drawbatch::uniform_apply as uniform_apply;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3 as shaders_set_uniform_vec3_2;
pub(super) use crate::internal::timer::timer_get_render_time as timer_get_render_time;
pub(super) use crate::graphics::shaders::shaders_set_uniform_float as shaders_set_uniform_float_2;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4 as shaders_set_uniform_vec4_2;
pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::graphics::textures::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::graphics::graphics::graphics_set_alpha_to_coverage as graphics_set_alpha_to_coverage;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::sdk::vector_resize as vector_resize_2;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::text::copy as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string_3;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::globals::global_game_timer;
pub(super) use crate::globals::global_primary_light;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::owners::clear as vector_clear_2;
pub(super) use crate::view::owners::vector as init_vector_3;
pub(super) use crate::view::owners::vector as init_vector_4;

crate::view::vector::bind!(crate::view::records::geometry::UNIFORMS, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::UNIFORMS, vector_clear_3, clear(object: Ptr));
pub(super) use crate::view::borrow::second as reference_counter_get;
pub(super) use crate::view::handles::vbo::new as init_reference_counter;
pub(super) use crate::view::handles::vertex_buffers as init_array_reference_counter;
pub(super) use crate::calls::owned::draw_batch_add_uniform_vec3 as draw_batch_add_uniform_vec3;

pub(super) const init_array_vector: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<192>;

pub(super) use crate::graphics::state::init as init_gl_state;
