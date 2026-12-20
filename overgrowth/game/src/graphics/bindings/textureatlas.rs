pub(super) use crate::math::values::divide_pixels as div;
pub(super) use crate::math::values::div2 as vec2_div;
pub(super) const init_texture_atlas_ref: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<40>;
pub(super) use crate::view::fields::atlas_node_tree_get_node_root as atlas_node_tree_get_node_root;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
// Imports for Graphics/textureatlas. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::textureref::texture_ref_assign as texture_ref_assign;
pub(super) use crate::graphics::textures::textures_set_texture_name as textures_set_texture_name;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::textures::textures_get_width as textures_get_width;
pub(super) use crate::graphics::textures::textures_get_height as textures_get_height;
pub(super) use crate::graphics::textures::textures_sub_image_2 as textures_sub_image;
pub(super) use crate::graphics::textureatlas::texture_atlas_draw_to_atlas_node as texture_atlas_draw_to_atlas_node;

pub(super) use crate::asset::asset::texture::texture_asset_get_texture_ref as texture_asset_get_texture_ref;
pub(super) use crate::math::values::add2 as vec2_add;
pub(super) use crate::math::values::sub2 as vec2_sub;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync;
pub(super) use crate::view::deque_ops::graphics_textureatlas_queue_push as queue_push;
pub(super) use crate::view::deque::empty as queue_empty;
pub(super) use crate::view::deque::front as queue_front;
pub(super) use crate::view::deque_ops::graphics_textureatlas_queue_pop as queue_pop;
pub(super) use crate::graphics::config::texture_reduction_factor as graphics_config_texture_reduction_factor;
pub(super) use crate::calls::defaults::textures_make_texture_2_default1 as textures_make_texture;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<crate::view::pair::Text, Ptr>;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, Ptr>;
pub(super) use crate::math::values::matrix_element as ivec2_at;
pub(super) use crate::view::fixed::ivec2 as init_ivec2;
pub(super) use crate::math::values::matrix_element as ivec2_at_2;
pub(super) const ivec2_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign_indices::<2>;
pub(super) use crate::view::construct::coordinates as init_vec2;
