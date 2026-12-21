pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
// Imports for Game/savefile_script. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::game::savefile::save_file_set_write_file as save_file_set_write_file;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;

pub(super) use crate::sdk::drop_vector as drop_vector;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::game::savefile::saved_level_get_array as saved_level_get_array;
pub(super) use crate::services::online_instance;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    create as c_script_array_create,
    push as c_script_array_insert_last,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::reserve as c_script_array_reserve;
pub(super) const normal_iterator_next: unsafe fn(crate::Ptr,crate::Ptr,i32) = crate::view::iter::post_contiguous::<32>;
pub(super) use crate::view::fields::online_lobby_waiting as online_lobby_waiting;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::engine_get_type_id_by_decl as as_i_script_engine_get_type_id_by_decl;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) use crate::online::lobby::honour_mode as online_lobby_honour_mode;

pub(super) use crate::view::records::saved::assign_file as save_file_assign;

crate::globals::owned!(global_honour_campaign_save, 64, Some(crate::view::allocations::destroy_save), crate::view::records::saved::init_file);

unsafe extern "C" {
    #[link_name = "asGetActiveContext"]
    pub(super) fn as_get_active_context() -> Ptr;
}
