// Imports for Online/survival_equipment. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::online::online::online_is_local_avatar as online_is_local_avatar;
pub(super) use crate::main::scenegraph::scene_graph_does_object_with_id_exist as scene_graph_does_object_with_id_exist;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::objects::itemobject::item_object_item_ref as item_object_item_ref;
pub(super) use crate::asset::asset::item::item_get_item_type as item_get_item_type;
pub(super) use crate::objects::itemobject::item_object_activate_physics as item_object_activate_physics;
pub(super) use crate::online::campaign_difficulty::online_recall_purchased_weapons as online_recall_purchased_weapons;

pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::services::online_instance;
pub(super) use crate::online::weapon_inventory::initialize_weapon_inventory_weapon_inventory as init_weapon_inventory;
pub(super) use crate::asset::assetref::get as asset_ref_get;

pub(super) use crate::online::message::outgoing::send_attach_to_message_2 as online_send;
pub(super) use crate::online::online::online_is_survival_mode as online_is_survival_mode;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::objects::itemobject::item_object_set_linear_velocity as item_object_set_linear_velocity;
pub(super) use crate::dispatch::world::movement_object_disconnect as movement_object_disconnect;
pub(super) const array_end: unsafe extern "C" fn(Ptr) -> Ptr = crate::view::borrow::end::<32>;
