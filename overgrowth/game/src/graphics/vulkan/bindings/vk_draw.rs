pub(super) use crate::utility::desktop::set_thread_priority as sdl_set_thread_priority;
pub(super) use crate::graphics::vulkan::vk_draw::vk_draw_anonymous_namespace_log_once as vk_draw_anonymous_namespace_log_once;
pub(super) const init_stats: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<32>;
// Imports for Graphics/Vulkan/vk_draw. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::vulkan::vk_gl::vkgl_delete_textures as vkgl_delete_textures;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_create_textures as vkgl_create_textures;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_texture_storage2_d as vkgl_texture_storage2_d;
pub(super) use crate::graphics::vulkan::vk_queries::vk_queries_on_pass_end as vk_queries_on_pass_end;
pub(super) use crate::graphics::vulkan::vk_queries::vk_queries_on_pass_begin as vk_queries_on_pass_begin;
pub(super) use crate::graphics::textures::textures_unit_binding as textures_unit_binding;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_get_texture_sub_image as vkgl_get_texture_sub_image;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_blit as vkgl_blit;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::graphics::vulkan::vk_compile::vk_compile_shipped_dir as vk_compile_shipped_dir;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::textures_instance;
unsafe extern "C" {
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "fwrite"] pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "getenv"] pub(super) fn getenv(a0: Ptr) -> Ptr;
}

pub(super) use crate::graphics::config::fsaa_samples as graphics_config_fsaa_samples;

crate::globals::local!(global_passes, u64, 0);
crate::globals::local!(global_draws, u64, 0);
crate::globals::local!(global_skipped, u64, 0);
