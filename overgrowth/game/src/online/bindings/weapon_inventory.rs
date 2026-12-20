pub(super) use crate::online::weapon_inventory::anonymous_namespace_authored_weapon as anonymous_namespace_authored_weapon;
pub(super) use crate::online::weapon_inventory::anonymous_namespace_valid_item as anonymous_namespace_valid_item;
pub(super) use crate::online::weapon_inventory::anonymous_namespace_restore_tags as anonymous_namespace_restore_tags;
pub(super) use crate::online::player_state::destroy as drop_player_state;
pub(super) use crate::online::player_state::init as init_player_state;
// Imports for Online/weapon_inventory. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::online::online::online_get_original_id as online_get_original_id;
pub(super) use crate::scripting::scriptparams::script_params_has_param as script_params_has_param;
pub(super) use crate::scripting::scriptparams::script_params_as_get_int as script_params_as_get_int;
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
pub(super) use crate::online::online_utility::online_utility_is_safe_asset_path as online_utility_is_safe_asset_path;
pub(super) use crate::objects::itemobject::item_object_stuck_in_whom as item_object_stuck_in_whom;
pub(super) use crate::online::online::online_get_object_id as online_get_object_id;
pub(super) use crate::editors::map_editor::map_editor_create_object as map_editor_create_object;
pub(super) use crate::math::quaternions::initialize_quaternion_quaternion as init_quaternion;
pub(super) use crate::objects::itemobject::item_object_set_physics_transform as item_object_set_physics_transform;
pub(super) use crate::objects::itemobject::item_object_activate_physics as item_object_activate_physics;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::online::online::online_try_get_player_state as online_try_get_player_state;
pub(super) use crate::online::weapon_categories::weapon_categories_find as weapon_categories_find;
pub(super) use crate::online::campaign_difficulty::online_restored_weapon_loadout as online_restored_weapon_loadout;
pub(super) use crate::editors::map_editor::map_editor_delete_id as map_editor_delete_id;
pub(super) use crate::online::weapon_inventory::weapon_inventory_socket_for as weapon_inventory_socket_for;
pub(super) use crate::online::weapon_inventory::weapon_inventory_find_slot as weapon_inventory_find_slot;
pub(super) use crate::objects::movementobject::movement_object_attach_item_to_slot as movement_object_attach_item_to_slot;

