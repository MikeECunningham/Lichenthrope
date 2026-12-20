pub(super) use crate::objects::object::base_dispose as object_dispose;
pub(super) use crate::view::fields::object_set_enabled as object_set_enabled;
// Imports for Objects/dynamiclightobject. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::graphics::dynamiclightcollection::dynamic_light_collection_get_light_from_id as dynamic_light_collection_get_light_from_id;
pub(super) use crate::math::mat4::mat4_set_scale as mat4_set_scale;
pub(super) use crate::math::mat4::mat4_set_translation_part as mat4_set_translation_part;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_wire_mesh as debug_draw_add_wire_mesh;
pub(super) use crate::graphics::dynamiclightcollection::dynamic_light_collection_add_light as dynamic_light_collection_add_light;
pub(super) use crate::graphics::dynamiclightcollection::dynamic_light_collection_delete_light as dynamic_light_collection_delete_light;
pub(super) use crate::game::entity_description::entity_description_add_vec3 as entity_description_add_vec3;
pub(super) use crate::game::entity_description::entity_description_add_float as entity_description_add_float;

pub(super) use crate::runtime::magnitude as std_fabs;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::globals::global_g_debug_runtime_disable_dynamic_light_object_draw;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::objects::object::{
    object_get_desc,
    object_moved,
    object_receive_object_message_va_list,
    object_set_from_desc,
};
pub(super) use crate::view::fields::graphics_media_mode as graphics_media_mode;
pub(super) use crate::objects::message::next_pointer as next_vec3;
pub(super) use crate::objects::message::next_pointer as next_float;
pub(super) use crate::objects::dynamiclightobject::radius_from_scale as radius_from_scale;
pub(super) use crate::view::buffers::read_first as memread;
