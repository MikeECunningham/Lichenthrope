// Imports for Game/terraininfo. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::detailmapinfo::detail_map_info_return_paths as detail_map_info_return_paths;
pub(super) use crate::game::detailobjectlayer::detail_object_layer_return_paths as detail_object_layer_return_paths;

pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::text::destroy as drop_basic_string;

crate::view::vector::bind!(crate::game::terraininfo::storage::MAPS, vector_clear, clear(object: Ptr));
crate::view::vector::bind!(crate::game::terraininfo::storage::OBJECTS, vector_clear_2, clear(object: Ptr));
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
