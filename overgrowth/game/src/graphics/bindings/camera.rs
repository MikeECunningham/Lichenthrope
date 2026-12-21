// Imports for Graphics/camera. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::camera::camera_set_pos as camera_set_pos;
pub(super) use crate::graphics::camera::camera_look_at as camera_look_at;
pub(super) use crate::graphics::camera::camera_set_z_rotation as camera_set_z_rotation;
pub(super) use crate::graphics::camera::camera_set_distance as camera_set_distance;
pub(super) use crate::graphics::camera::camera_set_velocity as camera_set_velocity;
pub(super) use crate::graphics::camera::camera_set_fov as camera_set_fov;
pub(super) use crate::graphics::camera::camera_set_y_rotation as camera_set_y_rotation;
pub(super) use crate::graphics::camera::camera_set_x_rotation as camera_set_x_rotation;
pub(super) use crate::graphics::camera::camera_get_interp_weight as camera_get_interp_weight;
pub(super) use crate::graphics::camera::camera_calc_frustum_planes as camera_calc_frustum_planes;
pub(super) use crate::user_input::input::input_get_mouse as input_get_mouse;
pub(super) use crate::graphics::camera::get_aspect_ratio as get_aspect_ratio;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4;
pub(super) use crate::graphics::graphics::graphics_set_line_width as graphics_set_line_width;
pub(super) use crate::graphics::vbocontainer::initialize_vbo_container_vbo_container as init_vbo_container;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::graphics::graphics::graphics_draw_arrays as graphics_draw_arrays;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::camera::camera_get_x_rotation as camera_get_x_rotation;
pub(super) use crate::graphics::camera::camera_get_y_rotation as camera_get_y_rotation;
pub(super) use crate::graphics::camera::camera_get_z_rotation as camera_get_z_rotation;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::graphics::camera::camera_get_perspective_matrix as camera_get_perspective_matrix;
pub(super) use crate::graphics::camera::camera_un_project_pixel as camera_un_project_pixel;
pub(super) use crate::graphics::camera::camera_project_point as camera_project_point;
pub(super) use crate::graphics::camera::camera_get_unjittered_proj_matrix as camera_get_unjittered_proj_matrix;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::graphics::vbocontainer::destroy_vbo_container_vbo_container as drop_vbo_container;
pub(super) use crate::math::mat4::initialize_mat4_mat4_2 as init_mat4_2;
unsafe extern "C" {
    #[link_name = "lich_camera_previous_yaw"] pub(super) fn lich_camera_previous_yaw(a0: f32, a1: f32) -> f32;
    #[link_name = "lich_camera_angles"] pub(super) fn lich_camera_angles(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr);
    #[link_name = "lich_camera_mix"] pub(super) fn lich_camera_mix(a0: f32, a1: f32, a2: f32) -> f32;
    #[link_name = "lich_camera_position"] pub(super) fn lich_camera_position(a0: Ptr, a1: Ptr, a2: f32, a3: Ptr);
    #[link_name = "lich_camera_shadow"] pub(super) fn lich_camera_shadow(a0: Ptr, a1: Ptr, a2: f32, a3: f32, a4: Ptr, a5: Ptr, a6: Ptr);
    #[link_name = "lich_camera_frame"] pub(super) fn lich_camera_frame(a0: Ptr, a1: f32, a2: Ptr, a3: Ptr, a4: Ptr, a5: Ptr, a6: Ptr, a7: Ptr, a8: Ptr);
    #[link_name = "lich_camera_mouse"] pub(super) fn lich_camera_mouse(a0: Ptr, a1: Ptr, a2: Ptr, a3: f32, a4: f32, a5: Ptr, a6: Ptr, a7: Ptr);
    #[link_name = "lich_camera_ray"] pub(super) fn lich_camera_ray(a0: Ptr, a1: Ptr, a2: Ptr);
    #[link_name = "lich_camera_unproject"] pub(super) fn lich_camera_unproject(a0: Ptr, a1: Ptr, a2: Ptr, a3: f32, a4: f32, a5: Ptr);
    #[link_name = "lich_camera_project"] pub(super) fn lich_camera_project(a0: Ptr, a1: Ptr, a2: Ptr, a3: Ptr, a4: Ptr);
    #[link_name = "lich_camera_perspective"] pub(super) fn lich_camera_perspective(a0: f32, a1: f32, a2: f32, a3: bool, a4: Ptr);
    #[link_name = "lich_camera_safe_zone"] pub(super) fn lich_camera_safe_zone(a0: f32, a1: f32, a2: f32, a3: Ptr);
    #[link_name = "lich_camera_facing"] pub(super) fn lich_camera_facing(a0: f32, a1: f32, a2: Ptr, a3: Ptr);
    #[link_name = "lich_camera_up"] pub(super) fn lich_camera_up(a0: f32, a1: f32, a2: f32, a3: Ptr);
    #[link_name = "lich_camera_frustum"] pub(super) fn lich_camera_frustum(a0: Ptr, a1: Ptr, a2: Ptr);
    #[link_name = "lich_camera_sphere"] pub(super) fn lich_camera_sphere(a0: Ptr, a1: Ptr, a2: f32) -> i32;
    #[link_name = "lich_camera_spheres"] pub(super) fn lich_camera_spheres(a0: Ptr, a1: Ptr, a2: i32, a3: Ptr, a4: Ptr, a5: Ptr, a6: f32, a7: f32, a8: Ptr);
    #[link_name = "lich_camera_box"] pub(super) fn lich_camera_box(a0: Ptr, a1: Ptr, a2: Ptr) -> i32;
    #[link_name = "lich_camera_advance"] pub(super) fn lich_camera_advance(a0: i32, a1: i32) -> i32;
    #[link_name = "lich_camera_jitter"] pub(super) fn lich_camera_jitter(a0: Ptr, a1: f32, a2: f32);
    #[link_name = "lich_camera_velocity"] pub(super) fn lich_camera_velocity(a0: Ptr, a1: Ptr, a2: f32, a3: f32, a4: Ptr);
}
pub(super) use crate::view::scan::copy_words as std_copy_n;
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::math::glm::ortho as glm_ortho;
pub(super) use crate::math::glm::reverse_z as reverse_z;
pub(super) const mix: unsafe fn(Ptr, Ptr, Ptr, f32) = crate::math::values::mix_vector::<3>;

pub(super) use crate::graphics::state::init as init_gl_state;

pub(super) use crate::precision::powf as std_pow;
