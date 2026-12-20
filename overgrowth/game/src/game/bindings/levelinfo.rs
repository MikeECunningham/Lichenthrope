// Imports for Game/levelinfo. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::game::terraininfo::terrain_info_set_defaults as terrain_info_set_defaults;
pub(super) use crate::game::skyinfo::sky_info_set_defaults as sky_info_set_defaults;
pub(super) use crate::ai::navmeshparameters::initialize_nav_mesh_parameters_nav_mesh_parameters as init_nav_mesh_parameters;
pub(super) use crate::game::terraininfo::terrain_info_return_paths as terrain_info_return_paths;
pub(super) use crate::internal::returnpathutil::return_path_util_return_paths_from_path as return_path_util_return_paths_from_path;
pub(super) use crate::game::entity_description::entity_description_return_paths as entity_description_return_paths;

pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::sdk::vector_clear_v4 as vector_clear;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add as std_add_2;

crate::view::vector::bind!(crate::view::records::ENTITY, vector_clear_2, clear(object: Ptr));
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::internal::printing::format_s as format_string;
pub(super) use crate::internal::printing::format_u as format_string_2;
pub(super) const nav_mesh_parameters_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<28>;
