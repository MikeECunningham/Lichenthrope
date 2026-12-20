pub(super) use crate::scripting::angelscript::registration::global_function as as_context_register_global_function;
// Imports for Game/scriptablecampaign. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::game::level::level_message as level_message;
pub(super) use crate::game::savefile_script::attach_save_file as attach_save_file;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_expected_function as as_context_register_expected_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_export_docs as as_context_export_docs;
pub(super) use crate::scripting::angelscript::ascontext::as_context_load_script as as_context_load_script;

pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::internal::printing::format_ss as format_string;
pub(super) use crate::view::fixed::as_data as init_as_data;
pub(super) use crate::math::values::matrix_element as ivec2_at;
pub(super) use crate::view::factory::as_context as new_as_context;
