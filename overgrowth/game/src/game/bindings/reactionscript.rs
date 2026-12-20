pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
// Imports for Game/reactionscript. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::item::item_has_reaction_override as item_has_reaction_override;
pub(super) use crate::asset::asset::item::item_get_reaction_override as item_get_reaction_override;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::asset::asset::reactions::reaction_get_anim_path as reaction_get_anim_path;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;
pub(super) use crate::asset::asset::reactions::reaction_is_mirrored as reaction_is_mirrored;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::sdk::basic_string_resize as basic_string_resize;
pub(super) use crate::text::copy as init_basic_string;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetmanager::sync::reaction::open as asset_manager_load_sync;

crate::view::vector::bind!(crate::asset::assetref::ITEMS, vector_assign, assign(object: Ptr, a0: Ptr) -> Ptr);