pub(super) use crate::sdk::init_value as init_value;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::value_get as value_get;
pub(super) use crate::text::compare_c as basic_string_compare;
pub(super) use crate::sdk::drop_ti_xml_document as drop_ti_xml_document;
pub(super) use crate::sdk::ti_xml_document_load_file_v2 as ti_xml_document_load_file;
pub(super) use crate::text::different_c as std_different_3;
pub(super) use crate::sdk::value_begin as value_begin;
pub(super) use crate::sdk::value_end as value_end;
pub(super) use crate::sdk::value_const_iterator_next as value_const_iterator_next;
pub(super) use crate::sdk::value_iterator_base_different as value_iterator_base_different;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::equal as std_equal_2;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::sdk::std_to_string as std_to_string;
pub(super) use crate::sdk::std_add_v4 as std_add;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::sdk::std_add_v6 as std_add_3;
pub(super) use crate::objects::itemobject::item_object_get_physics_transform_include_offset as item_object_get_physics_transform_include_offset;
pub(super) use crate::math::mat4::mat4_get_translation_part as mat4_get_translation_part;
pub(super) use crate::math::quaternions::quaternion_from_mat4 as quaternion_from_mat4;
pub(super) use crate::objects::itemobject::item_object_get_transform as item_object_get_transform;
pub(super) use crate::online::friendly_progression::friendly_progression_get_build as friendly_progression_get_build;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::services::online_instance;
pub(super) use crate::json::jsoncpp::api::{
    append as value_append,
    assign as value_assign,
    at as value_at_3,
    at_unsigned as value_at_4,
    copy as init_value_5,
    deref as value_const_iterator_star,
    destroy as drop_value,
};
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
unsafe extern "C" {
    #[link_name = "_ZN4Json5ValueixEPKc"] pub(super) fn value_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"] pub(super) fn init_value_2(object: Ptr, a0: Ptr);
    #[link_name = "_ZN4Json5ValueC1Ei"] pub(super) fn init_value_3(object: Ptr, a0: i32);
    #[link_name = "_ZN4Json5ValueC1Eb"] pub(super) fn init_value_4(object: Ptr, a0: bool);
    #[link_name = "_ZNK4Json5Value8isMemberEPKc"] pub(super) fn value_is_member(object: Ptr, a0: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value6asBoolEv"] pub(super) fn value_as_bool(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5ValueixEPKc"] pub(super) fn value_at_2(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZNK4Json5Value5asIntEv"] pub(super) fn value_as_int(object: Ptr) -> i32;
    #[link_name = "_ZNK4Json5Value6asUIntEv"] pub(super) fn value_as_u_int(object: Ptr) -> u32;
    #[link_name = "lich_inventory_record"] pub(super) fn lich_inventory_record(a0: Ptr, a1: Ptr, a2: i32, a3: i32, a4: bool);
    #[link_name = "lich_inventory_free"] pub(super) fn lich_inventory_free(a0: Ptr, a1: Ptr) -> i32;
    #[link_name = "lich_inventory_support"] pub(super) fn lich_inventory_support(a0: Ptr, a1: i32, a2: Ptr) -> i32;
    #[link_name = "lich_inventory_can_place"] pub(super) fn lich_inventory_can_place(a0: Ptr, a1: i32, a2: Ptr, a3: Ptr, a4: Ptr) -> i32;
    #[link_name = "lich_inventory_socket"] pub(super) fn lich_inventory_socket(a0: i32, a1: bool) -> i32;
    #[link_name = "lich_inventory_choose"] pub(super) fn lich_inventory_choose(a0: Ptr, a1: u32, a2: bool, a3: i32, a4: Ptr) -> i32;
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"] pub(super) fn init_value_6(object: Ptr, a0: u32);
    #[link_name = "_ZNK4Json5Value8isObjectEv"] pub(super) fn value_is_object(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value8isStringEv"] pub(super) fn value_is_string(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value5isIntEv"] pub(super) fn value_is_int(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value6isBoolEv"] pub(super) fn value_is_bool(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value7isArrayEv"] pub(super) fn value_is_array(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value4sizeEv"] pub(super) fn value_size(object: Ptr) -> u32;
    #[link_name = "_ZNK4Json5Value6isNullEv"] pub(super) fn value_is_null(object: Ptr) -> bool;
    #[link_name = "_ZN4Json5ValueC1Ed"] pub(super) fn init_value_7(object: Ptr, a0: f64);
    #[link_name = "_ZNK4Json5Value9isNumericEv"] pub(super) fn value_is_numeric(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value8asDoubleEv"] pub(super) fn value_as_double(object: Ptr) -> f64;
    #[link_name = "lich_inventory_transform"] pub(super) fn lich_inventory_transform(a0: Ptr, a1: bool) -> i32;
    #[link_name = "_ZNK4Json5Value7asFloatEv"] pub(super) fn value_as_float(object: Ptr) -> f32;
    #[link_name = "lich_inventory_pending"] pub(super) fn lich_inventory_pending(a0: i32, a1: i32, a2: Ptr) -> i32;
    #[link_name = "lich_inventory_reuse"] pub(super) fn lich_inventory_reuse(a0: u32, a1: u32) -> i32;
    #[link_name = "lich_inventory_mirrored"] pub(super) fn lich_inventory_mirrored(a0: i32) -> i32;
}
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different_4;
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
pub(super) use crate::view::owners::tree as init_set;
pub(super) use crate::view::owners::list as init_list;
pub(super) use crate::view::owners::tree as init_map;

pub(super) use crate::online::message::outgoing::send_create_entity as online_send;
pub(super) use crate::online::message::outgoing::send_set_object_enabled_message as online_send_4;
pub(super) use crate::online::message::outgoing::send_attach_to_message as online_send_3;
pub(super) use crate::online::message::outgoing::send_attach_to_message_2 as online_send_2;
pub(super) use crate::online::message::outgoing::send_attach_to_message_3 as online_send_5;
pub(super) use crate::view::tree::lookup::count_signed as set_count;
pub(super) use crate::view::tree_ops::sdk_set_insert_v3 as set_insert;
pub(super) use crate::view::tree_ops::sdk_set_insert_v4 as set_insert_2;
pub(super) use crate::view::tree_ops::sdk_drop_set_v2 as drop_set;
pub(super) use crate::view::tree_ops::online_weapon_inventory_drop_map as drop_map;
pub(super) use crate::view::tree_ops::online_weapon_inventory_map_emplace as map_emplace;
pub(super) use crate::view::tree_ops::online_weapon_inventory_map_at as map_at;
pub(super) use crate::view::list_ops::editors_map_editor_drop_list as drop_list;
pub(super) use crate::view::borrow::first as initializer_list_begin;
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
pub(super) const array_end: unsafe extern "C" fn(Ptr) -> Ptr = crate::view::borrow::end::<32>;
pub(super) use crate::math::values::matrix_element as quaternion_at;
pub(super) use crate::math::values::matrix_element as quaternion_at_2;
pub(super) const array_end_2: unsafe extern "C" fn(Ptr) -> Ptr = crate::view::borrow::end::<32>;
pub(super) use crate::json::jsoncpp::api::as_text as value_as_string;
pub(super) use crate::online::attachment::{destroy as drop_attachment_slot, init as init_attachment_slot};
pub(super) use crate::online::attachment::assign as attachment_slot_assign;
pub(super) use crate::view::release::build as drop_build;
