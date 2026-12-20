// Imports for Asset/Asset/levelinfo. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::move_to as init_basic_string;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::utility::hash::murmur_hash_to_string as murmur_hash_to_string;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::internal::filesystem::assemble_path_3 as assemble_path;
pub(super) use crate::internal::filesystem::split_path_file_name_2 as split_path_file_name;
pub(super) use crate::internal::path::valid as path_is_valid;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::file_hash_asset::open as asset_manager_load_sync;
pub(super) use crate::calls::asset as find_file_path;
pub(super) use crate::internal::path::absolute_string as path_get_abs_path_str;
pub(super) use crate::internal::path::source as path_get_modsource;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, crate::view::pair::Text>;
pub(super) use crate::dispatch::resources::level_xml_parser_load as level_xml_parser_load;
pub(super) use crate::dispatch::resources::level_xml_parser_save as level_xml_parser_save;
pub(super) use crate::dispatch::resources::level_xml_parser_clear as level_xml_parser_clear;
pub(super) use crate::calls::owned::generate_parallel_path as generate_parallel_path;
