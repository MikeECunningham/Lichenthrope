// Imports for Game/avatar_control_manager. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::user_input::input::input_allocate_remote_player_input as input_allocate_remote_player_input;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::user_input::input::input_get_local_player_input_id as input_get_local_player_input_id;
pub(super) use crate::online::online::online_is_local_avatar as online_is_local_avatar;
pub(super) use crate::objects::movementobject::movement_object_change_control_script as movement_object_change_control_script;
pub(super) use crate::objects::movementobject::movement_object_as_get_int_var as movement_object_as_get_int_var;
pub(super) use crate::main::scenegraph::scene_graph_get_player_character_i_ds as scene_graph_get_player_character_i_ds;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::online::online::online_is_client as online_is_client;
pub(super) use crate::editors::map_editor::map_editor_create_object as map_editor_create_object;
pub(super) use crate::online::lobby::online_local_lobby_player_count as online_local_lobby_player_count;
pub(super) use crate::user_input::input::input_set_up_for_x_players as input_set_up_for_x_players;
pub(super) use crate::online::lobby::online_local_peer_id as online_local_peer_id;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::main::engine::engine_get_split_screen as engine_get_split_screen;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::game::level::level_get_npc_script as level_get_npc_script;
pub(super) use crate::game::level::level_get_pc_script as level_get_pc_script;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::online::online::online_get_player_states as online_get_player_states;
pub(super) use crate::globals::global_awake;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::services::active_cameras_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::services::online_instance;

pub(super) use crate::online::player_state::free as drop_vector_2;
pub(super) use crate::graphics::camera::active::create as active_cameras_create_virtual_camera_instance;
pub(super) use crate::graphics::camera::active::current_id as active_cameras_get_id;
pub(super) use crate::graphics::camera::active::set as active_cameras_set;
pub(super) use crate::graphics::camera::active::get as active_cameras_get_camera;
pub(super) use crate::view::tree_ops::game_avatar_control_manager_map_at as map_at;
pub(super) use crate::view::fields::camera_get_camera_object as camera_get_camera_object;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::calls::defaults::input_set_up_for_x_players_default1 as input_set_up_for_x_players_2;
