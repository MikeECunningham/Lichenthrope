//! Engine services used while scanning the authored scene.
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_scene_graph as engine_get_scene_graph;
pub(super) use crate::online::online::online_is_client as online_is_client;
pub(super) use crate::online::online::online_is_hosting as online_is_hosting;
pub(super) use crate::online::online::online_coop_campaign as online_coop_campaign;
pub(super) use crate::online::lobby::online_campaign_main_avatar_id as online_campaign_main_avatar_id;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id as scene_graph_get_object_from_id;
pub(super) use crate::scripting::scriptparams::script_params_has_param as script_params_has_param;
pub(super) use crate::scripting::scriptparams::script_params_get_string_val as script_params_get_string_val;
pub(super) use crate::online::online::online_is_player_character as online_is_player_character;
pub(super) use crate::online::lobby::online_broadcast_lobby as online_broadcast_lobby;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::view::fields::engine_is_level_loaded as engine_is_level_loaded;
pub(super) use crate::view::fields::object_get_script_params as object_get_script_params;
pub(super) use crate::dispatch::object::get_type as object_get_type;
