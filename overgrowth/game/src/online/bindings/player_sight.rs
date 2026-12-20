pub(super) use crate::gui::controls::ui_get_foreground_draw_list as im_gui_get_foreground_draw_list;
pub(super) use crate::gui::controls::ui_add_triangle_filled as im_draw_list_add_triangle_filled;
pub(super) use crate::online::player_state::destroy as drop_player_state;
pub(super) use crate::online::player_state::init as init_player_state;
// Imports for Online/player_sight. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::objects::movementobject::movement_object_as_has_var as movement_object_as_has_var;
pub(super) use crate::objects::movementobject::movement_object_as_get_int_var as movement_object_as_get_int_var;
pub(super) use crate::online::online::online_get_original_id as online_get_original_id;
pub(super) use crate::objects::movementobject::movement_object_as_on_same_team as movement_object_as_on_same_team;
pub(super) use crate::online::pvp_rules::pv_p_rules_trait as pv_p_rules_trait;
pub(super) use crate::online::online::online_get_object_id as online_get_object_id;
pub(super) use crate::online::pvp_settings::pv_p_rules_active as pv_p_rules_active;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::online::online::online_try_get_player_state as online_try_get_player_state;
pub(super) use crate::objects::movementobject::movement_object_has_function as movement_object_has_function;
pub(super) use crate::objects::movementobject::movement_object_query_int_function as movement_object_query_int_function;
pub(super) use crate::online::lobby_settings::online_mode_setting as online_mode_setting;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::online::lobby::online_lobby_bot_uses_pv_p as online_lobby_bot_uses_pv_p;
pub(super) use crate::objects::movementobject::movement_object_as_get_bool_var as movement_object_as_get_bool_var;
pub(super) use crate::editors::map_editor::map_editor_delete_id as map_editor_delete_id;
pub(super) use crate::game::characterscript::character_script_getter_get_tag as character_script_getter_get_tag;
pub(super) use crate::scripting::scriptparams::script_params_has_param as script_params_has_param;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::online::weapon_inventory::weapon_inventory_socket_for as weapon_inventory_socket_for;
pub(super) use crate::asset::asset::item::item_get_num_hands as item_get_num_hands;
pub(super) use crate::online::weapon_inventory::weapon_inventory_supporting_grip as weapon_inventory_supporting_grip;
pub(super) use crate::editors::map_editor::map_editor_create_object as map_editor_create_object;
pub(super) use crate::main::scenegraph::scene_graph_does_object_with_id_exist as scene_graph_does_object_with_id_exist;
pub(super) use crate::scripting::scriptparams::script_params_as_set_int as script_params_as_set_int;
pub(super) use crate::scripting::scriptparams::script_params_as_add_int_checkbox as script_params_as_add_int_checkbox;
pub(super) use crate::objects::movementobject::movement_object_attach_item_to_slot as movement_object_attach_item_to_slot;
pub(super) use crate::objects::itemobject::item_object_held_by_whom as item_object_held_by_whom;
pub(super) use crate::objects::itemobject::item_object_stuck_in_whom as item_object_stuck_in_whom;
pub(super) use crate::online::online::online_is_local_avatar as online_is_local_avatar;
pub(super) use crate::online::online::online_send_to_owner_of as online_send_to_owner_of;
pub(super) use crate::online::match_score::match_score_competitive_round_live as match_score_competitive_round_live;
pub(super) use crate::objects::movementobject::movement_object_network_vitals_supported as movement_object_network_vitals_supported;
pub(super) use crate::objects::movementobject::movement_object_as_get_float_var as movement_object_as_get_float_var;
pub(super) use crate::online::match_score::match_score_competitive_seat_alive as match_score_competitive_seat_alive;
pub(super) use crate::online::match_score::match_score_results as match_score_results;
pub(super) use crate::online::waypoint_hud::waypoint_hud_tracks as waypoint_hud_tracks;
pub(super) use crate::online::lobby::online_local_peer_id as online_local_peer_id;
pub(super) use crate::online::waypoint_hud::waypoint_hud_draw_roster_tag as waypoint_hud_draw_roster_tag;
pub(super) use crate::scripting::angelscript::asfuncs::project_to_local_screen as project_to_local_screen;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::init_value as init_value;
pub(super) use crate::sdk::fast_writer_write as fast_writer_write;
pub(super) use crate::objects::movementobject::movement_object_get_view_facing as movement_object_get_view_facing;
pub(super) use crate::online::online::online_get_player_states as online_get_player_states;
pub(super) use crate::online::online::online_get_peers as online_get_peers;
pub(super) use crate::online::pvp_settings::pv_p_rules_weapon as pv_p_rules_weapon;
pub(super) use crate::online::lobby::online_get_local_player_states as online_get_local_player_states;
pub(super) use crate::globals::global_game_timer;
pub(super) use crate::online::message::handler::service as global_message_handler;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::services::online_instance;
pub(super) use crate::json::jsoncpp::api::{
    assign as value_assign,
    at_unsigned as value_at_3,
    destroy as drop_value,
};
pub(super) use crate::objects::movementobject::movement_object_as_detach_item as movement_object_network_detach_item;
pub(super) use crate::online::online::destroy_online_message_ref_online_message_ref as drop_online_message_ref;
pub(super) use crate::online::weapon_inventory::initialize_weapon_inventory_weapon_inventory as init_weapon_inventory;
unsafe extern "C" {
    #[link_name = "_ZN4Json5ValueixEPKc"] pub(super) fn value_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1EPKc"] pub(super) fn init_value_2(object: Ptr, a0: Ptr);
    #[link_name = "_ZN4Json5ValueC1Ei"] pub(super) fn init_value_4(object: Ptr, a0: i32);
    #[link_name = "_ZNK4Json5Value7isArrayEv"] pub(super) fn value_is_array(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value4sizeEv"] pub(super) fn value_size(object: Ptr) -> u32;
    #[link_name = "_ZNK4Json5Value5isIntEv"] pub(super) fn value_is_int(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value5asIntEv"] pub(super) fn value_as_int(object: Ptr) -> i32;
    #[link_name = "_ZN4Json5ValueC1Ed"] pub(super) fn init_value_5(object: Ptr, a0: f64);
    #[link_name = "_ZNK4Json5ValueixEPKc"] pub(super) fn value_at_4(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZNK4Json5Value9isNumericEv"] pub(super) fn value_is_numeric(object: Ptr) -> bool;
    #[link_name = "_ZNK4Json5Value7asFloatEv"] pub(super) fn value_as_float(object: Ptr) -> f32;



}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetmanager::sync::item::open as asset_manager_load_sync;

