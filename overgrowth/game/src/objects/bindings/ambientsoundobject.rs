pub(super) use crate::sound::descriptors::destroy as drop_sound_play_info;
pub(super) use crate::sound::descriptors::copy as init_sound_play_info_2;
pub(super) use crate::sound::descriptors::queue as threaded_sound_play;
pub(super) use crate::sound::descriptors::destroy_group as drop_sound_group_play_info;
// Imports for Objects/ambientsoundobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::ambientsounds::ambient_sound_get_sound_type as ambient_sound_get_sound_type;
pub(super) use crate::asset::asset::ambientsounds::ambient_sound_get_path as ambient_sound_get_path;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_sound as engine_get_sound;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_create_handle as threaded_sound_create_handle;
pub(super) use crate::game::entity_description::entity_description_field_read_string as entity_description_field_read_string;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::ambientsounds::ambient_sound_get_delay_no_lower as ambient_sound_get_delay_no_lower;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_set_position as threaded_sound_set_position;
pub(super) use crate::objects::ambientsoundobject::ambient_sound_object_in_camera_range as ambient_sound_object_in_camera_range;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_play_group as threaded_sound_play_group;
pub(super) use crate::asset::asset::ambientsounds::ambient_sound_get_delay as ambient_sound_get_delay;
pub(super) use crate::game::entity_description::entity_description_add_string as entity_description_add_string;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::different as std_different;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_set_from_desc,
};
unsafe extern "C" {
    #[link_name = "_ZN13SoundPlayInfoC1Ev"] pub(super) fn init_sound_play_info(object: Ptr);
    #[link_name = "_ZN18SoundGroupPlayInfoC1ERK10SoundGroupRK4vec3"] pub(super) fn init_sound_group_play_info(object: Ptr, a0: Ptr, a1: Ptr);
}
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::get as asset_ref_star;
pub(super) use crate::asset::assetmanager::sync::ambient_sound::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::sound_group::open as asset_manager_load_sync_2;
