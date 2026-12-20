pub(super) use crate::view::fields::sound_group_info_get_num_variants as sound_group_info_get_num_variants;
pub(super) use crate::view::fields::sound_group_info_get_volume as sound_group_info_get_volume;
pub(super) use crate::view::fields::sound_group_info_get_delay as sound_group_info_get_delay;
pub(super) use crate::view::fields::sound_group_info_get_max_distance as sound_group_info_get_max_distance;
// Imports for Asset/Asset/soundgroup. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::asset::asset::soundgroup::sound_group_load as sound_group_load;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::sdk::vector_resize_v4 as vector_resize;
pub(super) use crate::text::copy as init_basic_string;
pub(super) use crate::asset::asset::soundgroupinfo::sound_group_info_get_sound_path as sound_group_info_get_sound_path;
unsafe extern "C" {
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::sound_group_info::open as asset_manager_load_sync;
pub(super) use crate::view::owners::clear as vector_clear;
