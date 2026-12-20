// Imports for Graphics/detailmapinfo. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::material::open as asset_manager_load_sync;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::dispatch::resources::asset_info_return_paths as material_return_paths;
