pub(super) use crate::objects::object::base_locked_children as object_locked_children;
// Imports for Objects/prefab. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::game::entity_description::entity_description_get_field as entity_description_get_field;
pub(super) use crate::game::entity_description::entity_description_field_read_bool as entity_description_field_read_bool;
pub(super) use crate::game::entity_description::entity_description_field_read_path as entity_description_field_read_path;
pub(super) use crate::game::entity_description::entity_description_add_bool as entity_description_add_bool;
pub(super) use crate::game::entity_description::entity_description_add_path as entity_description_add_path;
pub(super) use crate::game::entity_description::entity_description_add_vec3 as entity_description_add_vec3;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::objects::group::group_get_sanity as group_get_sanity;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::group::{
    group_get_desc,
    group_init_shape,
    group_set_from_desc,
};
pub(super) use crate::objects::object::object_infrequent_update;
pub(super) use crate::internal::printing::format_il as format_string;
pub(super) use crate::internal::printing::format_sl as format_string_2;
pub(super) use crate::dispatch::world::group_init_rel_mats as group_init_rel_mats;
pub(super) use crate::view::buffers::read_first as memread;
