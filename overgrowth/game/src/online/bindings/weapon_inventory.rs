pub(super) use crate::online::player_state::destroy as drop_player_state;
pub(super) use crate::online::player_state::init as init_player_state;
pub(super) use crate::online::online::online_get_original_id as online_get_original_id;
pub(super) use crate::scripting::scriptparams::script_params_as_set_int as script_params_as_set_int;
pub(super) use crate::scripting::scriptparams::script_params_as_add_int_checkbox as script_params_as_add_int_checkbox;
pub(super) use crate::online::campaign_difficulty::online_track_restored_purchase as online_track_restored_purchase;
pub(super) use crate::objects::itemobject::item_object_item_ref as item_object_item_ref;
pub(super) use crate::asset::asset::item::item_get_num_hands as item_get_num_hands;
pub(super) use crate::objects::itemobject::item_object_held_by_whom as item_object_held_by_whom;
pub(super) use crate::objects::movementobject::movement_object_as_has_var as movement_object_as_has_var;
pub(super) use crate::objects::movementobject::movement_object_as_get_array_int_var as movement_object_as_get_array_int_var;
pub(super) use crate::main::scenegraph::scene_graph_does_object_with_id_exist as scene_graph_does_object_with_id_exist;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::objects::movementobject::movement_object_rigged_object as movement_object_rigged_object;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_get_attached as item_object_script_reader_get_attached;
pub(super) use crate::objects::riggedobject::rigged_object_available_item_slots as rigged_object_available_item_slots;
pub(super) use crate::asset::asset::item::item_get_item_type as item_get_item_type;
pub(super) use crate::objects::itemobject::item_object_stuck_in_whom as item_object_stuck_in_whom;
pub(super) use crate::online::online::online_get_object_id as online_get_object_id;
pub(super) use crate::editors::map_editor::map_editor_create_object as map_editor_create_object;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::online::online::online_try_get_player_state as online_try_get_player_state;
pub(super) use crate::online::weapon_categories::weapon_categories_find as weapon_categories_find;
pub(super) use crate::online::campaign_difficulty::online_restored_weapon_loadout as online_restored_weapon_loadout;
pub(super) use crate::editors::map_editor::map_editor_delete_id as map_editor_delete_id;
pub(super) use crate::objects::movementobject::movement_object_attach_item_to_slot as movement_object_attach_item_to_slot;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file_v2 as ti_xml_document_load_file;
pub(super) use crate::objects::itemobject::item_object_get_physics_transform_include_offset as item_object_get_physics_transform_include_offset;
pub(super) use crate::math::mat4::mat4_get_translation_part as mat4_get_translation_part;
pub(super) use crate::math::quaternions::quaternion_from_mat4 as quaternion_from_mat4;
pub(super) use crate::online::friendly_progression::friendly_progression_get_build as friendly_progression_get_build;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::services::online_instance;
pub(super) use crate::objects::movementobject::movement_object_as_detach_item as movement_object_network_detach_item;
pub(super) use crate::internal::path::{
    full as path_get_full_path,
    valid as path_is_valid,
};
pub(super) use crate::online::weapon_inventory::initialize_weapon_inventory_weapon_inventory as init_weapon_inventory;
pub(super) use crate::xml::nodes::{
    document as init_ti_xml_document,
    first_named as ti_xml_node_first_child_element,
    first_text as ti_xml_element_get_text,
};
pub(super) use crate::inventory::lich_inventory_record;
pub(super) use crate::inventory::lich_inventory_free;
pub(super) use crate::inventory::lich_inventory_support;
pub(super) use crate::inventory::lich_inventory_can_place;
pub(super) use crate::inventory::lich_inventory_socket;
pub(super) use crate::inventory::lich_inventory_choose;
pub(super) use crate::inventory::lich_inventory_pending;
pub(super) use crate::inventory::lich_inventory_reuse;
pub(super) use crate::inventory::lich_inventory_mirrored;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::view::iter::list_begin as list_begin;
pub(super) use crate::view::iter::list_end as list_end;
pub(super) use crate::view::iter::next as list_iterator_next;
pub(super) use crate::view::iter::list_value as list_iterator_star;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::iter::list_begin as list_begin_2;
pub(super) use crate::view::iter::list_end as list_end_2;
pub(super) use crate::view::iter::next as list_iterator_next_2;
pub(super) use crate::view::iter::list_value as list_iterator_star_2;
pub(super) use crate::view::iter::different as std_different_2;
pub(super) use crate::view::owners::list as init_list;

pub(super) use crate::online::message::outgoing::send_create_entity as online_send;
pub(super) use crate::online::message::outgoing::send_set_object_enabled_message as online_send_4;
pub(super) use crate::online::message::outgoing::send_attach_to_message as online_send_3;
pub(super) use crate::online::message::outgoing::send_attach_to_message_2 as online_send_2;
pub(super) use crate::online::message::outgoing::send_attach_to_message_3 as online_send_5;
pub(super) use crate::view::list_ops::editors_map_editor_drop_list as drop_list;
pub(super) const initializer_list_end: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<8>;
pub(super) use crate::view::borrow::present as unique_ptr_as_bool;
pub(super) use crate::view::fields::object_get_script_params as object_get_script_params;
pub(super) use crate::calls::asset_lookup as find_file_path;
pub(super) use crate::calls::movement_object_execute as movement_object_execute;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::disconnect as object_disconnect;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::dispatch::object::set_rotation as object_set_rotation;
pub(super) use crate::dispatch::object::set_parent as object_set_parent;
pub(super) use crate::dispatch::object::set_enabled as object_set_enabled;
pub(super) use crate::online::attachment::{destroy as drop_attachment_slot, init as init_attachment_slot};
pub(super) use crate::online::attachment::assign as attachment_slot_assign;
pub(super) use crate::view::release::build as drop_build;