pub(super) use crate::online::player_state::free as drop_vector_3;
crate::view::vector::bind!(crate::view::records::PEERS, drop_vector_4, free(object: Ptr));

pub(super) use crate::online::message::outgoing::send_create_entity as online_send_2;
pub(super) use crate::online::message::outgoing::send_attach_to_message as online_send;
pub(super) use crate::online::message::outgoing::send_attach_to_message_3 as online_send_3;
pub(super) use crate::online::message::outgoing::send_to_lobby_control as online_send_to;
pub(super) use crate::online::message::outgoing::create_lobby_control as online_message_handler_template_create;
pub(super) use crate::view::borrow::present as unique_ptr_as_bool;
pub(super) use crate::view::fields::online_lobby_waiting as online_lobby_waiting;
pub(super) use crate::view::fields::online_lobby_build as online_lobby_build;
pub(super) use crate::view::fields::object_get_script_params as object_get_script_params;
pub(super) use crate::view::fields::online_coop_cutscene as online_coop_cutscene;
pub(super) use crate::calls::bullet_world_check_ray_collision_with_point as bullet_world_check_ray_collision;
pub(super) use crate::calls::movement_object_execute as movement_object_execute;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::set_parent as object_set_parent;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::online::attachment::{destroy as drop_attachment_slot, init as init_attachment_slot};
