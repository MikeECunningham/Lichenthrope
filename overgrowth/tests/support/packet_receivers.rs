// SPDX-License-Identifier: Apache-2.0
//! C++ host operations for the wire comparison executable only.
use crate::Ptr;
unsafe extern "C" {
    #[link_name = "lich_data_queue"]
    pub(super) fn lich_data_queue(session: Ptr, state: u32, data: Ptr, persistent: bool);
    #[link_name = "lich_actor_data"]
    pub(super) fn lich_actor_data(actor: Ptr, state: u32, data: Ptr);
    #[link_name = "lich_cut_queue"]
    pub(super) fn lich_cut_queue(actor: Ptr, packet: Ptr);
    #[link_name = "lich_edit_queue"]
    pub(super) fn lich_edit_queue(online: Ptr) -> Ptr;
    #[link_name = "_ZN8EditSync5QueueEiiRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn enqueue(this: Ptr, origin: i32, from_peer: i32, blob: Ptr);
    #[link_name = "_ZN6Online17ReceiveBuildStateEbRKSt6vectorIiSaIiEEiiib"]
    pub(super) fn state(
        this: Ptr,
        building: bool,
        builders: Ptr,
        saved_ago: i32,
        autosaved_ago: i32,
        unsaved: i32,
        frozen: bool,
    );
    #[link_name = "_ZNK6Online9IsBuilderEi"]
    pub(super) fn builder(this: Ptr, player: i32) -> bool;
    #[link_name = "_ZN6Online15ReceivePresenceEiRK4vec3bRKSt6vectorIiSaIiEE"]
    pub(super) fn presence(this: Ptr, player: i32, camera: Ptr, editing: bool, selection: Ptr);
    #[link_name = "_ZN6Online17ReceiveLevelChunkERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEiiS7_"]
    pub(super) fn chunk(this: Ptr, name: Ptr, part: i32, parts: i32, bytes: Ptr);
    #[link_name = "_ZN6Online19ReceiveBuildRequestEii"]
    pub(super) fn build_request(this: Ptr, player: i32, what: i32);
    #[link_name = "lich_reset_slot"]
    pub(super) fn lich_reset_slot(session: Ptr, id: u32) -> Ptr;
    #[link_name = "lich_spawned_avatar"]
    pub(super) fn lich_spawned_avatar(obj: Ptr) -> bool;
    #[link_name = "lich_exclude_avatar"]
    pub(super) fn lich_exclude_avatar(obj: Ptr);
    #[link_name = "lich_release_avatar"]
    pub(super) fn lich_release_avatar(actor: Ptr);
    #[link_name = "_ZN6Online17ApplyAssignedTeamEi"]
    pub(super) fn apply_team(this: Ptr, avatar: i32);
    #[link_name = "lich_bind_init"]
    pub(super) fn lich_bind_init(table: Ptr);
    #[link_name = "lich_bind_free"]
    pub(super) fn lich_bind_free(table: Ptr);
    #[link_name = "lich_bind_reset"]
    pub(super) fn lich_bind_reset(table: Ptr);
    #[link_name = "lich_bind_assign"]
    pub(super) fn lich_bind_assign(dst: Ptr, src: Ptr);
    #[link_name = "lich_bind_insert"]
    pub(super) fn lich_bind_insert(table: Ptr, name: Ptr, value: u8);
    #[link_name = "lich_bind_each"]
    pub(super) fn lich_bind_each(
        table: Ptr,
        context: Ptr,
        emit: unsafe extern "C" fn(Ptr, Ptr, u8),
    );
    #[link_name = "lich_reset_bindings"]
    pub(super) fn lich_reset_bindings(session: Ptr, table: Ptr, compact: bool);
    #[link_name = "lich_bad_request"]
    pub(super) fn lich_bad_request(net: Ptr, peer: Ptr);
    #[link_name = "lich_send_client"]
    pub(super) fn lich_send_client(online: Ptr);
    #[link_name = "lich_names_local"]
    pub(super) fn lich_names_local(names: Ptr, screens: Ptr, token: Ptr, origin: Ptr);
    #[link_name = "lich_names_init"]
    pub(super) fn lich_names_init(names: Ptr, screens: Ptr);
    #[link_name = "lich_names_free"]
    pub(super) fn lich_names_free(names: Ptr, screens: Ptr);
    #[link_name = "lich_names_view"]
    pub(super) fn lich_names_view(names: Ptr, first: *mut Ptr) -> usize;
    #[link_name = "lich_screens_view"]
    pub(super) fn lich_screens_view(screens: Ptr, first: *mut Ptr) -> usize;
    #[link_name = "lich_names_clear"]
    pub(super) fn lich_names_clear(names: Ptr, screens: Ptr);
    #[link_name = "lich_names_add"]
    pub(super) fn lich_names_add(names: Ptr, data: Ptr, len: usize);
    #[link_name = "lich_screens_add"]
    pub(super) fn lich_screens_add(screens: Ptr, screen: i32);
    #[link_name = "lich_accept_client"]
    pub(super) fn lich_accept_client(session: Ptr, peer: u8, params: Ptr);
    #[link_name = "lich_preload_name"]
    pub(super) fn lich_preload_name(net: Ptr) -> Ptr;
    #[link_name = "lich_preloaded"]
    pub(super) fn lich_preloaded(net: Ptr) -> Ptr;
    #[link_name = "lich_signal_loaded"]
    pub(super) fn lich_signal_loaded(online: Ptr);
    #[link_name = "lich_set_level"]
    pub(super) fn lich_set_level(net: Ptr, level: Ptr, campaign: Ptr);
    #[link_name = "lich_reset_avatars"]
    pub(super) fn lich_reset_avatars(session: Ptr);
    #[link_name = "lich_assigned_file"]
    pub(super) fn lich_assigned_file(net: Ptr, name: Ptr, file: Ptr);
    #[link_name = "lich_catalog_levels"]
    pub(super) fn lich_catalog_levels(
        campaign: Ptr,
        context: Ptr,
        emit: unsafe extern "C" fn(Ptr, Ptr, Ptr),
    );
    #[link_name = "lich_has_map"]
    pub(super) fn lich_has_map(name: Ptr) -> bool;
    #[link_name = "lich_menu_request"]
    pub(super) fn lich_menu_request(command: Ptr);
    #[link_name = "lich_map_error"]
    pub(super) fn lich_map_error(message: Ptr);
    #[link_name = "_ZN6Online20QueueStopMultiplayerEb"]
    pub(super) fn stop(this: Ptr, transport_lost: bool);
    #[link_name = "_ZN6Online25PerformLevelChangeCleanUpEv"]
    pub(super) fn clean_up(this: Ptr);
    #[link_name = "lich_message_online"]
    pub(super) fn lich_message_online() -> Ptr;
    #[link_name = "_ZN6Online17ReceiveHitRequestERK16OnlineMessageRefPN14OnlineMessages10HitRequestEh"]
    pub(super) fn request(this: Ptr, ref_value: Ptr, m: Ptr, from: u8);
    #[link_name = "_ZN6Online16ReceiveHitResultERK16OnlineMessageRefPN14OnlineMessages9HitResultEh"]
    pub(super) fn result(this: Ptr, ref_value: Ptr, m: Ptr, from: u8);
    #[link_name = "_ZN6Online17ReceiveItemLaunchEPN14OnlineMessages10ItemLaunchEh"]
    pub(super) fn launch(this: Ptr, m: Ptr, _from: u8);
    #[link_name = "_ZN6Online14ReceiveItemHitEPN14OnlineMessages7ItemHitE"]
    pub(super) fn hit(this: Ptr, m: Ptr);
    #[link_name = "_ZN6Online22ReceiveAvatarCharacterEiRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEh"]
    pub(super) fn avatar(this: Ptr, character: i32, path: Ptr, from: u8);
    #[link_name = "_ZN6Online15ReceiveItemDropEii"]
    pub(super) fn drop_item(this: Ptr, character: i32, item: i32);
    #[link_name = "_ZN6Online18ReceiveItemUnstickERK16OnlineMessageRefiih"]
    pub(super) fn unstick(this: Ptr, ref_value: Ptr, character: i32, item: i32, from: u8);
    #[link_name = "_ZN6Online20ReceiveOwnerOverrideEijbfhi"]
    pub(super) fn owner(
        this: Ptr,
        cid: i32,
        owner: u32,
        active: bool,
        max_seconds: f32,
        from: u8,
        choke_actor: i32,
    );
    #[link_name = "lich_message_pong"]
    pub(super) fn lich_message_pong(online: Ptr, peer: Ptr, id: u32, sent: f64, now: f64);
    #[link_name = "lich_message_clock"]
    pub(super) fn lich_message_clock(peer: Ptr) -> Ptr;
    #[link_name = "lich_message_ping"]
    pub(super) fn lich_message_ping(peer: Ptr) -> *mut f32;
    #[link_name = "lich_message_session"]
    pub(super) fn lich_message_session(online: Ptr) -> Ptr;
    #[link_name = "lich_message_local"]
    pub(super) fn lich_message_local(session: Ptr) -> *mut u32;
    #[link_name = "lich_message_flag"]
    pub(super) fn lich_message_flag(session: Ptr, flag: u32, value: bool);
    #[link_name = "_ZN6Online13GetPeerFromIDEh"]
    pub(super) fn get_peer(this: Ptr, peer_id: u8) -> Ptr;
    #[link_name = "_Z13OnlineClockMsv"]
    pub(super) fn now_ms() -> f64;
    #[link_name = "_ZN9ClockSync9AddSampleEddd"]
    pub(super) fn add_sample(this: Ptr, sent: f64, remote: f64, arrival: f64);
    #[link_name = "_ZNK9ClockSync3RttEv"]
    pub(super) fn rtt(this: Ptr) -> f64;
    #[link_name = "_ZN6Online19ReceiveLobbyControlEhRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn receive_lobby(this: Ptr, from: u8, payload: Ptr);
    #[link_name = "lich_network_time"]
    pub(super) fn lich_network_time() -> f32;
    #[link_name = "lich_host_started"]
    pub(super) fn lich_host_started(net: Ptr) -> bool;
    #[link_name = "lich_world_id"]
    pub(super) fn lich_world_id(object: Ptr) -> i32;
    #[link_name = "lich_env_matrix"]
    pub(super) fn lich_env_matrix(object: Ptr, out: Ptr);
    #[link_name = "lich_item_matrix"]
    pub(super) fn lich_item_matrix(object: Ptr, out: Ptr);
    #[link_name = "lich_env_queue"]
    pub(super) fn lich_env_queue(object: Ptr, packet: Ptr);
    #[link_name = "lich_item_pose"]
    pub(super) fn lich_item_pose(object: Ptr, time: f32, entries: Ptr);
    #[link_name = "lich_queue_morph"]
    pub(super) fn lich_queue_morph(actor: Ptr, name: Ptr, display: f32, modifier: f32);
    #[link_name = "lich_palette_count"]
    pub(super) fn lich_palette_count(actor: Ptr) -> usize;
    #[link_name = "lich_paint_avatar"]
    pub(super) fn lich_paint_avatar(actor: Ptr, index: usize, color: Ptr);
    #[link_name = "lich_edit_pose"]
    pub(super) fn lich_edit_pose(object: Ptr, position: Ptr, scale: Ptr, orientation: Ptr);
    #[link_name = "lich_env_bounds"]
    pub(super) fn lich_env_bounds(object: Ptr);
    #[link_name = "lich_parent"]
    pub(super) fn lich_parent(object: Ptr) -> Ptr;
    #[link_name = "lich_note_preview"]
    pub(super) fn lich_note_preview(net: Ptr, local_id: i32);
    #[link_name = "lich_create_entity"]
    pub(super) fn lich_create_entity(
        graph: Ptr,
        path: Ptr,
        pos: Ptr,
        host_id: i32,
        stripped: bool,
    ) -> bool;
    #[link_name = "lich_sync_physics"]
    pub(super) fn lich_sync_physics(object: Ptr);
    #[link_name = "_ZN6Online21GetScriptParamsFromIDEi"]
    pub(super) fn parameters(_this: Ptr, id: i32) -> Ptr;
    #[link_name = "_ZN6Online26UpdateMovementObjectFromIDEj"]
    pub(super) fn refresh(_this: Ptr, id: u32);
    #[link_name = "_ZN12ScriptParams8ASRemoveERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn remove(this: Ptr, key_value: Ptr);
    #[link_name = "_ZN12ScriptParams18RenameParameterKeyERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES7_"]
    pub(super) fn rename(this: Ptr, curr_name: Ptr, next_name: Ptr) -> bool;
    #[link_name = "lich_param_string"]
    pub(super) fn lich_param_string(params: Ptr, key: Ptr, text: Ptr, editor: i32, details: Ptr);
    #[link_name = "lich_param_number"]
    pub(super) fn lich_param_number(
        params: Ptr,
        key: Ptr,
        number: i32,
        real: f32,
        is_real: bool,
        editor: i32,
        details: Ptr,
    );
    #[link_name = "_ZNK6Online8IsActiveEv"]
    pub(super) fn active(this: Ptr) -> bool;
    #[link_name = "_ZNK6Online11LocalPeerIDEv"]
    pub(super) fn local(this: Ptr) -> u8;
    #[link_name = "_ZNK6Online13ApiPlayerPeerEi"]
    pub(super) fn target(this: Ptr, player: i32) -> u8;
    #[link_name = "_ZN6Online19AcceptScriptMessageEhRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES7_"]
    pub(super) fn accept(this: Ptr, from: u8, channel: Ptr, text: Ptr) -> bool;
    #[link_name = "_ZN6Online19QueueScriptDeliveryEiRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES7_"]
    pub(super) fn queue(this: Ptr, from: i32, channel: Ptr, text: Ptr);
    #[link_name = "_ZN6Online20ReceiveCampaignScaleEiffffifhth"]
    pub(super) fn receive_scale(
        this: Ptr,
        character: i32,
        vitality: f32,
        damage: f32,
        armor: f32,
        ai: f32,
        armor_regions: i32,
        base: f32,
        throw_ranks: u8,
        drills: u16,
        archetype: u8,
    );
    #[link_name = "_ZN6Online20ReceiveHealthRestoreEibf"]
    pub(super) fn restore(this: Ptr, id: i32, phase: bool, fraction: f32);
    #[link_name = "_ZN6Online17CoopReviveRequestERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn revive(this: Ptr, msg: Ptr);
    #[link_name = "_ZN6Online18SendRawChatMessageERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn broadcast(this: Ptr, raw_chat_entry: Ptr);
    #[link_name = "_ZN13OnlineUtility9IsCommandERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn is_command(message: Ptr) -> bool;
    #[link_name = "_ZN13OnlineUtility13HandleCommandEjRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    pub(super) fn command(_n: u32, message: Ptr);
    #[link_name = "lich_sender"]
    pub(super) fn lich_sender(online: Ptr, peer: u8) -> i32;
    #[link_name = "lich_waiting"]
    pub(super) fn lich_waiting(online: Ptr) -> bool;
    #[link_name = "lich_online_level"]
    pub(super) fn lich_online_level(online: Ptr) -> Ptr;
    #[link_name = "lich_apply_version"]
    pub(super) fn lich_apply_version(session: Ptr, peer: u8, msg: Ptr);
    #[link_name = "lich_apply_loaded"]
    pub(super) fn lich_apply_loaded(session: Ptr, peer: u8, msg: Ptr);
    #[link_name = "lich_send_build"]
    pub(super) fn lich_send_build(online: Ptr, peer: Ptr);
    #[link_name = "lich_forget_player"]
    pub(super) fn lich_forget_player(session: Ptr, id: u32);
    #[link_name = "lich_chat_player"]
    pub(super) fn lich_chat_player(session: Ptr, peer: u8) -> Ptr;
    #[link_name = "lich_receive_chat"]
    pub(super) fn lich_receive_chat(online: Ptr, text: Ptr);
    #[link_name = "lich_send_chat"]
    pub(super) fn lich_send_chat(online: Ptr, line: Ptr);
    #[link_name = "lich_test_log"]
    pub(super) fn lich_test_log(entry: Ptr);
    #[link_name = "lich_message_graph"]
    pub(super) fn lich_message_graph() -> Ptr;
    #[link_name = "lich_entity_type"]
    pub(super) fn lich_entity_type(object: Ptr) -> i32;
    #[link_name = "lich_erase_object"]
    pub(super) fn lich_erase_object(scene: Ptr, object: Ptr);
    #[link_name = "lich_enable_object"]
    pub(super) fn lich_enable_object(object: Ptr, enabled: bool);
    #[link_name = "lich_follow_speed"]
    pub(super) fn lich_follow_speed(scale: f32);
    #[link_name = "lich_route_level"]
    pub(super) fn lich_route_level(
        online: Ptr,
        graph: Ptr,
        data: Ptr,
        count: u64,
        translate: bool,
        prefix: Ptr,
        n: u64,
    );
    #[link_name = "_ZNK6Online13GetOriginalIDEi"]
    pub(super) fn original_id(this: Ptr, clientid: i32) -> i32;
    #[link_name = "_ZNK6Online11GetObjectIDEi"]
    pub(super) fn object_id(this: Ptr, hostid: i32) -> i32;
    #[link_name = "lich_mixer"]
    pub(super) fn lich_mixer() -> Ptr;
    #[link_name = "_ZN13ThreadedSound12CreateHandleEPKc"]
    pub(super) fn handle(_this: Ptr, ident: Ptr) -> u64;
    #[link_name = "_ZN13ThreadedSound9PlayGroupERKmRK18SoundGroupPlayInfo"]
    pub(super) fn play_group(_this: Ptr, handle: Ptr, sgpi: Ptr);
    #[link_name = "_ZN13ThreadedSound12setAirWhooshEff"]
    pub(super) fn whoosh(_this: Ptr, amount: f32, pitch: f32);
    #[link_name = "lich_with_clip"]
    pub(super) fn lich_with_clip(path: Ptr, cue: Ptr, play: unsafe extern "C" fn(Ptr, Ptr));
    #[link_name = "lich_with_group"]
    pub(super) fn lich_with_group(
        path: Ptr,
        pos: Ptr,
        cue: Ptr,
        play: unsafe extern "C" fn(Ptr, Ptr),
    );
    #[link_name = "lich_play_clip"]
    pub(super) fn lich_play_clip(mixer: Ptr, id: u64, info: Ptr);
    #[link_name = "lich_group_voice"]
    pub(super) fn lich_group_voice(actor: Ptr, name: Ptr, delay: f32);
    #[link_name = "lich_material_sound"]
    pub(super) fn lich_material_sound(actor: Ptr, name: Ptr, pos: Ptr, gain: f32);
    #[link_name = "lich_proxy"]
    pub(super) fn lich_proxy(actor: Ptr) -> bool;
    #[link_name = "lich_sound_object"]
    pub(super) fn lich_sound_object(id: i32, item: bool) -> Ptr;
    #[link_name = "_ZN10ItemObject15PlayImpactSoundERK4vec3S2_f"]
    pub(super) fn impact(this: Ptr, pos: Ptr, normal: Ptr, impulse: f32);
}
