// Imports for Scripting/scriptfile. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::modloading::mod_loading_instance as mod_loading_instance;
pub(super) use crate::internal::config::config_at as config_at;
pub(super) use crate::internal::returnpathutil::return_path_util_return_paths_from_path as return_path_util_return_paths_from_path;

pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_append_v2 as std_append_2;
pub(super) use crate::sdk::pointer_std_endl as pointer_std_endl;
pub(super) use crate::sdk::basic_ostream_append as basic_ostream_append;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::globals::global_config;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_script_dir_path;
pub(super) use crate::services::script_file_cache_instance;
pub(super) use crate::internal::path::full as path_get_full_path;
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::scripting::scriptfile::includes::DEPENDENCIES, vector_push_back, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::internal::config::variant::boolean as string_variant_to_bool;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::view::tree_ops::scripting_scriptfile_map_at as map_at;
pub(super) use crate::view::tree_ops::scripting_scriptfile_map_clear as map_clear;
pub(super) use crate::view::list_ops::scripting_scriptfile_list_clear as list_clear;
pub(super) use crate::view::list_ops::scripting_scriptfile_list_emplace_back as list_emplace_back;
pub(super) use crate::internal::printing::fatal_ss as fatal_error;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::internal::path::source as path_get_modsource;
pub(super) use crate::internal::path::assign as path_assign;
pub(super) use crate::calls::asset_in as find_file_path;
pub(super) use crate::internal::path::requested_string as path_get_original_path_str;
pub(super) use crate::calls::owned::mod_loading_get_mod_name as mod_loading_get_mod_name;
pub(super) use crate::internal::asset_io::modified as get_date_modified_int64_2;
pub(super) use crate::internal::asset_io::path_modified as get_date_modified_int64;
pub(super) use crate::internal::asset_io::display as append;
