pub(super) use crate::math::values::divide_pixels as div;
// Imports for Graphics/decaltextures. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::decaltextures::decal_textures_instance as decal_textures_instance;
pub(super) use crate::internal::hardware_specs::get_gl_max_texture_size as get_gl_max_texture_size;
pub(super) use crate::graphics::decaltextures::log2 as log2;
pub(super) use crate::graphics::textures::textures_set_texture_name as textures_set_texture_name;
pub(super) use crate::graphics::textureatlas::texture_atlas_draw as texture_atlas_draw;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::textures::textures_is_compressed as textures_is_compressed;
pub(super) use crate::graphics::textures::textures_reload_as_compressed as textures_reload_as_compressed;
pub(super) use crate::graphics::textures::textures_get_width_2 as textures_get_width;
pub(super) use crate::graphics::textures::textures_get_height_2 as textures_get_height;

pub(super) use crate::globals::global_k_use_decal_normals;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::textures_instance;
unsafe extern "C" {
    #[link_name = "_ZN13AtlasNodeTree12AtlasNodeRef5validEv"] pub(super) fn atlas_node_ref_valid(object: Ptr) -> bool;
    #[link_name = "_ZN13AtlasNodeTree8FreeNodeERKNS_12AtlasNodeRefE"] pub(super) fn atlas_node_tree_free_node(object: Ptr, a0: Ptr);
    #[link_name = "_ZN13AtlasNodeTree5ClearEv"] pub(super) fn atlas_node_tree_clear(object: Ptr);
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync;
pub(super) use crate::view::borrow::second as reference_counter_get;
pub(super) use crate::graphics::config::texture_reduction_factor as graphics_config_texture_reduction_factor;
pub(super) use crate::calls::copied::texture_atlas_set_texture_to_node as texture_atlas_set_texture_to_node;
pub(super) use crate::view::fixed::ivec2 as init_ivec2;
pub(super) const atlas_node_ref_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
pub(super) use crate::view::handles::decal::destroy as drop_reference_counter;
pub(super) use crate::view::handles::decal::new as init_reference_counter;
pub(super) use crate::view::counted::copy as init_reference_counter_2;

crate::globals::local!(global_instance, Ptr, core::ptr::null_mut());
pub(super) use crate::view::factory::texture_atlas as new_texture_atlas;
pub(super) use crate::view::factory::decal_textures as new_decal_textures;
pub(super) use crate::view::delete::atlas_node_tree as delete_atlas_node_tree;
pub(super) use crate::view::delete::decal_textures as delete_decal_textures;
pub(super) use crate::graphics::textureatlas::delete_texture_atlas as delete_texture_atlas;
pub(super) use crate::graphics::decaltextures::storage::new_atlas_node_tree as new_atlas_node_tree;
pub(super) use crate::graphics::decaltextures::storage::atlas_node_tree_retrieve_node as atlas_node_tree_retrieve_node;
pub(super) use crate::graphics::decaltextures::storage::texture_atlas_ref_assign as texture_atlas_ref_assign;

pub(super) use crate::precision::log as log;
