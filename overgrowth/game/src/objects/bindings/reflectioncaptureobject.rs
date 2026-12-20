pub(super) use crate::objects::object::base_dispose as object_dispose;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for Objects/reflectioncaptureobject. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::scripting::scriptparams::script_params_as_add_int_checkbox as script_params_as_add_int_checkbox;
pub(super) use crate::editors::map_editor::map_editor_is_type_enabled as map_editor_is_type_enabled;
pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::graphics::camera::camera_get_flags as camera_get_flags;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3 as shaders_set_uniform_vec3;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::models::models_get_model as models_get_model;
pub(super) use crate::graphics::model::model_create_vbo as model_create_vbo;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout_2 as graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_draw_elements as graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays as graphics_reset_vertex_attrib_arrays;
pub(super) use crate::game::entity_description::entity_description_add_data as entity_description_add_data;

pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::init_vector_v11 as init_vector;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::graphics::camera::camera_get_view_matrix as camera_get_view_matrix;
pub(super) use crate::graphics::camera::camera_get_proj_matrix as camera_get_proj_matrix;
pub(super) use crate::view::first_component as mat4_as_const_float;
pub(super) use crate::globals::global_g_debug_runtime_disable_reflection_capture_object_draw;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::models_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_set_from_desc,
};
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::internal::printing::format_i as format_string;
pub(super) use crate::internal::printing::format_s as format_string_2;
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::calls::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::calls::vertex_layout_add as vertex_layout_add;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;

pub(super) use crate::graphics::state::init as init_gl_state;
