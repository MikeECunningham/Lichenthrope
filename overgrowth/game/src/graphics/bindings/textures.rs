pub(super) use crate::gui::controls::ui_push_id_int as im_gui_push_id;
pub(super) use crate::gui::controls::ui_pop_id as im_gui_pop_id;
pub(super) use crate::gui::controls::ui_get_tree_node_to_label_spacing as im_gui_get_tree_node_to_label_spacing;
pub(super) use crate::gui::controls::ui_indent as im_gui_indent;
pub(super) use crate::gui::controls::ui_checkbox as im_gui_checkbox;
pub(super) use crate::gui::controls::ui_unindent as im_gui_unindent;
pub(super) use crate::gui::controls::ui_tree_pop as im_gui_tree_pop;
pub(super) use crate::gui::controls::ui_push_style_color as im_gui_push_style_color;
pub(super) use crate::gui::controls::ui_begin_tooltip as im_gui_begin_tooltip;
pub(super) use crate::gui::controls::ui_push_text_wrap_pos as im_gui_push_text_wrap_pos;
pub(super) use crate::gui::controls::ui_pop_text_wrap_pos as im_gui_pop_text_wrap_pos;
pub(super) use crate::gui::controls::ui_end_tooltip as im_gui_end_tooltip;
pub(super) use crate::gui::controls::ui_pop_style_color as im_gui_pop_style_color;
pub(super) use crate::graphics::textures::create_gl_texture as create_gl_texture;
pub(super) use crate::graphics::textures::create_gl_texture_2 as create_gl_texture_2;
pub(super) use crate::graphics::textures::sized_format as sized_format;
pub(super) use crate::images::texture_data::texture_data_get_color_space as texture_data_get_color_space;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref as init_texture_ref;
pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref_3 as init_texture_ref_2;
pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref_2 as init_texture_ref_3;
// Imports for Graphics/textures. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::images::texture_data::texture_data_load as texture_data_load;
pub(super) use crate::images::texture_data::texture_data_get_width as texture_data_get_width;
pub(super) use crate::images::texture_data::texture_data_get_height as texture_data_get_height;
pub(super) use crate::graphics::textures::c_string_from_gl_enum as c_string_from_gl_enum;
pub(super) use crate::graphics::textures::textures_ensure_in_vram_3 as textures_ensure_in_vram;
pub(super) use crate::graphics::textures::textures_return_texture as textures_return_texture;
pub(super) use crate::internal::filesystem::create_parent_dirs_2 as create_parent_dirs;
pub(super) use crate::graphics::textureref::texture_ref_assign as texture_ref_assign;
pub(super) use crate::graphics::textures::textures_set_texture_name as textures_set_texture_name;
pub(super) use crate::graphics::textures::textures_remove_texture_from_vram as textures_remove_texture_from_vram;
pub(super) use crate::graphics::textureref::texture_ref_clear as texture_ref_clear;
pub(super) use crate::graphics::textures::textures_dispose_texture as textures_dispose_texture_2;
pub(super) use crate::graphics::textures::textures_load_texture as textures_load_texture;
pub(super) use crate::internal::filesystem::find_image_path_2 as find_image_path_2;
pub(super) use crate::graphics::textures::textures_reload_internal as textures_reload_internal;
pub(super) use crate::graphics::textures::textures_ensure_in_vram_2 as textures_ensure_in_vram_2;
pub(super) use crate::graphics::textures::textures_set_samplingi as textures_set_samplingi;
pub(super) use crate::graphics::textures::textures_sampling_changed as textures_sampling_changed;
pub(super) use crate::graphics::textures::textures_sampler_for as textures_sampler_for;
pub(super) use crate::graphics::textures::textures_allocate_free_slot as textures_allocate_free_slot;
pub(super) use crate::graphics::textures::texture_init as texture_init;
pub(super) use crate::graphics::textures::textures_decrement_ref_count as textures_decrement_ref_count;
pub(super) use crate::graphics::textureref::texture_ref_valid as texture_ref_valid;
pub(super) use crate::images::texture_data::texture_data_ensure_in_ram as texture_data_ensure_in_ram;
pub(super) use crate::images::texture_data::texture_data_get_gl_internal_format as texture_data_get_gl_internal_format;
pub(super) use crate::graphics::textures::get_linear_gl_format as get_linear_gl_format;
pub(super) use crate::graphics::graphics::graphics_debug_trace_print as graphics_debug_trace_print;
pub(super) use crate::images::texture_data::texture_data_is_compressed as texture_data_is_compressed;
pub(super) use crate::images::texture_data::texture_data_get_mip_levels as texture_data_get_mip_levels;
pub(super) use crate::images::texture_data::texture_data_get_mip_width as texture_data_get_mip_width;
pub(super) use crate::images::texture_data::texture_data_get_mip_height as texture_data_get_mip_height;
pub(super) use crate::images::texture_data::texture_data_get_mip_data_size as texture_data_get_mip_data_size;
pub(super) use crate::images::texture_data::texture_data_get_mip_data as texture_data_get_mip_data;
pub(super) use crate::images::texture_data::texture_data_get_gl_base_format as texture_data_get_gl_base_format;
pub(super) use crate::images::texture_data::texture_data_get_gl_type as texture_data_get_gl_type;
pub(super) use crate::graphics::graphics::graphics_forget_render_targets as graphics_forget_render_targets;
pub(super) use crate::images::texture_data::texture_data_is_cube as texture_data_is_cube;
pub(super) use crate::images::texture_data::texture_data_set_color_space as texture_data_set_color_space;
pub(super) use crate::graphics::textures::textures_set_samplingf as textures_set_samplingf;
pub(super) use crate::images::texture_data::texture_data_has_mipmaps as texture_data_has_mipmaps;
pub(super) use crate::images::texture_data::texture_data_generate_mipmaps as texture_data_generate_mipmaps;
pub(super) use crate::images::texture_data::texture_data_get_num_faces as texture_data_get_num_faces;
pub(super) use crate::images::texture_data::texture_data_unload_data as texture_data_unload_data;
pub(super) use crate::graphics::shaders::shaders_create_program as shaders_create_program;
pub(super) use crate::graphics::shaders::shaders_return_shader_variable as shaders_return_shader_variable;
pub(super) use crate::graphics::shaders::shaders_set_program as shaders_set_program;
pub(super) use crate::graphics::graphics::graphics_set_gl_state as graphics_set_gl_state;
pub(super) use crate::graphics::vbocontainer::initialize_vbo_container_vbo_container as init_vbo_container;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill as vbo_container_fill;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4;
pub(super) use crate::graphics::textures::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::graphics::graphics::graphics_draw_elements as graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout as graphics_end_vertex_layout;
pub(super) use crate::graphics::textures::textures_make_cubemap_texture_internal as textures_make_cubemap_texture_internal;
pub(super) use crate::graphics::textures::textures_texture_to_vram as textures_texture_to_vram;
pub(super) use crate::graphics::textures::is_compressed_gl_format as is_compressed_gl_format;
pub(super) use crate::graphics::textures::textures_make_texture_internal_2 as textures_make_texture_internal_2;
pub(super) use crate::graphics::textures::textures_make3_d_texture_internal as textures_make3_d_texture_internal;
pub(super) use crate::graphics::textures::textures_make_texture_color_internal as textures_make_texture_color_internal;
pub(super) use crate::graphics::textures::textures_set_wrap_2 as textures_set_wrap;
pub(super) use crate::graphics::textures::textures_make_array_texture_internal as textures_make_array_texture_internal;
pub(super) use crate::graphics::textures::textures_make_flat_cubemap_array_texture_internal as textures_make_flat_cubemap_array_texture_internal;
pub(super) use crate::graphics::textures::is_compressed_file as is_compressed_file;
#[cfg(unix)]
pub(super) use crate::compat::processpool::process_pool_num_processes as process_pool_num_processes;
#[cfg(unix)]
pub(super) use crate::graphics::textures::get_complete_path as get_complete_path;
#[cfg(unix)]
pub(super) use crate::compat::processpool::process_pool_schedule as process_pool_schedule;
pub(super) use crate::internal::filesystem::file_exists_3 as file_exists;
pub(super) use crate::images::texture_data::is_pow2 as is_pow2;
pub(super) use crate::graphics::textures::textures_load_array_slice as textures_load_array_slice;
pub(super) use crate::graphics::textures::textures_make_rectangular_texture_internal as textures_make_rectangular_texture_internal;
pub(super) use crate::graphics::textures::textures_kind_of as textures_kind_of;
pub(super) use crate::graphics::textures::textures_bind_texture_3 as textures_bind_texture_2;
pub(super) use crate::graphics::textures::textures_rebind_texture as textures_rebind_texture;
pub(super) use crate::graphics::textures::textures_invalidate_bind_cache_internal as textures_invalidate_bind_cache_internal;
pub(super) use crate::graphics::textures::textures_im_gui_texture_id as textures_im_gui_texture_id;
pub(super) use crate::graphics::vboringcontainer::frame_ring_buffer_texture as frame_ring_buffer_texture;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::textures::textures_is_compressed_2 as textures_is_compressed;
pub(super) use crate::graphics::textures::textures_reload_as_compressed_2 as textures_reload_as_compressed;
pub(super) use crate::images::texture_data::texture_data_convert_dxt as texture_data_convert_dxt;
pub(super) use crate::images::texture_data::texture_data_save_dds as texture_data_save_dds;
pub(super) use crate::internal::filesystem::create_parent_dirs as create_parent_dirs_2;
#[cfg(unix)]
pub(super) use crate::compat::processpool::process_pool_clear_queued_tasks as process_pool_clear_queued_tasks;
#[cfg(unix)]
pub(super) use crate::compat::processpool::process_pool_wait_for_tasks_to_complete as process_pool_wait_for_tasks_to_complete;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::mutex_lock as mutex_lock;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::mutex_unlock as mutex_unlock;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::vector_push_back_v7 as vector_push_back;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::sdk::std_add_v7 as std_add_2;
pub(super) use crate::sdk::std_add_v3 as std_add_3;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::sdk::vector_resize_v3 as vector_resize_4;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::sdk::init_vector_v17 as init_vector_3;
pub(super) use crate::sdk::init_vector_v9 as init_vector_4;
pub(super) use crate::sdk::init_vector_v23 as init_vector_6;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::sdk::std_append_v2 as std_append_2;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::text::assign as basic_string_assign_3;
pub(super) use crate::text::equal as std_equal_2;
pub(super) use crate::text::different as std_different_2;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back_3;
pub(super) use crate::sdk::vector_assign_v4 as vector_assign;
pub(super) use crate::graphics::textures::textures_make_cubemap_texture as textures_make_cubemap_texture;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::internal::filesystem::sanitize_path as sanitize_path;
pub(super) use crate::internal::filesystem::assemble_path_3 as assemble_path;
pub(super) use crate::asset::asset::texture::texture_asset_get_texture_ref as texture_asset_get_texture_ref;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::graphics::vbocontainer::destroy_vbo_container_vbo_container as drop_vbo_container;
unsafe extern "C" {









    #[link_name = "fwrite"] pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "realpath"] pub(super) fn realpath(a0: Ptr, a1: Ptr) -> Ptr;
    #[link_name = "strncpy"] pub(super) fn strncpy(a0: Ptr, a1: Ptr, a2: u64) -> Ptr;
    #[cfg(unix)]
    #[link_name = "fopen"] pub(super) fn fopen(a0: Ptr, a1: Ptr) -> Ptr;
}
pub(super) use crate::asset::assetref::clear as asset_ref_clear;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync_2;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::iter::list_begin as list_begin;
pub(super) use crate::view::iter::list_end as list_end;
pub(super) use crate::view::iter::next as list_iterator_next;
pub(super) use crate::view::iter::list_value as list_iterator_star;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::free as drop_vector_3;
pub(super) use crate::view::owners::vector as init_vector_7;
pub(super) use crate::view::owners::take as init_vector_8;

