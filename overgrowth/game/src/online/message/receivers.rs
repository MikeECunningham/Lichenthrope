// SPDX-License-Identifier: Apache-2.0
//! Online packet handlers call the game directly. The independent wire
//! fixture supplies a C++ receiver table in place of this module.
pub(super) use crate::internal::modloading::lich_catalog_levels;
pub(super) use crate::objects::envobject::lich_env_queue;
pub(super) use crate::objects::itemobject::item_object_play_impact_sound as impact;
pub(super) use crate::objects::movementobject::remote_sound::{
    lich_group_voice, lich_material_sound, lich_mixer, lich_play_clip, lich_proxy,
    lich_sound_object, lich_with_clip, lich_with_group,
};
pub(super) use crate::objects::movementobject::{
    lich_cut_queue, lich_paint_avatar, lich_palette_count,
};
pub(super) use crate::objects::riggedobject::morph_packets::lich_queue_morph;
pub(super) use crate::online::campaign_difficulty::online_receive_campaign_scale as receive_scale;
pub(super) use crate::online::clock_sync::{
    clock_sync_add_sample as add_sample, clock_sync_rtt as rtt, online_clock_ms as now_ms,
};
pub(super) use crate::online::edit_sync::edit_sync_queue as enqueue;
pub(super) use crate::online::lobby::{
    online_apply_assigned_team as apply_team, online_local_peer_id as local,
    online_receive_lobby_control as receive_lobby,
};
pub(super) use crate::online::message::outgoing::{
    lich_send_build, lich_send_chat, lich_send_client, lich_signal_loaded,
};
pub(super) use crate::online::online::admission::{
    lich_accept_client, lich_assigned_file, lich_bad_request, lich_exclude_avatar, lich_has_map,
    lich_map_error, lich_menu_request, lich_names_add, lich_names_clear, lich_names_free,
    lich_names_init, lich_names_local, lich_names_view, lich_preload_name, lich_preloaded,
    lich_release_avatar, lich_reset_avatars, lich_reset_bindings, lich_reset_slot,
    lich_screens_add, lich_screens_view, lich_set_level, lich_spawned_avatar,
};
pub(super) use crate::online::online::binding_table::{
    lich_bind_assign, lich_bind_each, lich_bind_free, lich_bind_init, lich_bind_insert,
    lich_bind_reset,
};
pub(super) use crate::online::online::data_queue::{lich_actor_data, lich_data_queue};
pub(super) use crate::online::online::object_updates::{
    lich_create_entity, lich_edit_pose, lich_env_bounds, lich_env_matrix, lich_host_started,
    lich_item_matrix, lich_item_pose, lich_network_time, lich_note_preview, lich_parent,
    lich_sync_physics, lich_world_id,
};
pub(super) use crate::online::online::session::{
    flag as lich_message_flag, local as lich_message_local, session as lich_message_session,
};
pub(super) use crate::online::online::session::{
    lich_apply_loaded, lich_apply_version, lich_chat_player, lich_edit_queue, lich_enable_object,
    lich_entity_type, lich_erase_object, lich_follow_speed, lich_forget_player, lich_message_graph,
    lich_online_level, lich_receive_chat, lich_route_level, lich_sender, lich_test_log,
    lich_waiting,
};
pub(super) use crate::online::online::{
    online_accept_script_message as accept, online_api_player_peer as target,
    online_coop_revive_request as revive, online_get_object_id as object_id,
    online_get_original_id as original_id, online_get_peer_from_id as get_peer,
    online_get_script_params_from_id as parameters, online_is_active as active,
    online_is_builder as builder, online_perform_level_change_clean_up as clean_up,
    online_queue_script_delivery as queue, online_queue_stop_multiplayer as stop,
    online_receive_avatar_character as avatar, online_receive_build_request as build_request,
    online_receive_build_state as state, online_receive_health_restore as restore,
    online_receive_hit_request as request, online_receive_hit_result as result,
    online_receive_item_drop as drop_item, online_receive_item_hit as hit,
    online_receive_item_launch as launch, online_receive_item_unstick as unstick,
    online_receive_level_chunk as chunk, online_receive_owner_override as owner,
    online_receive_presence as presence, online_send_raw_chat_message as broadcast,
    online_update_movement_object_from_id as refresh,
};
pub(super) use crate::online::online_utility::{
    online_utility_handle_command as command, online_utility_is_command as is_command,
};
pub(super) use crate::online::peer::{
    clock as lich_message_clock, ping as lich_message_ping, pong as lich_message_pong,
};
pub(super) use crate::scripting::scriptparams::remote_params::{
    lich_param_number, lich_param_string,
};
pub(super) use crate::scripting::scriptparams::{
    script_params_as_remove as remove, script_params_rename_parameter_key as rename,
};
pub(super) use crate::services::online_instance as lich_message_online;
pub(super) use crate::sound::threaded_sound_wrapper::{
    threaded_sound_create_handle as handle, threaded_sound_play_group as play_group,
    threaded_sound_set_air_whoosh as whoosh,
};
