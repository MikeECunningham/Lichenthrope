pub(super) const init_grid_lookup: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<64>;
pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref as init_texture_ref;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for Graphics/lightprobecollection. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::lightprobecollection::light_probe_collection_get_probe_from_id as light_probe_collection_get_probe_from_id;
pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::graphics::textureref::texture_ref_assign as texture_ref_assign;
pub(super) use crate::graphics::textures::textures_set_texture_name as textures_set_texture_name;
pub(super) use crate::graphics::textureref::texture_ref_clear as texture_ref_clear;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_remove as debug_draw_remove;
pub(super) use crate::graphics::textures::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::graphics::textures::textures_update_buffer_texture as textures_update_buffer_texture;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::memory::allocation::og_malloc as og_malloc;
pub(super) use crate::graphics::models::models_get_model as models_get_model;
pub(super) use crate::graphics::model::model_create_vbo as model_create_vbo;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout_2 as graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_bind_uniform_data as graphics_bind_uniform_data;
pub(super) use crate::graphics::graphics::graphics_draw_elements_instanced as graphics_draw_elements_instanced;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::memory::allocation::og_free as og_free;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays as graphics_reset_vertex_attrib_arrays;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::runtime::fill as memset;
pub(super) use crate::graphics::textures::textures_make_cubemap_texture as textures_make_cubemap_texture;
pub(super) use crate::graphics::textures::textures_make_buffer_texture as textures_make_buffer_texture;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::graphics::camera::camera_get_view_matrix as camera_get_view_matrix;
pub(super) use crate::graphics::camera::camera_get_proj_matrix as camera_get_proj_matrix;
pub(super) use crate::math::values::assign_matrix as mat4_assign;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::models_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::geometry::LIGHT_PROBE, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::LIGHT_PROBE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) use crate::view::deque_ops::graphics_lightprobecollection_init_queue as init_queue;
pub(super) use crate::view::deque_ops::editors_map_editor_queue_push as queue_push;
pub(super) use crate::calls::models_load_model as models_load_model;
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::calls::vertex_layout_add as vertex_layout_add;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::math::values::assign_xyz as vec4_assign;


pub(super) use crate::graphics::state::init as init_gl_state;
