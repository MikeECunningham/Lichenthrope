pub(super) use crate::editors::sky_editor::get_signed_angle_between as get_signed_angle_between;
pub(super) use crate::dispatch::world::camera_object_ignore_mouse_input as camera_object_ignore_mouse_input;
pub(super) use crate::math::values::negate as sub;
pub(super) use crate::math::quaternions::axis_from_words as init_quaternion;
pub(super) use crate::view::fields::game_cursor_set_rotation as game_cursor_set_rotation;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for Editors/sky_editor. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::editors::sky_editor::sky_editor_calc_brightness_from_angular_rad as sky_editor_calc_brightness_from_angular_rad;
pub(super) use crate::math::overgrowth_geometry::get_angle_between as get_angle_between;
pub(super) use crate::graphics::camera::camera_get_up_vector as camera_get_up_vector;
pub(super) use crate::math::mat4::mat4_add_translation as mat4_add_translation;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::graphics::graphics_set_depth_func as graphics_set_depth_func;
pub(super) use crate::math::mat4::mat4_set_scale as mat4_set_scale;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::vbocontainer::initialize_vbo_container_vbo_container as init_vbo_container;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid as vbo_container_valid;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout as graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_draw_arrays as graphics_draw_arrays;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays as graphics_reset_vertex_attrib_arrays;
pub(super) use crate::math::mat4::mat4_set_translation as mat4_set_translation;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4 as shaders_set_uniform_vec4;
pub(super) use crate::graphics::graphics::graphics_set_wireframe as graphics_set_wireframe;
pub(super) use crate::graphics::cursor::game_cursor_set_cursor as game_cursor_set_cursor;
pub(super) use crate::math::overgrowth_geometry::ray_plane_intersection as ray_plane_intersection;
pub(super) use crate::editors::sky_editor::sky_editor_mouse_over_color_orb as sky_editor_mouse_over_color_orb;
pub(super) use crate::user_input::input::input_get_mouse as input_get_mouse;
pub(super) use crate::editors::sky_editor::sky_editor_handle_transformation_started as sky_editor_handle_transformation_started;
pub(super) use crate::graphics::camera::camera_get_mouse_ray as camera_get_mouse_ray;
pub(super) use crate::editors::sky_editor::sky_editor_place_sun as sky_editor_place_sun;
pub(super) use crate::editors::sky_editor::sky_editor_handle_transformation_stopped as sky_editor_handle_transformation_stopped;
pub(super) use crate::editors::sky_editor::sky_editor_scale_sun as sky_editor_scale_sun;
pub(super) use crate::editors::sky_editor::sky_editor_rotate_sun as sky_editor_rotate_sun;
pub(super) use crate::graphics::sky::sky_lighting_changed as sky_lighting_changed;
pub(super) use crate::editors::map_editor::map_editor_queue_save_history_state as map_editor_queue_save_history_state;
pub(super) use crate::editors::editor_utilities::convert_to_first_cycle as convert_to_first_cycle;
pub(super) use crate::editors::save_state::initialize_saved_chunk_saved_chunk as init_saved_chunk;
pub(super) use crate::game::entity_description::entity_description_add_float as entity_description_add_float;
pub(super) use crate::game::entity_description::entity_description_add_vec3 as entity_description_add_vec3;
pub(super) use crate::editors::save_state::add_chunk_to_history as add_chunk_to_history;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::basic_ostream_append_v3 as basic_ostream_append;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::math::quaternions::invert as invert;
pub(super) use crate::math::quaternions::star_2 as star;
pub(super) use crate::math::quaternions::star as star_2;
pub(super) use crate::math::quaternions::mat4_from_quaternion as mat4_from_quaternion;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::graphics::camera::camera_get_proj_matrix as camera_get_proj_matrix;
pub(super) use crate::graphics::camera::camera_get_view_matrix as camera_get_view_matrix;
pub(super) use crate::math::mat4::mat4_star as mat4_star;
pub(super) use crate::editors::sky_editor::sky_editor_calc_color_from_angle as sky_editor_calc_color_from_angle;
pub(super) use crate::math::mat4::mat4_star_4 as mat4_star_2;
pub(super) use crate::math::mat4::mat4_star_3 as mat4_star_3;
pub(super) use crate::math::mat4::invert as invert_2;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::math::values::normalize as normalize;
pub(super) use crate::math::values::assign_matrix as mat4_assign;
pub(super) use crate::view::first_component as mat4_as_const_float;
pub(super) use crate::math::values::xyz as vec4_xyz;
pub(super) use crate::globals::global_shadow_cache_dirty;
pub(super) use crate::globals::global_shadow_cache_dirty_sun_moved;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::graphics::vbocontainer::destroy_vbo_container_vbo_container as drop_vbo_container;
pub(super) use crate::xml::nodes::{
    link as ti_xml_node_link_end_child,
    set_number as ti_xml_element_set_double_attribute,
};
unsafe extern "C" {
    #[link_name = "_Z6lengthRK4vec3"] pub(super) fn length(a0: Ptr) -> f32;
}
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::calls::vertex_layout_add as vertex_layout_add;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::view::factory::ti_xml_element as new_ti_xml_element;
pub(super) const new_ti_xml_text: unsafe fn(Ptr) -> Ptr = crate::view::factory::xml_text::<false>;
pub(super) use crate::editors::save_state::release_chunk as drop_saved_chunk;

pub(super) use crate::graphics::state::init as init_gl_state;
pub(super) use crate::view::buffers::read_first as memread;

pub(super) use crate::precision::tanf as tanf;
pub(super) use crate::precision::cosf as cosf;
pub(super) use crate::precision::sinf as sinf;
pub(super) use crate::precision::atan2f as atan2f;
pub(super) use crate::precision::tanf as std_tan;