crate::view::vector::bind!(crate::view::records::assets::SLICES, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::view::records::assets::TEXTURE_RECORDS, vector_clear_2, clear(object: Ptr));
crate::view::vector::bind!(crate::view::records::assets::MIPS, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::assets::TEXTURE_RECORDS, vector_resize_3, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::assets::SLICES, vector_resize_5, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::assets::SLICES, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::assets::DIGESTS, drop_vector_4, free(object: Ptr));
crate::view::vector::bind!(crate::view::records::assets::DIGESTS, vector_push_back_4, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::list::empty as list_empty;
pub(super) use crate::view::list_ops::graphics_textures_list_clear as list_clear;
pub(super) use crate::view::list_ops::graphics_textures_list_push_back as list_push_back;
pub(super) use crate::internal::printing::format_sis as format_string;
pub(super) use crate::internal::printing::format_sisu as format_string_2;
pub(super) use crate::internal::printing::format_siss as format_string_3;
pub(super) use crate::internal::printing::format_si as format_string_4;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::internal::printing::format_s as format_string_5;
pub(super) use crate::internal::printing::fatal_s as fatal_error_2;
pub(super) use crate::internal::printing::format_suiiiu as format_string_6;
pub(super) use crate::view::scan::word as std_find;
pub(super) use crate::graphics::config::texture_reduction_factor as graphics_config_texture_reduction_factor;
pub(super) use crate::graphics::config::anisotropy as graphics_config_anisotropy;
pub(super) use crate::graphics::config::texture_reduce as graphics_config_texture_reduce;
pub(super) use crate::view::fields::graphics_features as graphics_features;
pub(super) use crate::view::fields::graphics_features_hdr_enable as graphics_features_hdr_enable;
pub(super) use crate::calls::find_image_path_2_with_required as find_image_path;
pub(super) use crate::calls::shaders_return_program as shaders_return_program;
pub(super) use crate::math::glm::identity as init_tmat4x4;
pub(super) use crate::math::glm::ortho as glm_ortho;
pub(super) use crate::math::glm::reverse_z as reverse_z;
pub(super) const tmat4x4_assign: unsafe fn(Ptr,Ptr) -> Ptr = crate::math::glm::assign::<16>;
pub(super) use crate::math::glm::scalar as init_tmat4x4_2;
pub(super) use crate::math::glm::xy_i as init_tvec3;
pub(super) use crate::math::glm::translate as glm_translate;
pub(super) use crate::math::glm::xyz as init_tvec3_2;
pub(super) use crate::math::glm::scale as glm_scale;
pub(super) use crate::math::glm::rotate as glm_rotate;
pub(super) use crate::math::glm::multiply as glm_detail_star;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::graphics::textures::textures_convert_to_dxt5_if_needed as textures_convert_to_dxt5_if_needed;
pub(super) use crate::calls::defaults::textures_dispose_texture_default1 as textures_dispose_texture;
pub(super) use crate::view::pair::rgba as init_im_vec4;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) use crate::globals::explicit_renderer as explicit_renderer;
pub(super) const std_min: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<u32, false>;
pub(super) const sampler_state_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<36>;
pub(super) const sampler_state_assign_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<36>;
pub(super) const mod_id_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<4>;
pub(super) use crate::gui::imgui::is_item_hovered as im_gui_is_item_hovered;
pub(super) use crate::gui::imgui::image as im_gui_image;
#[cfg(unix)]
pub(super) use crate::view::factory::process_pool as new_process_pool;
pub(super) use crate::text::destroy as drop_digest;
#[cfg(unix)]
pub(super) use crate::view::delete::process_pool as delete_process_pool;
pub(super) use crate::view::initial::sampler_state as init_sampler_state;
pub(super) use crate::view::initial::digest as init_digest;
pub(super) use crate::calls::owned::get_temp_dds_path as get_temp_dds_path;
pub(super) use crate::calls::owned::convert_image as convert_image;
pub(super) use crate::images::texture_data::lifetime::new_texture_data as new_texture_data;
pub(super) use crate::images::texture_data::lifetime::delete_texture_data as delete_texture_data;
pub(super) use crate::graphics::textures::lifetime::init_mip_view as init_mip_view;
pub(super) use crate::graphics::textures::lifetime::drop_mip_view as drop_mip_view;
pub(super) use crate::internal::asset_io::modified as get_date_modified_int64;

pub(super) use crate::graphics::state::init as init_gl_state;

pub(super) use crate::internal::modloading::init_empty_id as init_mod_id;

#[cfg(windows)]
pub(super) use crate::compat::windows::fopen;
