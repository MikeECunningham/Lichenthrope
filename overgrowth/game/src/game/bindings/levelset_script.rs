pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
// Imports for Game/levelset_script. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::level_set::open as asset_manager_load_sync;
pub(super) use crate::view::iter::list_begin as list_begin;
pub(super) use crate::view::iter::list_end as list_end;
pub(super) use crate::view::iter::list_value as list_const_iterator_star;
pub(super) use crate::view::iter::next as list_const_iterator_next;
pub(super) use crate::view::iter::copy as init_list_const_iterator;
pub(super) use crate::view::iter::assign as list_const_iterator_assign;
pub(super) use crate::view::iter::equal as std_equal;
pub(super) use crate::view::fields::level_set_level_paths as level_set_level_paths;
pub(super) use crate::game::levelset_script::new_reader as new_level_set_reader;
pub(super) use crate::game::levelset_script::open_reader as new_level_set_reader_2;
pub(super) use crate::game::levelset_script::delete_reader as delete_level_set_reader;
