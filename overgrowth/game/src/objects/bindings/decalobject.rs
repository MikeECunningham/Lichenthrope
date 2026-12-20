// Imports for Objects/decalobject. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::editors::map_editor::map_editor_remove_object as map_editor_remove_object;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_field_read_string as entity_description_field_read_string;
pub(super) use crate::objects::decalobject::decal_object_load as decal_object_load;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::graphics::decaltextures::decal_textures_instance as decal_textures_instance;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::different as std_different_2;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::math::mat4::mat4_star_4 as mat4_star;
pub(super) use crate::globals::global_g_debug_runtime_disable_decal_object_draw;
pub(super) use crate::globals::global_g_debug_runtime_disable_decal_object_pre_draw_frame;
pub(super) use crate::globals::global_game_timer;
pub(super) use crate::globals::global_texture_cache;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_receive_object_message_va_list,
    object_set_from_desc,
};
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::equal as std_equal;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetmanager::sync::decal_file::open as asset_manager_load_sync;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::objects_decalobject_map_erase as map_erase;
pub(super) use crate::view::tree_ops::objects_decalobject_map_at as map_at;
pub(super) use crate::internal::printing::format_is as format_string;
pub(super) use crate::internal::printing::format_ss as format_string_2;
pub(super) use crate::calls::debug_draw_add_line as debug_draw_add_line;
pub(super) use crate::dispatch::world::color_tint_component_receive_object_message_va_list as color_tint_component_receive_object_message_va_list;
pub(super) use crate::dispatch::world::color_tint_component_add_to_description as color_tint_component_add_to_description;
pub(super) use crate::dispatch::world::color_tint_component_set_from_description as color_tint_component_set_from_description;
pub(super) use crate::view::handles::decal::set as reference_counter_set;
pub(super) use crate::view::counted::count as reference_counter_get_reference_count;
pub(super) use crate::view::handles::decal::destroy as drop_reference_counter;
pub(super) use crate::view::handles::decal::assign as reference_counter_assign;
pub(super) use crate::calls::owned::decal_textures_allocate_texture as decal_textures_allocate_texture;
