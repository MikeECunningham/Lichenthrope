pub(super) use crate::gui::controls::ui_new_frame as im_gui_new_frame;
pub(super) use crate::utility::desktop::get_window_size as sdl_get_window_size;
pub(super) use crate::utility::desktop::get_window_size as sdl_gl_get_drawable_size;
pub(super) use lichenthrope_platform::ticks as sdl_get_ticks;
pub(super) use crate::gui::imgui::draw::default_font as im_font_atlas_add_font_default;
pub(super) use crate::gui::imgui::draw::font as im_font_atlas_add_font_from_file_ttf;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
// Imports for GUI/dimgui/imgui_impl_sdl_gl3. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::graphics::graphics_push_viewport as graphics_push_viewport;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::graphics::graphics_set_viewport as graphics_set_viewport;
pub(super) use crate::graphics::graphics::graphics_set_scissor_test as graphics_set_scissor_test;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4 as shaders_set_uniform_mat4;
pub(super) use crate::graphics::graphics::vertex_layout_add as vertex_layout_add;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout as graphics_begin_vertex_layout;
pub(super) use crate::graphics::textures::textures_bind_texture_3 as textures_bind_texture;
pub(super) use crate::graphics::graphics::graphics_set_scissor_rect as graphics_set_scissor_rect;
pub(super) use crate::graphics::graphics::graphics_draw_elements as graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_pop_viewport as graphics_pop_viewport;
pub(super) use crate::graphics::shaders::shaders_no_program as shaders_no_program;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::online::lobby::online_can_drive_lobby_menu as online_can_drive_lobby_menu;
pub(super) use crate::graphics::textureref::texture_ref_assign as texture_ref_assign;
pub(super) use crate::graphics::textures::textures_set_texture_name as textures_set_texture_name;
pub(super) use crate::graphics::textures::textures_set_sampling_parameter as textures_set_sampling_parameter;
pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::graphics::textureref::texture_ref_clear as texture_ref_clear;
pub(super) use crate::user_input::input::input_get_local_player_input_id as input_get_local_player_input_id;
pub(super) use crate::user_input::input::input_get_menu_input_serial as input_get_menu_input_serial;
pub(super) use crate::user_input::input::input_get_menu_input_source as input_get_menu_input_source;
pub(super) use crate::user_input::input::input_get_controller as input_get_controller;
pub(super) use crate::user_input::input::input_get_grab_mouse as input_get_grab_mouse;
pub(super) use crate::graphics::vulkan::vk_backend::vk_backend_get_drawable_size as vk_backend_get_drawable_size;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::graphics::textures::textures_make_texture_2 as textures_make_texture;
pub(super) use crate::user_input::mouse::read_window_pointer as read_window_pointer;
pub(super) use crate::globals::global_config;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::internal::path::{
    full as path_get_full_path,
    valid as path_is_valid,
};
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::equal as std_equal;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::internal::config::variant::get_ref_c as config_get_ref;
pub(super) use crate::internal::config::variant::assign_int as string_variant_assign;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::fields::graphics_current_gl_state as graphics_current_gl_state;
pub(super) use crate::view::fields::graphics_scissor_test_enabled as graphics_scissor_test_enabled;
pub(super) use crate::view::fields::online_lobby_waiting as online_lobby_waiting;
pub(super) use crate::view::fields::input_local_keyboard_player_index as input_local_keyboard_player_index;
pub(super) use crate::view::fields::input_get_num_local_players as input_get_num_local_players;
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::calls::filename_lookup as find_file_path;
pub(super) use crate::math::glm::matrix as glm_make_mat4;
pub(super) use crate::math::glm::reverse_z as reverse_z;
pub(super) use crate::globals::use_vulkan as use_vulkan;

crate::globals::local!(global_g_menu_heading_font, Ptr, core::ptr::null_mut());
crate::globals::local!(global_g_menu_body_font, Ptr, core::ptr::null_mut());

crate::globals::owned!(global_g_font_texture, 4, Some(crate::graphics::textureref::destroy_texture_ref_texture_ref), crate::graphics::textureref::initialize_texture_ref_texture_ref);

pub(super) use crate::graphics::state::init as init_gl_state;
