//! Online/online from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: online.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::objects::object::OBJECT_ONLINE_TRANSFORM_DIRTY;

#[rustfmt::skip]
#[path = "bindings/online.rs"]
mod ffi;
const STAND_HEIGHT: f32 = 0.75;
#[path = "online_lifetime.rs"]
pub(crate) mod lifetime;
#[path = "screening.rs"]
pub mod screening;
#[path = "session_storage.rs"]
pub(crate) mod session_storage;
pub(crate) unsafe fn spectate_name(output: Ptr, this: Ptr) {
    unsafe {
        crate::text::copy(output, this.add(ONLINE_SPECTATE_NAME));
    }
}
pub(crate) unsafe fn refresh_default_factions(this: Ptr) {
    unsafe {
        let name = std::pin::pin!(crate::Storage::<32>::new(Some(crate::text::destroy)));
        crate::online::campaign_factions::online_refresh_campaign_factions(
            this,
            name.create(|p| crate::text::empty(p)),
            false,
        );
    }
}
pub(crate) unsafe fn establish_default_screens(this: Ptr, peer: u8, names: Ptr) -> bool {
    let mut screens = [0_usize; 3];
    unsafe {
        crate::online::lobby::online_establish_peer_players(
            this,
            peer,
            names,
            screens.as_mut_ptr().cast(),
        )
    }
}
use super::message::delivery;
#[path = "remote_input.rs"]
mod remote_input;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};
#[path = "admission.rs"]
pub(crate) mod admission;
#[path = "batch.rs"]
mod batch;
#[path = "binding_table.rs"]
pub(crate) mod binding_table;
#[path = "capture.rs"]
mod capture;
#[path = "data_queue.rs"]
pub(crate) mod data_queue;
#[path = "object_updates.rs"]
pub(crate) mod object_updates;
#[path = "receive.rs"]
mod receive;
#[path = "send.rs"]
mod send;
#[path = "session.rs"]
pub(crate) mod session;

const ONLINE_MESSAGE_REF_MESSAGE_ID: usize = 0;
pub(super) const ONLINE_NET: usize = 2744;
pub(super) const PEER_CONN_ID: usize = 1;
const ONLINE_TO_OBJECT_ID: usize = 3904;
const ONLINE_TO_COMMON_ID: usize = 3960;
const PAIR_SECOND: usize = 4;
const ONLINE_COOP_CUTSCENE_PLAYERS: usize = 6072;
const ONLINE_COOP_HIDDEN: usize = 6048;
pub(super) const PLAYER_STATE_OBJECT_ID: usize = 56;
const CHECKPOINT_PLAYER_ID: usize = 0;
const CHECKPOINT_PLAYER_POSITION: usize = 4;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const CHECKPOINT_PLAYER_FACING: usize = 16;
const CHECKPOINT_PLAYER_SCALE: usize = 28;
const CHECKPOINT_PLAYER_MAIN_TEAM: usize = 32;
pub(super) const PLAYER_STATE_PLAYER_ID: usize = 0;
const CHECKPOINT_PLAYER_BOT: usize = 33;
pub(super) const PLAYER_STATE_IS_BOT: usize = 21;
const CHECKPOINT_PLAYER_AVATAR: usize = 34;
const CHECKPOINT_PLAYER_AWAKE: usize = 35;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const ONLINE_COOP_CUTSCENE: usize = 6041;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const OBJECT_ENABLED: usize = 45;
const CHECKPOINT_BODY_ID: usize = 0;
const CHECKPOINT_BODY_POSITION: usize = 4;
const CHECKPOINT_BODY_SCALE: usize = 16;
const CHECKPOINT_SCENE_ONLINE: usize = 0;
const CHECKPOINT_SCENE_GRAPH: usize = 8;
const CHECKPOINT_SCENE_SAFE: usize = 16;
const CHECKPOINT_SCENE_BLOCKED: usize = 24;
const CHECKPOINT_PLACEMENT_MEMBER: usize = 0;
const CHECKPOINT_PLACEMENT_POSITION: usize = 8;
const CHECKPOINT_PLACEMENT_FACING: usize = 20;
const CHECKPOINT_PLACEMENT_ANCHOR: usize = 4;
const ONLINE_PROGRESSION_EQUIPMENT: usize = 5928;
const ONLINE_COOP_RESTART_AVATAR: usize = 5960;
const ONLINE_CAMPAIGN_MAIN_AVATAR_ID: usize = 6584;
const ONLINE_HELD_HITS: usize = 6448;
const ONLINE_PENDING_REVIVES: usize = 6376;
const ONLINE_PENDING_AVATAR_CHARACTERS: usize = 6480;
const ONLINE_PENDING_UNSTICKS: usize = 5768;
const ONLINE_PENDING_DROP_ORDERS: usize = 5744;
const ONLINE_PENDING_ITEM_LAUNCHES: usize = 5704;
const ONLINE_OWNER_OVERRIDES: usize = 2440;
const ONLINE_HANDED_BACK_MS: usize = 2496;
const ONLINE_STREAM_LATEST: usize = 2208;
const ONLINE_STREAM_SENT: usize = 2264;
const ONLINE_STREAM_OWNED: usize = 2312;
const ONLINE_STREAM_NEXT_CAPTURE_MS: usize = 2368;
const ONLINE_ITEM_STREAM_SENT: usize = 5584;
const ONLINE_PENDING_HIT_REQUESTS: usize = 5648;
const ONLINE_LAST_SAFE_GROUND: usize = 6184;
const ONLINE_COOP_LOST_SINCE_MS: usize = 6032;
const ONLINE_CLIENT_PLAYER_KEY_STATES: usize = 4216;
const ONLINE_OWN_CHARACTER_APPLIED: usize = 6504;
pub(super) const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_INPUTS: usize = 504;
const ONLINE_SESSION_FREE_AVATARS: usize = 792;
const ONLINE_SESSION_TAKEN_AVATARS: usize = 816;
pub(super) const ONLINE_SESSION_PLAYER_STATES: usize = 448;
pub(super) const PAIR_SECOND_2: usize = 8;
const ONLINE_LOADING: usize = 4036;
const ONLINE_LOBBY_WAITING: usize = 6576;
const OBJECT_ONLINE_LOCAL: usize = 229;
const ONLINE_MODE_TEAMS: usize = 6760;
const ONLINE_CAMPAIGN_ID: usize = 2696;
const ONLINE_LOBBY_START_PENDING: usize = 6588;
const ONLINE_LEVEL_NAME: usize = 2624;
const ONLINE_REMOTE_CUTSCENE_ACTIVE: usize = 6040;
const ONLINE_SESSION_OUTGOING_MESSAGES_LOCK: usize = 560;
const ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES: usize = 624;
const ONLINE_MESSAGE_BASE_CAT: usize = 4;
const ONLINE_SESSION_CONNECTED_PEERS_LOCK: usize = 168;
const ONLINE_SESSION_CLIENT_CONNECTION_MANAGER: usize = 232;
const ONLINE_COMPRESSION_LEVEL: usize = 0;
const ONLINE_ATTACH_AVATAR_CAMERA: usize = 4016;
const ONLINE_INITIAL_TS: usize = 4024;
const ONLINE_NEXT_AVAILABLE_STATE_ID: usize = 4032;
const ONLINE_NEXT_FREE_PEER_ID: usize = 4037;
const ONLINE_MODE: usize = 4017;
const LABELED_COLOR_COLOR: usize = 32;
const LABELED_COLOR_CHANNEL: usize = 44;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH: usize = 4120;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const LABELED_COLOR_LABEL: usize = 0;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
pub(super) const PLAYER_STATE_PLAYERNAME: usize = 24;
const ONLINE_LOBBY_MODE: usize = 6824;
const ONLINE_LOBBY_CAMPAIGN: usize = 6856;
pub(super) const PLAYER_STATE_CONNECTED: usize = 20;
pub(super) const PAIR_FIRST_2: usize = 0;
const ONLINE_NO_DATA_INTERPSTEP_OVERRIDE: usize = 4104;
const PLAYER_STATE_SCREEN: usize = 16;
const ONLINE_SESSION_HOST_SUPPORTS_COMPACT_CAMERA: usize = 992;
pub(super) const PLAYER_STATE_TEAM: usize = 12;
pub(super) const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const ONLINE_SESSION_BINDING_ID_MAP: usize = 896;
const PAIR_FIRST_4: usize = 0;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const PAIR_SECOND_6: usize = 32;
const KEY_STATE_DEPTH: usize = 8;
const KEY_STATE_DEPTH_COUNT: usize = 4;
const KEY_STATE_COUNT: usize = 0;
const PAIR_SECOND_7: usize = 32;
const ONLINE_SENT_ROLE: usize = 4272;
const ONLINE_LAST_ROLE_MESSAGE_MS: usize = 4264;
const ONLINE_SESSION_LAST_PING_TIME: usize = 996;
const ONLINE_SESSION_PING_COUNTER: usize = 1000;
const ONLINE_SESSION_LAST_PING_ID: usize = 1004;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ONLINE_LAST_LINK_LOG_MS: usize = 6472;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_8: usize = 8;
const PAIR_FIRST_6: usize = 0;
const PAIR_SECOND_9: usize = 4;
const ONLINE_SESSION_CONNECTED_PEERS: usize = 208;
const ONLINE_SESSION_HOST_SESSION_FLAGS: usize = 840;
const PEER_HOST_SESSION_FLAGS: usize = 16;
const PAIR_FIRST_7: usize = 0;
const PAIR_SECOND_10: usize = 4;
use crate::objects::riggedobject::morph_packets;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const ONLINE_PRELOADED_LEVEL: usize = 2656;
const ONLINE_PRELOAD_LOADED: usize = 2688;
const ONLINE_LOCAL_ONLY_SESSION: usize = 6579;

unsafe fn lobby_mode<'a>(online: Ptr) -> &'a [u8] {
    unsafe { crate::text::bytes(online.add(ONLINE_LOBBY_MODE)) }
}
pub(crate) unsafe extern "C" fn online_is_survival_mode(online: Ptr) -> bool {
    unsafe { lobby_mode(online) == b"survival" }
}
pub(crate) unsafe extern "C" fn online_is_ctf(online: Ptr) -> bool {
    unsafe { lobby_mode(online) == b"ctf" }
}
pub(crate) unsafe extern "C" fn online_is_deathmatch(online: Ptr) -> bool {
    matches!(
        unsafe { lobby_mode(online) },
        b"deathmatch" | b"team_deathmatch"
    )
}
pub(crate) unsafe extern "C" fn online_is_local_only_session(online: Ptr) -> bool {
    unsafe { *online.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() && online_is_hosting(online) }
}
const ONLINE_CAMPAIGN_MAIN_PLAYER_ID: usize = 6580;
const ONLINE_SESSION_INCOMING_MESSAGES: usize = 688;
const ONLINE_SESSION_OUTGOING_MESSAGES: usize = 600;
const ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES: usize = 8;
const ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES: usize = 88;
const ANGEL_SCRIPT_UPDATE_STATE: usize = 0;
const ANGEL_SCRIPT_UPDATE_DATA: usize = 8;
const ONLINE_SESSION_STATE_PACKAGES_LOCK: usize = 288;
const ONLINE_SESSION_STATE_PACKAGES: usize = 328;
const ONLINE_STATES: usize = 3848;
const ONLINE_TICK_PERIOD: usize = 4040;
pub(super) const ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST: usize = 6599;
const ONLINE_LOCAL_LOBBY_PROFILES: usize = 6552;
const LOCAL_LOBBY_PROFILE_NAME: usize = 0;
const ONLINE_LOBBY_SLOTS: usize = 6936;
const ONLINE_LOBBY_AI_STYLE: usize = 6592;
const ONLINE_LOBBY_AUTO_ADMISSION: usize = 6984;
const ONLINE_LOBBY_ALLOW_LATECOMERS: usize = 6985;
const ONLINE_LOBBY_HONOUR_MODE: usize = 6596;
const ONLINE_SESSION_LOCAL_PLAYER_ID: usize = 0;
const ONLINE_NEXT_LOCAL_PLAYER_ID: usize = 6928;
const ENGINE_MENU_PAUSED: usize = 81;
const ONLINE_LISTEN_SOCKETS: usize = 4048;
const ONLINE_SINGLE_PLAYER_RUN: usize = 6578;
pub(super) const PEER_PEER_ID: usize = 0;
const ONLINE_DIRECT_ADDRESS: usize = 6272;
const ONLINE_DIRECT_ALTERNATIVE: usize = 6328;
const ONLINE_RETRY_DIRECT: usize = 6329;
const ONLINE_REMOTE_LOBBY_SAVE_SLOT: usize = 6924;
const ONLINE_NET_SIM_QUEUE: usize = 6992;
const ONLINE_HAS_PENDING_CONNECTION: usize = 6249;
const ONLINE_PENDING_CONNECTION: usize = 6248;
const ONLINE_P2P_SOCKETS_ACTIVE: usize = 4044;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const PAIR_SECOND_11: usize = 8;
const OWNER_OVERRIDE_ENTRY_OWNER: usize = 0;
pub(super) const PLAYER_STATE_PEER_ID: usize = 4;
const ONLINE_BUILD_SESSION: usize = 4808;
const MOVEMENT_OBJECT_NETWORK_PROXY: usize = 1584;
const ONLINE_TEST_NAN_STREAM_UNTIL_MS: usize = 2112;
const ONLINE_SNAPSHOT_IDLE_SKIPS: usize = 2200;
const FRAME_VITALS: usize = 108;
const ONLINE_SNAPSHOT_POSITIONS_SENT: usize = 2560;
const ONLINE_SNAPSHOT_BONES_CAPTURED: usize = 2552;
const PAIR_SECOND_13: usize = 8;
const PLAYER_STATE_CAMERA_ID: usize = 68;
const ONLINE_SNAPSHOT_BYTES_OUT: usize = 2392;
const ONLINE_SNAPSHOT_RECORDS_OUT: usize = 2376;
const RIGGED_OBJECT_NETWORK_SKELETON_ID: usize = 2388;
const MOVEMENT_OBJECT_NET_SLOTS_SRC_MS: usize = 2164;
const ONLINE_SNAPSHOT_OTHER_SKELETON: usize = 2128;
const ONLINE_SNAPSHOT_NON_FINITE: usize = 2120;
const MOVEMENT_OBJECT_NET_BUFFER: usize = 1592;
const ONLINE_SNAPSHOT_RECORDS_IN: usize = 2384;
const ONLINE_BUILDERS: usize = 4488;
const ONLINE_BUILD_STATE_DIRTY: usize = 4512;
const ONLINE_MENU_PAUSERS: usize = 4432;
const ONLINE_TIME_FROZEN: usize = 4480;
const ONLINE_REBASELINE_AT_MS: usize = 4744;
const LEVEL_NAV_MESH_PARAMETERS: usize = 52;
const NAV_MESH_PARAMETERS_GENERATE: usize = 0;
const ONLINE_EDIT_SYNC: usize = 5008;
const EDIT_SYNC_BATCHES_SENT: usize = 8;
const EDIT_SYNC_BATCHES_APPLIED: usize = 12;
const ONLINE_NAV_MARK: usize = 4708;
const ONLINE_LAST_HINT_MS: usize = 4816;
const ONLINE_BUILD_STATE_SEEN: usize = 4809;
const ONLINE_GUEST_SAVED_AGO: usize = 4632;
const ONLINE_GUEST_AUTOSAVED_AGO: usize = 4636;
const ONLINE_GUEST_UNSAVED: usize = 4640;
const ONLINE_GUEST_SAVE_STATE_MS: usize = 4648;
const ONLINE_PRESENCE: usize = 5432;
const PRESENCE_CAMERA: usize = 0;
const PRESENCE_EDITING: usize = 12;
const PRESENCE_SELECTION: usize = 16;
const PRESENCE_MS: usize = 40;
const ONLINE_CLAIMS: usize = 5480;
const PAIR_FIRST_9: usize = 0;
const PAIR_SECOND_14: usize = 8;
const OBJECT_BOX: usize = 64;
const BOX_CENTER: usize = 0;
const BOX_DIMS: usize = 12;
const ONLINE_EDIT_CAUGHT_UP: usize = 4544;
const ONLINE_EDITOR_WAS_OPEN: usize = 4536;
const ONLINE_EVERYONE_BUILDS: usize = 5530;
const ONLINE_AUTO_BUILDERS: usize = 4760;
const ONLINE_RECEIVED_LEVELS: usize = 4880;
const ONLINE_INCOMING_PARTS: usize = 4856;
const ONLINE_REFL_MARK: usize = 4704;
const ONLINE_REFL_EDIT_MS: usize = 4712;
const ONLINE_REFL_PENDING: usize = 4720;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const REFLECTION_CAPTURE_OBJECT_DIRTY: usize = 648;
const ONLINE_REFL_REFRESHES: usize = 5544;
const ONLINE_REFL_LAST_COUNT: usize = 5548;
const MAP_EDITOR_STATE: usize = 0;
const ONLINE_LAST_EDIT_SCAN_MS: usize = 4528;
const ONLINE_LAST_PRESENCE_MS: usize = 4592;
const ONLINE_PRESENCE_SENT_EDITING: usize = 4612;
const OBJECT_PARENT: usize = 240;
const PAIR_FIRST_10: usize = 0;
const ONLINE_BUILD_ON_LOAD: usize = 4752;
const PAIR_SECOND_15: usize = 8;
const ONLINE_LAST_BUILD_STATE_MS: usize = 4520;
const ONLINE_SAVE_REQUEST_FROM: usize = 4724;
const ONLINE_BUILDERS_MAY_SAVE: usize = 5529;
const ONLINE_SAVE_REQUEST_TOLD: usize = 4728;
const ONLINE_AUTOSAVE_MARK: usize = 4608;
const ONLINE_LAST_AUTOSAVE_MS: usize = 4600;
const ONLINE_AUTOSAVED_MS: usize = 4624;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const ONLINE_SAVED_MS: usize = 4616;
const ONLINE_EDIT_TALLIES: usize = 4656;
const ONLINE_NAV_CURRENT_UNSAVED: usize = 4721;
const EDIT_TALLY_FIRST_MS: usize = 152;
const EDIT_TALLY_LAST_MS: usize = 160;
const ENTRY_KIND: usize = 0;
const EDIT_TALLY_PLACED: usize = 0;
const ENTRY_ID: usize = 4;
const EDIT_TALLY_REMOVED: usize = 96;
const EDIT_TALLY_CHANGED: usize = 48;
const EDIT_TALLY_SKY: usize = 144;
const EDIT_TALLY_PARAMS: usize = 145;
const PAIR_SECOND_16: usize = 8;
const ONLINE_EDIT_CHAT: usize = 5528;
const PAIR_FIRST_11: usize = 0;
const ONLINE_LAST_SAVE_REQUEST_MS: usize = 4736;
const ONLINE_NAV_BUILD_MS: usize = 5552;
const ONLINE_NAV_BUILDS: usize = 5540;
const ONLINE_LEVEL_FILE_BROADCAST: usize = 4928;
const ONLINE_LEVEL_FILE_BROADCAST_TO: usize = 4960;
const PATH_SOURCE: usize = 4100;
const ONLINE_LEVEL_FILES_SENT: usize = 5532;
const ONLINE_INCOMING_LEVEL: usize = 4824;
const ONLINE_LEVEL_FILES_RECEIVED: usize = 5536;
const PAIR_SECOND_17: usize = 32;
const ONLINE_SCRIPT_API_OUTGOING: usize = 4280;
const SCRIPT_API_OUTGOING_TO: usize = 0;
const SCRIPT_API_OUTGOING_CHANNEL: usize = 8;
const SCRIPT_API_OUTGOING_TEXT: usize = 40;
const ONLINE_SCRIPT_API_RATE: usize = 4376;
const PAIR_FIRST_12: usize = 0;
const PAIR_SECOND_18: usize = 8;
const ONLINE_SCRIPT_API_DROPPED: usize = 4424;
const ONLINE_SCRIPT_API_DELIVERIES: usize = 4304;
const SCRIPT_API_DELIVERY_FROM: usize = 0;
const SCRIPT_API_DELIVERY_CHANNEL: usize = 8;
const SCRIPT_API_DELIVERY_TEXT: usize = 40;
const SCRIPT_MESSAGE_TO: usize = 8;
const ONLINE_SCRIPT_API_PLAYERS: usize = 4328;
const PAIR_FIRST_13: usize = 0;
const PAIR_SECOND_19: usize = 8;
const HIT_REQUEST_SRC_MS: usize = 116;
const HIT_REQUEST_ATTACKER: usize = 8;
const HIT_REQUEST_TARGET: usize = 12;
const ONLINE_HITS_REQUESTED: usize = 2400;
const HIT_REQUEST_TYPE: usize = 16;
const HIT_REQUEST_ATTACK_PATH: usize = 48;
const HIT_REQUEST_DIR: usize = 80;
const HIT_REQUEST_POS: usize = 92;
const HIT_REQUEST_DAMAGE_MULT: usize = 104;
const HIT_REQUEST_KNOCKBACK_MULT: usize = 108;
const HELD_HIT_REF: usize = 0;
const HELD_HIT_FROM: usize = 4;
const HELD_HIT_RESOLVE_AT_MS: usize = 8;
const CONNECTION_STATUS_MS_PING: usize = 0;
const CONNECTION_STATUS_CONNECTION_QUALITY_LOCAL: usize = 4;
const CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE: usize = 8;
const CONNECTION_STATUS_OUT_BYTES_PER_SEC: usize = 16;
const CONNECTION_STATUS_IN_BYTES_PER_SEC: usize = 24;
const CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND: usize = 28;
const CONNECTION_STATUS_PENDING_RELIABLE: usize = 36;
const CONNECTION_STATUS_PENDING_UNRELIABLE: usize = 32;
const CONNECTION_STATUS_SENT_UNACKED_RELIABLE: usize = 40;
const CONNECTION_STATUS_USEC_QUEUE_TIME: usize = 48;
const HIT_REQUEST_MAX_RANGE: usize = 112;
const ONLINE_HITS_OUT_OF_RANGE: usize = 2416;
const ONLINE_OWNED_SCRIPT_DEPTH: usize = 6436;
const ONLINE_HITS_RESOLVED: usize = 2408;
const HIT_RESULT_TYPE: usize = 16;
const HIT_RESULT_ATTACKER: usize = 8;
const HIT_RESULT_TARGET: usize = 12;
const PAIR_SECOND_20: usize = 40;
const HIT_RESULT_REQUEST_MS: usize = 52;
const ONLINE_STALE_HIT_RESULTS: usize = 5696;
const ONLINE_HIT_RESULTS: usize = 2424;
const HIT_RESULT_RESULT: usize = 48;
const OWNER_OVERRIDE_CHOKE_ACTOR: usize = 24;
const MOVEMENT_OBJECT_VELOCITY: usize = 1504;
const RIGGED_OBJECT_SKELETON: usize = 2744;
const SKELETON_PHYSICS_BONES: usize = 112;
const PHYSICS_BONE_BULLET_OBJECT: usize = 8;
const BULLET_OBJECT_TRANSFORM: usize = 0;
const PAIR_SECOND_21: usize = 8;
const OWNER_OVERRIDE_ENTRY_SINCE_MS: usize = 8;
const OWNER_OVERRIDE_ENTRY_MAX_MS: usize = 16;
const ONLINE_TAKEOVERS: usize = 2432;
const PAIR_FIRST_14: usize = 0;
const OWNER_OVERRIDE_ENTRY_SETTLED_MS: usize = 24;
const ITEM_LAUNCH_ITEM: usize = 8;
const ITEM_OBJECT_LAST_HELD_CHAR_ID: usize = 656;
const ITEM_LAUNCH_THROWER: usize = 12;
const ITEM_LAUNCH_POSITION: usize = 16;
const ITEM_LAUNCH_ROTATION_X: usize = 28;
const ITEM_LAUNCH_ROTATION_Y: usize = 40;
const ITEM_LAUNCH_LINEAR_VELOCITY: usize = 52;
const ITEM_LAUNCH_ANGULAR_VELOCITY: usize = 64;
const ITEM_LAUNCH_STRAIGHT: usize = 76;
const ONLINE_ITEM_LAUNCHES: usize = 5728;
const ITEM_OBJECT_NET_RELEASED_MS: usize = 648;
const ITEM_HIT_CHARACTER: usize = 8;
const ITEM_HIT_ITEM: usize = 12;
const ITEM_HIT_POINT: usize = 16;
const ITEM_HIT_MATERIAL: usize = 32;
const ITEM_HIT_TYPE: usize = 64;
const ITEM_HIT_VELOCITY: usize = 68;
const ITEM_HIT_STICK_START: usize = 80;
const ITEM_HIT_STICK_END: usize = 92;
const ITEM_HIT_STICK_POS: usize = 104;
const ITEM_HIT_STICK_X: usize = 116;
const ITEM_HIT_STICK_Y: usize = 128;
const RIGGED_OBJECT_STUCK_ITEMS: usize = 2536;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const ATTACHED_ITEM_BONE_ID: usize = 152;
const ITEM_HIT_BONE: usize = 140;
const ITEM_HIT_REL_POS: usize = 144;
const ATTACHED_ITEM_REL_MAT: usize = 156;
const ITEM_HIT_REL_X: usize = 156;
const ITEM_HIT_REL_Y: usize = 168;
const ONLINE_ITEM_HITS: usize = 5736;
const ONLINE_APPLYING_UNSTICK: usize = 5792;
const ONLINE_SESSION_CHAT_MESSAGES_LOCK: usize = 384;
const ONLINE_SESSION_CHAT_MESSAGES: usize = 424;
const CHAT_MESSAGE_TIME: usize = 0;
const CHAT_MESSAGE_MESSAGE: usize = 8;
const ONLINE_CHAT_LOG: usize = 5560;
const PEER_M_INFO: usize = 4;
const CONNECTION_TO_BE_CLOSED_CONN_ID: usize = 0;
const CONNECTION_TO_BE_CLOSED_REASON: usize = 4;
const ONLINE_CLOSE_QUEUE_LOCK: usize = 2160;
const ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED: usize = 712;
const MOVEMENT_OBJECT_REMOTE: usize = 793;
const PLAYER_STATE_CONTROLLER_ID: usize = 64;
const PLAYER_INPUT_ENABLED: usize = 0;
const ONLINE_SESSION_INCOMING_MESSAGES_LOCK: usize = 648;
const INCOMING_MESSAGE_MESSAGE: usize = 4;
const ONLINE_NET_REFUSED: usize = 2144;
const INCOMING_MESSAGE_FROM: usize = 0;
const ONLINE_SOUNDS_FROM_CLIENTS: usize = 6440;
const PAIR_FIRST_15: usize = 0;
const PAIR_SECOND_22: usize = 8;
const ONLINE_SESSION_BINDING_NAME_MAP: usize = 944;
const PAIR_SECOND_23: usize = 8;
const ONLINE_OWN_STATE_MISSING_LOGGED: usize = 4273;
const ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE: usize = 5793;
const ONLINE_COOP_RESTART_PEER: usize = 5964;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const RAY_RESULT_CALLBACK_M_FLAGS: usize = 32;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL: usize = 36;
const ONLINE_LAST_SAFE_GROUND_MS: usize = 6240;
const ONLINE_LAST_SAFE_LEVEL: usize = 6336;
const PAIR_SECOND_25: usize = 4;
const ONLINE_COOP_CAMPAIGN_FOR: usize = 6400;
const ONLINE_COOP_CAMPAIGN: usize = 6432;
const MOD_INSTANCE_CAMPAIGNS: usize = 9064;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_MAIN_SCRIPT: usize = 644;
const PENDING_REVIVE_ID: usize = 0;
const MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS: usize = 2104;
const PENDING_REVIVE_QUEUED_MS: usize = 32;
const PENDING_REVIVE_COURSE_ANCHOR: usize = 40;
const PENDING_REVIVE_POS: usize = 4;
const PENDING_REVIVE_FACING: usize = 16;
const PENDING_REVIVE_VITALS: usize = 44;
const SAVED_VITALS_KNOCKED_OUT: usize = 0;
const SAVED_VITALS_TEMP_HEALTH: usize = 4;
const SAVED_VITALS_BLOOD_HEALTH: usize = 8;
const SAVED_VITALS_PERMANENT_HEALTH: usize = 12;
const ONLINE_COOP_ALL_DOWN_MS: usize = 6368;
const PAIR_FIRST_17: usize = 0;
const PAIR_SECOND_26: usize = 4;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const CUTSCENE_PLAYER_STATE_VISIBLE: usize = 0;
const CUTSCENE_PLAYER_STATE_POSITION: usize = 4;
const CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL: usize = 1;
const CUTSCENE_PLAYER_STATE_HOLD: usize = 2;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const CUTSCENE_PLAYER_STATE_DIALOGUE_POSITION: usize = 16;
const CUTSCENE_PLAYER_STATE_DIALOGUE_ROTATION: usize = 28;
const CUTSCENE_PLAYER_STATE_BONES: usize = 32;
const PAIR_FIRST_18: usize = 0;
const PAIR_SECOND_27: usize = 8;
const RIGGED_OBJECT_ANIMATED: usize = 5896;
const PAIR_SECOND_28: usize = 4;
const PAIR_FIRST_19: usize = 0;
const ONLINE_SPECTATE_TARGET: usize = 6120;
const ONLINE_SPECTATE_NAME: usize = 6128;
const ONLINE_SPECTATE_PREVIOUS: usize = 6161;
const ONLINE_SPECTATE_NEXT: usize = 6160;
const ONLINE_SPECTATE_CENTER: usize = 6164;
const ONLINE_SPECTATE_DISTANCE: usize = 6176;
const MOVEMENT_OBJECT_NET_RESTORE_PHASE: usize = 2056;
const MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS: usize = 2112;
const ONLINE_LAST_UPDATE_WALL_TICKS: usize = 4108;
const ONLINE_LAST_QUARTER_UPDATE_WALL_TICKS: usize = 4112;
const ONLINE_TRACK_SAMPLES: usize = 2568;
const PAIR_FIRST_20: usize = 0;
const PAIR_SECOND_29: usize = 8;
const TRACK_SAMPLE_CLOCK_MS: usize = 0;
const TRACK_SAMPLE_RENDER_SRC_MS: usize = 8;
const TRACK_SAMPLE_POSITION: usize = 16;
const TRACK_SAMPLE_BONES: usize = 28;
const PAIR_FIRST_21: usize = 0;
const MAT4_ENTRIES: usize = 0;
const PAIR_SECOND_30: usize = 8;
const ITEM_STREAM_STATE_TRANSFORM: usize = 0;
const ITEM_STREAM_STATE_SENT_MS: usize = 64;
const ONLINE_ITEM_UPDATES_SENT: usize = 5632;
const ONLINE_ITEM_UPDATES_IDLE_SKIPPED: usize = 5640;
const ONLINE_SESSION_BINDING_ID_MAP_COUNTER: usize = 888;
const ONLINE_NET_MSGS_OUT: usize = 24;
const ONLINE_COMPRESSED_SERIALIZATION_BUFFER: usize = 3816;
const ONLINE_NET_SIM_LATENCY_MS: usize = 48;
const ONLINE_NET_SIM_CONN_LATENCY_MS: usize = 60;
const ONLINE_NET_SIM_JITTER_MS: usize = 52;
const ONLINE_NET_SIM_CONN_JITTER_MS: usize = 1084;
const ONLINE_NET_SIM_LOSS: usize = 56;
const ONLINE_NET_BYTES_OUT: usize = 8;
const ONLINE_NET_SIM_DROPPED: usize = 40;
const DELAYED_SEND_CONN_ID: usize = 0;
const DELAYED_SEND_LANE: usize = 48;
const DELAYED_SEND_RELEASE_MS: usize = 40;
const DELAYED_SEND_DATA: usize = 8;
const DELAYED_SEND_RELIABLE: usize = 32;
const PEER_SHOULD_SEND_STATE_MESSAGES: usize = 64;
const PAIR_FIRST_22: usize = 0;
const PAIR_SECOND_31: usize = 8;
const ONLINE_NET_BYTES_IN: usize = 16;
const ONLINE_NET_MSGS_IN: usize = 32;
const ONLINE_NET_MALFORMED: usize = 2136;
const MOVEMENT_OBJECT: u32 = 21u32;
const INFO: u32 = 4u32;
const ENV_OBJECT: u32 = 20u32;
const ITEM_OBJECT: u32 = 32u32;
const LEVEL_PERSISTENT: i32 = 2i32;
const CLIENT: u8 = 2u8;
const WARNING: u32 = 8u32;
const EDF_TRANSLATION: u32 = 2u32;
const EDF_IS_PLAYER: u32 = 20u32;
const K_ANY_PATH: u32 = 31u32;
const FATAL: u32 = 32u32;
const HOST: u8 = 1u8;
const AWAITING_SHUTDOWN: u8 = 4u8;
const ERROR: u32 = 16u32;
const MODE: i32 = 1i32;
const ALLOWSEDITOR: i32 = 1i32;
const K_DATA_PATHS: u32 = 1u32;
const CLEAN_UP: u8 = 3u8;
const HOST_STOPPED_HOSTING: i32 = 2004i32;
const DISCONNECTED: i32 = 1001i32;
const K_ENGINE_SCRIPTABLE_UI_STATE: u32 = 3u32;
const NO_MULTIPLAYER: u8 = 0u8;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const DELETE_ON_UPDATE: u32 = 1u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const K_IDLE: u32 = 1u32;
const K_IN_GAME: u32 = 0u32;
const DD_NO_FLAG: u32 = 0u32;
const K_NEW: u8 = 2u8;
const K_RESTORE: u8 = 6u8;
const K_CHANGED: u8 = 1u8;
const K_REMOVED: u8 = 3u8;
const K_SKY: u8 = 4u8;
const K_LEVEL_PARAMS: u8 = 5u8;
const K_SAVE_IN_PLACE: u32 = 0u32;
const K_WRITE_DIR: u32 = 2u32;
const K_ABS_PATH: u32 = 8u32;
const REACH: i32 = 1i32;
const MISS: i32 = 0i32;
const CHECK_SIGHT: i32 = 2i32;
const ALLOWED: i32 = 1i32;
const LOBBY_FULL: i32 = 2001i32;
const TRANSIENT: i32 = 0i32;
const FLOAT: u32 = 1u32;
const INT: u32 = 2u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const K_F_KEEP_UNFLIPPED_NORMAL: u32 = 2u32;
const CONNECTED: i32 = 5i32;

// OnlineMessageRef::OnlineMessageRef
pub(crate) unsafe extern "C" fn initialize_online_message_ref_online_message_ref(this: Ptr) {
    unsafe {
        *this.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>() = u32::MAX;
    }
}

// OnlineMessageRef::OnlineMessageRef
pub(crate) unsafe extern "C" fn initialize_online_message_ref_online_message_ref_3(
    this: Ptr,
    rhs: Ptr,
) {
    unsafe {
        // Debug the fact that this RHS is corrupt sometimes when loading in debug.
        *this.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>() =
            *rhs.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>();
        ffi::online_message_handler_template_acquire(
            ffi::global_message_handler(),
            *this.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>(),
        );
    }
}

// OnlineMessageRef::~OnlineMessageRef
pub(crate) unsafe extern "C" fn destroy_online_message_ref_online_message_ref(this: Ptr) {
    unsafe {
        if ffi::online_message_ref_is_valid(this) {
            ffi::online_message_handler_template_release(
                *this.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>(),
            );
        }
    }
}

// OnlineMessageRef::operator=
pub(crate) unsafe extern "C" fn online_message_ref_assign(this: Ptr, rhs: Ptr) -> Ptr {
    unsafe { ffi::global_message_handler().replace(this, rhs) }
}

// OnlineMessageRef::GetData
pub(crate) unsafe extern "C" fn online_message_ref_get_data(this: Ptr) -> Ptr {
    unsafe {
        ffi::online_message_handler_template_get_message_data(ffi::global_message_handler(), this)
    }
}

// OnlineMessageRef::IsValid
pub(crate) unsafe extern "C" fn online_message_ref_is_valid(this: Ptr) -> bool {
    unsafe { *this.add(ONLINE_MESSAGE_REF_MESSAGE_ID).cast::<u32>() != u32::MAX }
}

/// Collect each transport link once, even when it owns multiple split screens.
/// Only copy connection IDs under the peer lock, then query the transport.
pub(crate) unsafe fn add_link_rates(this: Ptr, rates: &mut crate::traffic::Rates) {
    unsafe {
        if !online_is_active(this) {
            return;
        }
        let session = *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        let connections: Vec<u8> = {
            let guard = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            guard.create(|dst| {
                ffi::init_lock_guard(dst, session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK));
            });
            let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
            (0..peers.len())
                .map(|i| *peers.get(i).add(PEER_CONN_ID))
                .collect()
        };
        for connection in connections {
            let mut status = [0u64; 7];
            let data = status.as_mut_ptr().cast::<u8>();
            ffi::transport_get_connection_status(this.add(ONLINE_NET), connection, data);
            rates.add_peer(
                *data.add(CONNECTION_STATUS_IN_BYTES_PER_SEC).cast::<f32>(),
                *data.add(CONNECTION_STATUS_OUT_BYTES_PER_SEC).cast::<f32>(),
            );
        }
    }
}

// Online::GetConnectionStatus
pub(crate) unsafe extern "C" fn online_get_connection_status(this: Ptr, peer: Ptr, status: Ptr) {
    unsafe {
        ffi::transport_get_connection_status(
            this.add(ONLINE_NET),
            *peer.add(PEER_CONN_ID).cast::<u8>(),
            status,
        )
    }
}

// Online::RegisterHostObjectID
pub(crate) unsafe extern "C" fn online_register_host_object_id(
    this: Ptr,
    mut hostid: i32,
    mut clientid: i32,
) {
    unsafe {
        // Local object numbers can be recycled independently on each machine.
        let old_local_storage = std::pin::pin!(Storage::<8>::new(None));
        let old_local = old_local_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_OBJECT_ID),
                (&raw mut hostid).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                old_local,
                tmp.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_OBJECT_ID));
                }),
            )
        } {
            ffi::unordered_map_erase(
                this.add(ONLINE_TO_COMMON_ID),
                ffi::node_iterator_get(old_local).add(PAIR_SECOND),
            );
        }
        let old_host_storage = std::pin::pin!(Storage::<8>::new(None));
        let old_host = old_host_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_COMMON_ID),
                (&raw mut clientid).cast::<u8>(),
            );
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                old_host,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_COMMON_ID));
                }),
            )
        } {
            ffi::unordered_map_erase(
                this.add(ONLINE_TO_OBJECT_ID),
                ffi::node_iterator_get(old_host).add(PAIR_SECOND),
            );
        }
        *(ffi::unordered_map_at(
            this.add(ONLINE_TO_OBJECT_ID),
            (&raw mut hostid).cast::<u8>(),
        ))
        .cast::<i32>() = clientid;
        *(ffi::unordered_map_at(
            this.add(ONLINE_TO_COMMON_ID),
            (&raw mut clientid).cast::<u8>(),
        ))
        .cast::<i32>() = hostid;
    }
}

// Online::DeRegisterHostClientIDTranslation
pub(crate) unsafe extern "C" fn online_de_register_host_client_id_translation(
    this: Ptr,
    mut clientid: i32,
) {
    unsafe {
        ffi::player_sight_forget(clientid);
        ffi::pv_p_rules_forget(clientid);
        // A removed party actor must not leave a cinematic hold behind if a new
        // character later receives the same local object ID on this replica.
        ffi::map_erase(
            this.add(ONLINE_COOP_CUTSCENE_PLAYERS),
            (&raw mut clientid).cast::<u8>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            tmp_7.create(|dst| {
                ffi::vector_erase(
                    dst,
                    this.add(ONLINE_COOP_HIDDEN),
                    tmp_4.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_remove(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).first,
                                        );
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).last,
                                        );
                                    }),
                                    (&raw mut clientid).cast::<u8>(),
                                );
                            }),
                        );
                    }),
                    tmp_6.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_5.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).last,
                                );
                            }),
                        );
                    }),
                );
            });
        }
        let translation_storage = std::pin::pin!(Storage::<8>::new(None));
        let translation = translation_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_COMMON_ID),
                (&raw mut clientid).cast::<u8>(),
            );
        });
        if {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                translation,
                tmp_8.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_COMMON_ID));
                }),
            )
        } {
            ffi::unordered_map_erase(
                this.add(ONLINE_TO_OBJECT_ID),
                ffi::node_iterator_get(translation).add(PAIR_SECOND),
            );
            {
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                tmp_10.create(|dst| {
                    ffi::unordered_map_erase_2(
                        dst,
                        this.add(ONLINE_TO_COMMON_ID),
                        tmp_9.create(|dst| {
                            copy_bytes(translation, dst, 8);
                        }),
                    );
                });
            }
        }
    }
}

// Online::GetObjectID
pub(crate) unsafe extern "C" fn online_get_object_id(this: Ptr, mut hostid: i32) -> i32 {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                this.add(ONLINE_TO_OBJECT_ID),
                (&raw mut hostid).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                it,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(dst, this.add(ONLINE_TO_OBJECT_ID));
                }),
            )
        } {
            *ffi::node_const_iterator_get(it)
                .add(PAIR_SECOND)
                .cast::<i32>()
        } else {
            hostid
        }
    }
}

// Online::GetOriginalID
pub(crate) unsafe extern "C" fn online_get_original_id(this: Ptr, mut clientid: i32) -> i32 {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                this.add(ONLINE_TO_COMMON_ID),
                (&raw mut clientid).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                it,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(dst, this.add(ONLINE_TO_COMMON_ID));
                }),
            )
        } {
            *ffi::node_const_iterator_get(it)
                .add(PAIR_SECOND)
                .cast::<i32>()
        } else {
            clientid
        }
    }
}

// CheckpointParty

// Online::Instance() is the engine singleton. Keep the Rust allocation beside
// it without changing Online's class layout in any other translation unit.
#[unsafe(export_name = "lich_online_online_rust_checkpoint_party")]
pub(crate) unsafe extern "C" fn checkpoint_party() -> Ptr {
    unsafe {
        static ONCE_PLAN: OnceValue<16> = OnceValue::new(Some(ffi::drop_unique_ptr));
        let plan = ONCE_PLAN.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::init_unique_ptr(
                    dst,
                    ffi::lich_regroup_new(),
                    tmp.put(crate::host_callbacks::lich_regroup_free as *const () as Ptr),
                )
            };
        });
        ffi::unique_ptr_get(plan)
    }
}

// CheckpointPlayers
pub(crate) unsafe extern "C" fn checkpoint_players(output: Ptr, online: Ptr, graph: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let id: i32 = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        let object: Ptr = if !graph.is_null() && (id >= 0i32) {
                            ffi::scene_graph_get_object_from_id(graph, id)
                        } else {
                            NULL
                        };
                        let mut actor: Ptr = if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            object
                        } else {
                            NULL
                        };
                        if !actor.is_null() && ffi::movement_object_rigged_object(actor).is_null() {
                            actor = NULL;
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<36>::new(None));
                            ffi::vector_push_back(
                                result_2,
                                tmp_2.create(|dst| {
                                    {
                                        zero_bytes(dst, 36);
                                        *dst.add(CHECKPOINT_PLAYER_ID).cast::<i32>() = id;
                                        (if !actor.is_null() {
                                            copy_bytes(
                                                actor.add(MOVEMENT_OBJECT_POSITION),
                                                dst.add(CHECKPOINT_PLAYER_POSITION),
                                                12,
                                            )
                                        } else {
                                            (view::Components::<3>::splat(0.0))
                                                .store(dst.add(CHECKPOINT_PLAYER_POSITION));
                                        });
                                        (if !actor.is_null() {
                                            {
                                                ffi::movement_object_get_facing(actor)
                                                    .store(dst.add(CHECKPOINT_PLAYER_FACING));
                                            }
                                        } else {
                                            (view::Components::<3>::splat(0.0))
                                                .store(dst.add(CHECKPOINT_PLAYER_FACING));
                                        });
                                        (if !actor.is_null() {
                                            *dst.add(CHECKPOINT_PLAYER_SCALE).cast::<f32>() =
                                                ffi::rigged_object_get_char_scale(
                                                    ffi::movement_object_rigged_object(actor),
                                                )
                                        } else {
                                            *dst.add(CHECKPOINT_PLAYER_SCALE).cast::<f32>() = 0.0f32
                                        });
                                        *dst.add(CHECKPOINT_PLAYER_MAIN_TEAM).cast::<bool>() =
                                            ffi::online_campaign_player_on_main_team(
                                                online,
                                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                            );
                                        *dst.add(CHECKPOINT_PLAYER_BOT).cast::<bool>() =
                                            *player.add(PLAYER_STATE_IS_BOT).cast::<bool>();
                                        *dst.add(CHECKPOINT_PLAYER_AVATAR).cast::<bool>() = (!actor
                                            .is_null()
                                            && ffi::online_is_player_character(online, id))
                                            && ffi::online_campaign_character_on_main_team(
                                                online, id,
                                            );
                                        *dst.add(CHECKPOINT_PLAYER_AWAKE).cast::<bool>() =
                                            !actor.is_null() && ffi::avatar_up(graph, id);
                                    };
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::init_vector_2(output, result_2);
        output
    }
}

// Online::CoopResetRegroup
pub(crate) unsafe extern "C" fn online_coop_reset_regroup(this: Ptr, sg: Ptr) {
    unsafe {
        let plan: Ptr = ffi::checkpoint_party();
        if (((!ffi::lich_regroup_pending(plan) || !ffi::online_is_hosting(this))
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || sg.is_null())
            || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
        {
            return;
        }
        if !(ffi::lich_regroup_due(
            plan,
            ffi::online_clock_ms(),
            ((*sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null()
                || *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
                || ffi::level_dialogue_camera_control(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
            sg,
            crate::online::online::avatar_up as *const () as Ptr,
        )) {
            return;
        }
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let players = players_storage.create(|dst| {
            ffi::checkpoint_players(dst, this, sg);
        });
        let bodies_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let bodies = bodies_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        {
            let range1: Ptr = sg.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let actor: Ptr = object;
                        if *actor.add(OBJECT_ENABLED).cast::<bool>()
                            && !ffi::movement_object_rigged_object(actor).is_null()
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<20>::new(None));
                                ffi::vector_push_back_2(
                                    bodies,
                                    tmp.create(|dst| {
                                        {
                                            zero_bytes(dst, 20);
                                            *dst.add(CHECKPOINT_BODY_ID).cast::<i32>() =
                                                ffi::object_get_id(actor);
                                            copy_bytes(
                                                actor.add(MOVEMENT_OBJECT_POSITION),
                                                dst.add(CHECKPOINT_BODY_POSITION),
                                                12,
                                            );
                                            *dst.add(CHECKPOINT_BODY_SCALE).cast::<f32>() =
                                                ffi::rigged_object_get_char_scale(
                                                    ffi::movement_object_rigged_object(actor),
                                                );
                                        };
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        let scene_storage = std::pin::pin!(Storage::<32>::new(None));
        let scene = {
            let _tmp_2 = std::pin::pin!(Storage::<1>::new(None));
            let _tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            scene_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(CHECKPOINT_SCENE_ONLINE).cast::<Ptr>() = this;
                    *dst.add(CHECKPOINT_SCENE_GRAPH).cast::<Ptr>() = sg;
                    *dst.add(CHECKPOINT_SCENE_SAFE).cast::<Ptr>() =
                        online_coop_reset_regroup_callback as *const () as Ptr;
                    *dst.add(CHECKPOINT_SCENE_BLOCKED).cast::<Ptr>() =
                        online_coop_reset_regroup_callback_2 as *const () as Ptr;
                };
            })
        };
        let moves_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let moves = moves_storage.create(|dst| {
            ffi::init_vector_4(dst, view::elements::<36>(players).len());
        });
        let count: u64 = ffi::lich_regroup_plan(
            plan,
            scene,
            view::elements::<36>(players).first,
            view::elements::<36>(players).len(),
            view::elements::<20>(bodies).first,
            view::elements::<20>(bodies).len(),
            view::elements::<32>(moves).first,
        );
        {
            let mut i: u64 = 0i32 as u64;
            while i < count {
                {
                    let move_value: Ptr = view::elements::<32>(moves).get(i);
                    ffi::online_place_avatar(
                        this,
                        *move_value.add(CHECKPOINT_PLACEMENT_MEMBER).cast::<i32>(),
                        move_value.add(CHECKPOINT_PLACEMENT_POSITION),
                        move_value.add(CHECKPOINT_PLACEMENT_FACING),
                        *move_value.add(CHECKPOINT_PLACEMENT_ANCHOR).cast::<i32>(),
                    );
                    {
                        crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 283)
                            .bytes(b"Overgrowth Online: checkpoint regroup, player character ")
                            .number(
                                (move_value.add(CHECKPOINT_PLACEMENT_MEMBER))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .bytes(b" beside ")
                            .number(
                                (move_value.add(CHECKPOINT_PLACEMENT_ANCHOR))
                                    .cast::<i32>()
                                    .read(),
                            )
                            .newline();
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn online_coop_reset_regroup_callback(
    online: Ptr,
    base: Ptr,
    facing: Ptr,
    index: i32,
    spot: Ptr,
    anchor: i32,
) -> bool {
    unsafe { ffi::online_find_safe_spot(online, base, facing, index, spot, anchor) }
}
pub(crate) unsafe extern "C" fn online_coop_reset_regroup_callback_2(
    graph: Ptr,
    from: Ptr,
    to: Ptr,
) -> bool {
    unsafe {
        {
            ffi::bullet_world_check_ray_collision(
                *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                from,
                to,
            ) != NULL
        }
    }
}

// Online::ClearIDTranslations
pub(crate) unsafe extern "C" fn online_clear_id_translations(this: Ptr) {
    super::impacts::reset();
    unsafe {
        ffi::player_sight_reset();
        ffi::pv_p_rules_reset();
        ffi::unordered_map_clear(this.add(ONLINE_TO_OBJECT_ID));
        ffi::unordered_map_clear(this.add(ONLINE_TO_COMMON_ID));
        // This hook runs after scene disposal on hosts and clients, including
        // same-map retries. Object IDs can be reused by the next scene; saved
        // cutscene physics and ownership must never follow those numeric IDs.
        ffi::online_reset_campaign_difficulty(this, true);
        ffi::shared_ptr_reset(this.add(ONLINE_PROGRESSION_EQUIPMENT));
        ffi::online_challenge_scene_changed(this);
        ffi::friendly_progression_new_world();
        ffi::online_reset_campaign_factions(this);
        ffi::map_clear(this.add(ONLINE_COOP_CUTSCENE_PLAYERS));
        ffi::vector_clear(this.add(ONLINE_COOP_HIDDEN));
        *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>() = false;
        ffi::lich_regroup_reset(ffi::checkpoint_party(), false);
        *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::vector_clear_2(this.add(ONLINE_HELD_HITS));
        ffi::vector_clear_3(this.add(ONLINE_PENDING_REVIVES));
        ffi::vector_clear_4(this.add(ONLINE_PENDING_AVATAR_CHARACTERS));
        ffi::vector_clear_5(this.add(ONLINE_PENDING_UNSTICKS));
        ffi::vector_clear_5(this.add(ONLINE_PENDING_DROP_ORDERS));
        ffi::vector_clear(this.add(ONLINE_PENDING_ITEM_LAUNCHES));
        ffi::unordered_map_clear_2(this.add(ONLINE_OWNER_OVERRIDES));
        ffi::unordered_map_clear_3(this.add(ONLINE_HANDED_BACK_MS));
        ffi::unordered_map_clear_4(this.add(ONLINE_STREAM_LATEST));
        ffi::map_clear_2(this.add(ONLINE_STREAM_SENT));
        ffi::unordered_map_clear_5(this.add(ONLINE_STREAM_OWNED));
        *this.add(ONLINE_STREAM_NEXT_CAPTURE_MS).cast::<f64>() = 0.0f64;
        ffi::map_clear_3(this.add(ONLINE_ITEM_STREAM_SENT));
        ffi::map_clear_4(this.add(ONLINE_PENDING_HIT_REQUESTS));
        // Command timelines restart at zero. A timestamp from an earlier
        // scene would suppress the very first sample, sometimes for minutes.
        *this.add(ONLINE_LAST_SAFE_GROUND_MS).cast::<f64>() = -1.0e9;
        ffi::basic_string_clear(this.add(ONLINE_LAST_SAFE_LEVEL));
        *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0;
        *this.add(ONLINE_COOP_RESTART_PEER).cast::<u8>() = 0;
        *this.add(ONLINE_COOP_CAMPAIGN).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ONLINE_COOP_CAMPAIGN_FOR));
        ffi::unordered_map_clear_6(this.add(ONLINE_LAST_SAFE_GROUND));
        *this.add(ONLINE_COOP_LOST_SINCE_MS).cast::<f64>() = -1.0f64;
        ffi::map_clear_5(this.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        ffi::basic_string_clear(this.add(ONLINE_OWN_CHARACTER_APPLIED));
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            ffi::unordered_map_clear_7(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
            );
            ffi::vector_clear(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_FREE_AVATARS),
            );
            ffi::vector_clear(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_TAKEN_AVATARS),
            );
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let player: Ptr = ffi::node_iterator_star(begin2);
                        {
                            *player
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>() = 1i32.wrapping_neg();
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
    }
}

// Online::SendingRemovePackages
pub(crate) unsafe extern "C" fn online_sending_remove_packages(this: Ptr) -> bool {
    unsafe {
        !(*this.add(ONLINE_LOADING).cast::<bool>())
            && !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
    }
}

// Online::RemoveObject
pub(crate) unsafe extern "C" fn online_remove_object(this: Ptr, o: Ptr, my_id: i32) {
    unsafe {
        if (ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::player_sight_forget(my_id);
            ffi::pv_p_rules_forget(my_id);
            let mut id: i32 = ffi::online_get_original_id(this, my_id);
            ffi::unordered_map_erase_3(this.add(ONLINE_STREAM_LATEST), (&raw mut id).cast::<u8>());
            ffi::unordered_map_erase_4(this.add(ONLINE_STREAM_OWNED), (&raw mut id).cast::<u8>());
            super::stream_values::DeliveryHistory::new(this.add(ONLINE_STREAM_SENT))
                .remove_actor(id);
        }
        if ffi::online_network_removeable_type(this, o) && ffi::online_sending_remove_packages(this)
        {
            ffi::online_send(this, my_id, ffi::object_get_type(o));
        }
    }
}

// Online::NetworkRemoveableType
pub(crate) unsafe extern "C" fn online_network_removeable_type(_this: Ptr, o: Ptr) -> bool {
    unsafe {
        if *o.add(OBJECT_ONLINE_LOCAL).cast::<bool>() {
            return false;
        }
        let type_value: u32 = ffi::object_get_type(o);
        (((type_value as i32) == (ENV_OBJECT as i32))
            || ((type_value as i32) == (MOVEMENT_OBJECT as i32)))
            || ((type_value as i32) == (ITEM_OBJECT as i32))
    }
}

// Finite3

// Overgrowth Online: what arrives from another machine is finite, or it is
// dropped (a NaN there must not reach the physics here)
pub(crate) unsafe extern "C" fn finite3(v: Ptr) -> bool {
    unsafe {
        (ffi::std_isfinite(*(v.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            && ffi::std_isfinite(
                *(v.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ))
            && ffi::std_isfinite(
                *(v.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
            )
    }
}

// CampaignForLevel
unsafe fn campaign_for_level(output: Ptr, online: Ptr, path: Ptr) -> Ptr {
    unsafe {
        // Freeplay can launch a map also listed in a campaign. Peers must use
        // the lobby's selected rules even when both modes share the same XML.
        if ((ffi::std_equal(ffi::online_lobby_mode(online), c_text(c"freeplay"))
            || ffi::std_equal(ffi::online_lobby_mode(online), c_text(c"sandbox")))
            || ffi::online_is_survival_mode(online))
            || ffi::online_is_competitive(online)
        {
            ffi::init_basic_string(output, ffi::online_lobby_campaign(online));
            return output;
        }
        ffi::mod_loading_which_campaign_level_belongs_to(output, ffi::mod_loading_instance(), path);
        output
    }
}

// Online::ChangeLevel
pub(crate) unsafe extern "C" fn online_change_level(this: Ptr, id: Ptr) {
    unsafe {
        ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_CAMPAIGN_ID),
                tmp.create(|dst| {
                    campaign_for_level(dst, this, id);
                }),
            );
        }
        *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = true;
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::basic_string_assign_2(this.add(ONLINE_LEVEL_NAME), id);
        ffi::online_remove_all_avatar_ids(this);
        *this.add(ONLINE_LOADING).cast::<bool>() = true;
        ffi::vector_clear_2(this.add(ONLINE_HELD_HITS));
        *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>() = false;
        *this.add(ONLINE_REMOTE_CUTSCENE_ACTIVE).cast::<bool>() = false;
        ffi::vector_clear(this.add(ONLINE_COOP_HIDDEN));
        ffi::lich_regroup_reset(ffi::checkpoint_party(), false);
        *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = 1i32.wrapping_neg();
        ffi::unordered_map_clear_6(this.add(ONLINE_LAST_SAFE_GROUND));
        ffi::mutex_lock(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_OUTGOING_MESSAGES_LOCK),
        );
        // Clear out Level persistent messages
        {
            let mut i: i32 = (view::elements::<4>(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES),
            )
            .len())
            .wrapping_sub(1i32 as u64) as i32;
            while i >= 0i32 {
                {
                    let message_base: Ptr = ffi::online_message_ref_get_data(
                        view::elements::<4>(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES),
                        )
                        .get(i as u64),
                    );
                    if *message_base.add(ONLINE_MESSAGE_BASE_CAT).cast::<i32>() == LEVEL_PERSISTENT
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_5.create(|dst|{
                                ffi::vector_erase_2(
                                    dst,
                                     (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES),
                                     tmp_4.create(|dst|{
                                        ffi::init_normal_iterator_2(
                                            dst,
                                             tmp_3.create(|dst|{
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(
                                                        tmp_2.create(|dst|{
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<4>(
                                                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES)
                                                                ).first
                                                            );
                                                        })
                                                    ).wrapping_offset(((i as i64) as isize).wrapping_mul(4))
                                                );
                                            })
                                        );
                                    })
                                );
                            });
                        }
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
        ffi::mutex_unlock(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_OUTGOING_MESSAGES_LOCK),
        );
        // Reset every player's possession
        ffi::mutex_lock(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
        );
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        *it.add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        ffi::mutex_unlock(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
        );
        ffi::map_clear_5(this.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        ffi::online_broadcast_lobby(this);
        // Overgrowth Online: the clients load it now, together with us (the
        // network thread sends it while we load); the handshake that follows
        // used to tell them only once we had finished
        ffi::online_send_level_file(this, 0i32 as u8, this.add(ONLINE_LEVEL_NAME));
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_2(
                this,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, this.add(ONLINE_LEVEL_NAME));
                }),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, this.add(ONLINE_CAMPAIGN_ID));
                }),
                true,
            );
        }
        // Queue the preload before the admitted peers' map-sync confirmation, so
        // the latter acknowledges the same load instead of scheduling it twice.
        ffi::client_connection_manager_reset_connections(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
        );
    }
}

// Online::Online
pub(crate) unsafe extern "C" fn initialize_online_online(this: Ptr) {
    unsafe {
        *this.add(ONLINE_COMPRESSION_LEVEL).cast::<i32>() = 10i32;
        *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = false;
        *this.add(ONLINE_ATTACH_AVATAR_CAMERA).cast::<bool>() = true;
        *this.add(ONLINE_INITIAL_TS).cast::<u64>() = 0i32 as u64;
        *this.add(ONLINE_NEXT_AVAILABLE_STATE_ID).cast::<u32>() = 1i32 as u32;
        *this.add(ONLINE_LOADING).cast::<bool>() = false;
        *this.add(ONLINE_NEXT_FREE_PEER_ID).cast::<u8>() = 1i32 as u8;
    }
}

// Online::Dispose
pub(crate) unsafe extern "C" fn online_dispose(this: Ptr) {
    super::impacts::reset();
    unsafe {
        ffi::online_close_host_browser(this);
        ffi::online_stop_multiplayer(this);
    }
}

// Online::IsClient
pub(crate) unsafe extern "C" fn online_is_client(this: Ptr) -> bool {
    unsafe { ffi::atomic_as_multiplayer_mode(this.add(ONLINE_MODE)) == CLIENT }
}

// Online::SendAvatarPaletteChange
pub(crate) unsafe extern "C" fn online_send_avatar_palette_change(
    this: Ptr,
    palette: Ptr,
    object_id: i32,
) {
    unsafe {
        {
            let range1: Ptr = palette;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let it: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_3(
                                this,
                                object_id,
                                tmp.create(|dst| {
                                    copy_bytes(it.add(LABELED_COLOR_COLOR), dst, 12);
                                }),
                                *it.add(LABELED_COLOR_CHANNEL).cast::<i8>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Online::PossessAvatar
pub(crate) unsafe extern "C" fn online_possess_avatar(
    this: Ptr,
    mut player_id: u32,
    object_id: i32,
) {
    unsafe {
        *((ffi::unordered_map_at_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut player_id).cast::<u8>(),
        ))
        .add(PLAYER_STATE_OBJECT_ID))
        .cast::<i32>() = object_id;
        ffi::online_send_4(
            this,
            player_id,
            ffi::unordered_map_at_2(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut player_id).cast::<u8>(),
            ),
        );
    }
}

// Online::CreateCharacter
pub(crate) unsafe extern "C" fn online_create_character(this: Ptr) -> i32 {
    unsafe {
        let scenegraph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let team_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let team = team_storage.create(|dst| {
            ffi::init_basic_string_2(dst, c_text(c""));
        });
        let position_storage = std::pin::pin!(Storage::<12>::new(None));
        let position = position_storage.create(|dst| {
            (view::Components::<3>::splat(0.0f32)).store(dst);
        });
        let mut course_anchor: i32 = 1i32.wrapping_neg();
        // Attempt to move character close to an existing one.
        let local_avatar_ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let local_avatar_ids = local_avatar_ids_storage.create(|dst| {
            ffi::online_get_local_avatar_i_ds(dst, this);
        });
        if view::elements::<4>(local_avatar_ids).is_empty()
            && (ffi::online_campaign_main_avatar_id(this) != 1i32.wrapping_neg())
        {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back_3(
                    local_avatar_ids,
                    tmp.put(ffi::online_campaign_main_avatar_id(this)),
                );
            }
        }
        if view::elements::<4>(local_avatar_ids).len() > (0i32 as u64) {
            let anchor: Ptr = ffi::scene_graph_get_object_from_id(
                scenegraph,
                *(view::elements::<4>(local_avatar_ids).get(0i32 as u64)).cast::<i32>(),
            );
            if anchor.is_null()
                || ((ffi::object_get_type(anchor) as i32) != (MOVEMENT_OBJECT as i32))
            {
                return 1i32.wrapping_neg();
            }
            let mymo: Ptr = anchor;
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_has_param(
                    ffi::object_get_script_params(mymo),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Teams"));
                    }),
                )
            } {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_2(
                        team,
                        ffi::script_params_get_string_val(
                            ffi::object_get_script_params(mymo),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"Teams"));
                            }),
                        ),
                    );
                }
            }
            // Overgrowth Online: near the host's character on solid ground (not in the water)
            view::Components::<3>::load(mymo.add(MOVEMENT_OBJECT_POSITION)).store(position);
            course_anchor = ffi::object_get_id(mymo);
            let mut placed: bool = false;
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                'cycle_1: while ffi::std_detail_different_3(begin2, end2) {
                    'body_1: {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            let object: Ptr = ffi::scene_graph_get_object_from_id(
                                scenegraph,
                                *entry
                                    .add(PAIR_SECOND_2)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            );
                            if object.is_null()
                                || ((ffi::object_get_type(object) as i32)
                                    != (MOVEMENT_OBJECT as i32))
                            {
                                break 'body_1;
                            }
                            let anchor_2: Ptr = object;
                            {
                                let mut candidate: i32 = 1i32;
                                'cycle_2: while candidate <= 8i32 {
                                    'body_2: {
                                        let spot_storage = std::pin::pin!(Storage::<12>::new(None));
                                        let spot = spot_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        if {
                                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                            !(ffi::online_find_safe_spot(
                                                this,
                                                anchor_2.add(MOVEMENT_OBJECT_POSITION),
                                                tmp_4.create(|dst| {
                                                    ffi::movement_object_get_facing(anchor_2)
                                                        .store(dst);
                                                }),
                                                candidate,
                                                spot,
                                                ffi::object_get_id(anchor_2),
                                            ))
                                        } {
                                            break 'body_2;
                                        }
                                        let mut occupied: bool = false;
                                        {
                                            let range4: Ptr =
                                                scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                            let begin4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin4 = begin4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<8>(range4).first,
                                                );
                                            });
                                            let end4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end4 = end4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<8>(range4).last,
                                                );
                                            });
                                            'cycle_3: while view::cursor(begin4)
                                                != view::cursor(end4)
                                            {
                                                {
                                                    let character: Ptr =
                                                        *view::cursor(begin4).cast::<Ptr>();
                                                    {
                                                        let d_storage = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        let d = d_storage.create(|dst| {
                                                            view::Components::<3>::load(
                                                                character
                                                                    .add(MOVEMENT_OBJECT_POSITION),
                                                            )
                                                            .sub(view::Components::<3>::load(spot))
                                                            .store(dst);
                                                        });
                                                        if (ffi::std_fabs(
                                                            *d.wrapping_add(4).cast::<f32>(),
                                                        ) < 1.5f32)
                                                            && (((*d
                                                                .wrapping_add(0)
                                                                .cast::<f32>()
                                                                * *d.wrapping_add(0)
                                                                    .cast::<f32>())
                                                                + (*d
                                                                    .wrapping_add(8)
                                                                    .cast::<f32>()
                                                                    * *d.wrapping_add(8)
                                                                        .cast::<f32>()))
                                                                < 1.0f32)
                                                        {
                                                            occupied = true;
                                                            break 'cycle_3;
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin4, 8);
                                            }
                                        }
                                        if !occupied {
                                            view::Components::<3>::load(spot).store(position);
                                            course_anchor = ffi::object_get_id(anchor_2);
                                            placed = true;
                                            break 'cycle_2;
                                        }
                                    }
                                    candidate = candidate.wrapping_add(1i32);
                                }
                            }
                            if placed {
                                break 'cycle_1;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 499)
                    .bytes(b"Unable to find locally controlled character while creating character for new connection, using fallback parameters")
                    .newline();
            }
        }
        let id: i32 = ffi::map_editor_create_object(
            *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
            this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH),
        );
        let created: Ptr = ffi::scene_graph_get_object_from_id(scenegraph, id);
        if created.is_null() || ((ffi::object_get_type(created) as i32) != (MOVEMENT_OBJECT as i32))
        {
            return 1i32.wrapping_neg();
        }
        let mo: Ptr = created;
        ffi::object_set_translation(mo, position);
        *mo.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = true;
        *mo.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
        *mo.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
        *mo.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
        // Overgrowth Online: create it everywhere first, or the clients drop its Teams update
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_5(
                this,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH));
                }),
                tmp_7.create(|dst| {
                    copy_bytes(position, dst, 12);
                }),
                id,
            );
        }
        if (course_anchor >= 0i32) && !(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
        {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::level_message(
                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                    tmp_12.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_10.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_9.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"coop_course_rebase "),
                                            tmp_8.create(|dst| {
                                                ffi::std_to_string(dst, id);
                                            }),
                                        );
                                    }),
                                    c_text(c" "),
                                );
                            }),
                            tmp_11.create(|dst| {
                                ffi::std_to_string(dst, course_anchor);
                            }),
                        );
                    }),
                );
            }
        }
        let sp: Ptr = ffi::object_get_script_params(mo);
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_string(
                sp,
                tmp_13.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Teams"));
                }),
                team,
            );
        }
        // Set player color for new character
        let palettes: Ptr = ffi::movement_object_get_palette(mo);
        {
            let range1: Ptr = palettes;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let palette: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(palette.add(LABELED_COLOR_LABEL), c_text(c"Cloth")) {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_14.create(|dst| {
                                    (view::Components::<3>([1.0f32, 0.0f32, 0.0f32])).store(dst);
                                }))
                                .store(palette.add(LABELED_COLOR_COLOR));
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        ffi::movement_object_apply_palette(mo, palettes);
        id
    }
}

// Online::CreateLobbyBot
pub(crate) unsafe extern "C" fn online_create_lobby_bot(this: Ptr, mut id: u32) -> i32 {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return 1i32.wrapping_neg();
        }
        let player_storage = std::pin::pin!(Storage::<8>::new(None));
        let player = player_storage.create(|dst| {
            ffi::unordered_map_find_3(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal(
                player,
                tmp.create(|dst| {
                    ffi::unordered_map_end_3(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) || !(*ffi::node_iterator_get_2(player)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
        } {
            return 1i32.wrapping_neg();
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() || (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        let main: i32 = ffi::online_campaign_main_avatar_id(this);
        let anchor_object: Ptr = ffi::scene_graph_get_object_from_id(
            graph,
            if main != 1i32.wrapping_neg() {
                main
            } else {
                ffi::online_host_avatar_id(this)
            },
        );
        if anchor_object.is_null()
            || ((ffi::object_get_type(anchor_object) as i32) != (MOVEMENT_OBJECT as i32))
        {
            return 1i32.wrapping_neg();
        }
        let anchor: Ptr = anchor_object;
        let position_storage = std::pin::pin!(Storage::<12>::new(None));
        let position = position_storage.create(|dst| {
            copy_bytes(anchor.add(MOVEMENT_OBJECT_POSITION), dst, 12);
        });
        let mut placed: bool = false;
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            'cycle_1: while ffi::std_detail_different_3(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>(),
                        );
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let beside: Ptr = object;
                        {
                            let mut candidate: i32 = 1i32;
                            'cycle_2: while candidate <= 8i32 {
                                'body_2: {
                                    let spot_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let spot = spot_storage.create(|dst| {
                                        (view::Components::<3>::splat(0.0)).store(dst);
                                    });
                                    if {
                                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                        !(ffi::online_find_safe_spot(
                                            this,
                                            beside.add(MOVEMENT_OBJECT_POSITION),
                                            tmp_2.create(|dst| {
                                                ffi::movement_object_get_facing(beside).store(dst);
                                            }),
                                            candidate,
                                            spot,
                                            ffi::object_get_id(beside),
                                        ))
                                    } {
                                        break 'body_2;
                                    }
                                    let mut occupied: bool = false;
                                    {
                                        let range3: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                        let begin3_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin3 = begin3_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(range3).first,
                                            );
                                        });
                                        let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end3 = end3_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(range3).last,
                                            );
                                        });
                                        'cycle_3: while view::cursor(begin3) != view::cursor(end3) {
                                            {
                                                let character: Ptr =
                                                    *view::cursor(begin3).cast::<Ptr>();
                                                {
                                                    let offset_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let offset = offset_storage.create(|dst| {
                                                        view::Components::<3>::load(
                                                            character.add(MOVEMENT_OBJECT_POSITION),
                                                        )
                                                        .sub(view::Components::<3>::load(spot))
                                                        .store(dst);
                                                    });
                                                    if (ffi::std_fabs(
                                                        *offset.wrapping_add(4).cast::<f32>(),
                                                    ) < 1.5f32)
                                                        && (((*offset
                                                            .wrapping_add(0)
                                                            .cast::<f32>()
                                                            * *offset
                                                                .wrapping_add(0)
                                                                .cast::<f32>())
                                                            + (*offset
                                                                .wrapping_add(8)
                                                                .cast::<f32>()
                                                                * *offset
                                                                    .wrapping_add(8)
                                                                    .cast::<f32>()))
                                                            < 1.0f32)
                                                    {
                                                        occupied = true;
                                                        break 'cycle_3;
                                                    }
                                                }
                                            }
                                            view::advance_cursor(begin3, 8);
                                        }
                                    }
                                    if !occupied {
                                        view::Components::<3>::load(spot).store(position);
                                        placed = true;
                                        break 'cycle_2;
                                    }
                                }
                                candidate = candidate.wrapping_add(1i32);
                            }
                        }
                        if placed {
                            break 'cycle_1;
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string_2(
                dst,
                c_text(c"Data/Objects/IGF_Characters/IGF_GuardActor.xml"),
            );
        });
        let descriptions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let descriptions = descriptions_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let source_storage = std::pin::pin!(Storage::<4108>::new(None));
        let source = source_storage.create(|dst| {
            ffi::init_path(dst);
        });
        ffi::actors_editor_load_entities_from_file(path, descriptions, file_type, source);
        {
            let range1_2: Ptr = descriptions;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_4: {
                    let description: Ptr = view::cursor(begin1_2);
                    {
                        if (ffi::get_type_from_desc(description) as i32) != (MOVEMENT_OBJECT as i32)
                        {
                            break 'body_4;
                        }
                        // Set position and NPC status before physics and script initialization.
                        {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_10.create(|dst| {
                                ffi::vector_erase_3(
                                    dst,
                                    description.add(ENTITY_DESCRIPTION_FIELDS),
                                    tmp_7.create(|dst| {
                                        ffi::init_normal_iterator_3(
                                            dst,
                                            tmp_6.create(|dst| {
                                                ffi::std_remove_if(
                                                    dst,
                                                    tmp_3.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(
                                                                description
                                                                    .add(ENTITY_DESCRIPTION_FIELDS),
                                                            )
                                                            .first,
                                                        );
                                                    }),
                                                    tmp_4.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(
                                                                description
                                                                    .add(ENTITY_DESCRIPTION_FIELDS),
                                                            )
                                                            .last,
                                                        );
                                                    }),
                                                    tmp_5.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 1);
                                                        };
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_9.create(|dst| {
                                        ffi::init_normal_iterator_3(
                                            dst,
                                            tmp_8.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(
                                                        description.add(ENTITY_DESCRIPTION_FIELDS),
                                                    )
                                                    .last,
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                        ffi::entity_description_add_vec3(description, EDF_TRANSLATION, position);
                        {
                            let tmp_11 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::entity_description_add_bool(
                                description,
                                EDF_IS_PLAYER,
                                tmp_11.put(false),
                            );
                        }
                        let object_2: Ptr =
                            ffi::map_editor_add_entity_from_desc(graph, description, false);
                        if object_2.is_null()
                            || ((ffi::object_get_type(object_2) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            return 1i32.wrapping_neg();
                        }
                        let bot: Ptr = object_2;
                        *bot.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = false;
                        *bot.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() = false;
                        *bot.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>() = 1i32.wrapping_neg();
                        // NPC eye animation reads a valid view camera, as stock NPCs do.
                        // This references the existing camera; it allocates no player view.
                        *bot.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = 0i32;
                        *bot.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
                        *bot.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                        *bot.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                        ffi::object_set_rotation(bot, ffi::object_get_rotation(anchor));
                        ffi::object_set_name(
                            bot,
                            ffi::node_iterator_get_2(player)
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_PLAYERNAME),
                        );
                        {
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_change_control_script(
                                bot,
                                tmp_12.create(|dst| {
                                    ffi::level_get_npc_script(
                                        dst,
                                        *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        bot,
                                    );
                                }),
                            );
                        }
                        if {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                bot,
                                tmp_13.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"lobby_pvp_ai"));
                                }),
                            )
                        } {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_bool_var(
                                    bot,
                                    tmp_14.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"lobby_pvp_ai"));
                                    }),
                                    ffi::online_lobby_bot_uses_pv_p(this, id),
                                );
                            }
                        }
                        let rank = crate::online::lobby::bot_starting_rank(this, id);
                        crate::insane::install(bot, b"aio_bot_rank", rank);
                        if {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                bot,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"lobby_bot_difficulty"));
                                }),
                            )
                        } {
                            {
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_float_var(
                                    bot,
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"lobby_bot_difficulty"),
                                        );
                                    }),
                                    ffi::online_lobby_bot_base_difficulty(this, id),
                                );
                            }
                        }
                        // The ordinary host NPC stream owns its AI, combat, ragdolls and sound.
                        {
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_5(
                                this,
                                tmp_17.create(|dst| {
                                    ffi::init_basic_string(dst, path);
                                }),
                                tmp_18.create(|dst| {
                                    copy_bytes(position, dst, 12);
                                }),
                                ffi::object_get_id(bot),
                            );
                        }
                        let params: Ptr = ffi::object_get_script_params(bot);
                        if {
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_has_param(
                                ffi::object_get_script_params(anchor),
                                tmp_19.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"Teams"));
                                }),
                            )
                        } {
                            {
                                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_set_string(
                                    params,
                                    tmp_20.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"Teams"));
                                    }),
                                    ffi::script_params_get_string_val(
                                        ffi::object_get_script_params(anchor),
                                        tmp_21.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"Teams"));
                                        }),
                                    ),
                                );
                            }
                        }
                        {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_string(
                                params,
                                tmp_22.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"Bot Name"));
                                }),
                                ffi::node_iterator_get_2(player)
                                    .add(PAIR_SECOND_2)
                                    .add(PLAYER_STATE_PLAYERNAME),
                            );
                        }
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_add_int_checkbox(
                                params,
                                tmp_23.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"No Save"));
                                }),
                                true,
                            );
                        }
                        ffi::movement_object_update_script_params(bot);
                        if ffi::std_equal(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena"))
                            || ffi::std_equal(
                                this.add(ONLINE_LOBBY_CAMPAIGN),
                                c_text(c"com-wolfire-arena"),
                            )
                        {
                            {
                                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::object_receive_script_message(
                                    bot,
                                    tmp_24.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"set_combat_allowed false"),
                                        );
                                    }),
                                );
                            }
                        }
                        ffi::online_possess_avatar(this, id, ffi::object_get_id(bot));
                        ffi::online_apply_assigned_team(this, ffi::object_get_id(bot));
                        let escorts: bool = (!ffi::online_is_competitive(this)
                            && ffi::std_different_2(
                                this.add(ONLINE_LOBBY_MODE),
                                c_text(c"com-wolfire-arena"),
                            ))
                            && ffi::std_different_2(
                                this.add(ONLINE_LOBBY_CAMPAIGN),
                                c_text(c"com-wolfire-arena"),
                            );
                        if {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                bot,
                                tmp_25.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"lobby_escort_bot"));
                                }),
                            )
                        } {
                            {
                                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_bool_var(
                                    bot,
                                    tmp_26.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"lobby_escort_bot"));
                                    }),
                                    escorts,
                                );
                            }
                        }
                        if {
                            let tmp_27 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                bot,
                                tmp_27.create(|dst| {
                                    ffi::init_basic_string_2(
                                        dst,
                                        c_text(c"lobby_escort_player_id"),
                                    );
                                }),
                            )
                        } {
                            let mut buddy: i32 = 1i32.wrapping_neg();
                            if escorts {
                                {
                                    let range4: Ptr =
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_PLAYER_STATES);
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        ffi::unordered_map_begin(dst, range4);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        ffi::unordered_map_end_3(dst, range4);
                                    });
                                    'cycle_5: while ffi::std_detail_different_3(begin4, end4) {
                                        'body_5: {
                                            let member: Ptr = ffi::node_iterator_star(begin4);
                                            {
                                                if *member
                                                    .add(PAIR_SECOND_2)
                                                    .add(PLAYER_STATE_IS_BOT)
                                                    .cast::<bool>()
                                                    || !(*member
                                                        .add(PAIR_SECOND_2)
                                                        .add(PLAYER_STATE_CONNECTED)
                                                        .cast::<bool>())
                                                {
                                                    break 'body_5;
                                                }
                                                let candidate_2: Ptr =
                                                    ffi::scene_graph_get_object_from_id(
                                                        graph,
                                                        *member
                                                            .add(PAIR_SECOND_2)
                                                            .add(PLAYER_STATE_OBJECT_ID)
                                                            .cast::<i32>(),
                                                    );
                                                if (candidate_2.is_null()
                                                    || ((ffi::object_get_type(candidate_2) as i32)
                                                        != (MOVEMENT_OBJECT as i32)))
                                                    || !(*candidate_2
                                                        .add(OBJECT_ENABLED)
                                                        .cast::<bool>())
                                                {
                                                    break 'body_5;
                                                }
                                                let human: Ptr = candidate_2;
                                                if {
                                                    let tmp_28 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_29 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    (ffi::movement_object_as_has_var(
                                                        human,
                                                        tmp_28.create(|dst| {
                                                            ffi::init_basic_string_2(
                                                                dst,
                                                                c_text(c"knocked_out"),
                                                            );
                                                        }),
                                                    ) && (ffi::movement_object_as_get_int_var(
                                                        human,
                                                        tmp_29.create(|dst| {
                                                            ffi::init_basic_string_2(
                                                                dst,
                                                                c_text(c"knocked_out"),
                                                            );
                                                        }),
                                                    ) == 0i32))
                                                        && ffi::movement_object_as_on_same_team(
                                                            bot, human,
                                                        )
                                                } {
                                                    buddy = ffi::object_get_id(human);
                                                    break 'cycle_5;
                                                }
                                            }
                                        }
                                        ffi::node_iterator_next(begin4);
                                    }
                                }
                            }
                            {
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    bot,
                                    tmp_30.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"lobby_escort_player_id"),
                                        );
                                    }),
                                    buddy,
                                );
                            }
                        }
                        // Intro dialogue and paused menus can render a new bot before its
                        // first ordinary script Update selects an animation. Seed a real pose
                        // without running AI or moving it while the world is held.
                        if {
                            let tmp_31 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_has_function(
                                bot,
                                tmp_31.create(|dst| {
                                    ffi::init_basic_string_2(
                                        dst,
                                        c_text(c"void ApplyIdle(float, bool)"),
                                    );
                                }),
                            )
                        } {
                            {
                                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_execute(
                                    bot,
                                     tmp_32.create(|dst|{
                                        ffi::init_basic_string_2(
                                            dst,
                                             c_text(
                                                c"if(this_mo.rigged_object().anim_client().GetCurrAnim()==\x22\x22){ApplyIdle(5.0f,true);FixDiscontinuity();}"
                                            )
                                        );
                                    })
                                );
                            }
                        }
                        return ffi::object_get_id(bot);
                    }
                }
                view::advance_cursor(begin1_2, 48);
            }
        }
        1i32.wrapping_neg()
    }
}
pub(crate) unsafe extern "C" fn online_create_lobby_bot_callback(
    _environment: Ptr,
    field: Ptr,
) -> bool {
    unsafe {
        {
            (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() == (EDF_TRANSLATION as i32))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_IS_PLAYER as i32))
        }
    }
}

// Online::AssignLobbyBots
pub(crate) unsafe extern "C" fn online_assign_lobby_bots(this: Ptr) {
    unsafe {
        if (((!ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null())
            || *this.add(ONLINE_LOADING).cast::<bool>())
            || *this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
            || !(ffi::engine_is_level_loaded(ffi::engine_instance()))
        {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() || (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null() {
            return;
        }
        let mut changed: bool = false;
        let escorts: bool = (!ffi::online_is_competitive(this)
            && ffi::std_different_2(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena")))
            && ffi::std_different_2(
                this.add(ONLINE_LOBBY_CAMPAIGN),
                c_text(c"com-wolfire-arena"),
            );
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if !(*entry
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                        {
                            break 'body_1;
                        }
                        let mut object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>(),
                        );
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>() = 1i32.wrapping_neg();
                            changed = (ffi::online_create_lobby_bot(
                                this,
                                *entry.add(PAIR_FIRST_2).cast::<u32>(),
                            ) != 1i32.wrapping_neg())
                                || changed;
                        }
                        object = ffi::scene_graph_get_object_from_id(
                            graph,
                            *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>(),
                        );
                        if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            let bot: Ptr = object;
                            if {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    bot,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"lobby_pvp_ai"));
                                    }),
                                )
                            } {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_bool_var(
                                        bot,
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"lobby_pvp_ai"));
                                        }),
                                        ffi::online_lobby_bot_uses_pv_p(
                                            this,
                                            *entry.add(PAIR_FIRST_2).cast::<u32>(),
                                        ),
                                    );
                                }
                            }
                            if {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    bot,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"deathmatch_roamer"));
                                    }),
                                )
                            } {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_bool_var(
                                        bot,
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"deathmatch_roamer"),
                                            );
                                        }),
                                        ffi::online_is_competitive(this)
                                            && !ffi::online_is_ctf(this),
                                    );
                                }
                            }
                            if {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    bot,
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"lobby_escort_bot"));
                                    }),
                                )
                            } {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_bool_var(
                                        bot,
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"lobby_escort_bot"),
                                            );
                                        }),
                                        escorts,
                                    );
                                }
                            }
                            if {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                !escorts
                                    && ffi::movement_object_as_has_var(
                                        bot,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"lobby_escort_player_id"),
                                            );
                                        }),
                                    )
                            } {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_int_var(
                                        bot,
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"lobby_escort_player_id"),
                                            );
                                        }),
                                        1i32.wrapping_neg(),
                                    );
                                }
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        if changed {
            ffi::online_broadcast_lobby(this);
        }
        // Reuse the game's escort/navigation behavior outside Arena, whose match
        // controller decides when AI may fight. Resume following after combat,
        // without interrupting an attack, investigation, weapon pickup or ragdoll.
        let now: f64 = ffi::online_clock_ms();
        if ((((((!(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            || *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
            || ffi::friendly_progression_shop_open())
            || ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()))
            || ffi::std_equal(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena")))
            || ffi::std_equal(
                this.add(ONLINE_LOBBY_CAMPAIGN),
                c_text(c"com-wolfire-arena"),
            ))
            || ffi::online_is_competitive(this))
            || !super::escorts::due(crate::timeline::current_tick(), now)
        {
            return;
        }
        update_escorts(this, graph);
    }
}

// Keep the SSO strings stable for all script calls during this update.
// Script getters and setters borrow these arguments for the call only.
unsafe fn update_escorts(this: Ptr, graph: Ptr) {
    use super::escorts;
    use std::collections::BTreeMap;

    unsafe {
        let knocked = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let knocked = knocked.create(|p| ffi::init_basic_string_2(p, c_text(c"knocked_out")));
        let goal = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let goal = goal.create(|p| ffi::init_basic_string_2(p, c_text(c"goal")));
        let escort = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let escort = escort.create(|p| ffi::init_basic_string_2(p, c_text(c"escort_id")));
        let buddy = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let buddy =
            buddy.create(|p| ffi::init_basic_string_2(p, c_text(c"lobby_escort_player_id")));

        let mut humans = BTreeMap::new();
        let mut bots = BTreeMap::new();
        let states =
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
        let cursor = std::pin::pin!(Storage::<8>::new(None));
        let cursor = cursor.create(|p| ffi::unordered_map_begin(p, states));
        let end = std::pin::pin!(Storage::<8>::new(None));
        let end = end.create(|p| ffi::unordered_map_end_3(p, states));
        while ffi::std_detail_different_3(cursor, end) {
            let entry = ffi::node_iterator_star(cursor);
            ffi::node_iterator_next(cursor);
            let seat = *entry.add(PAIR_FIRST_2).cast::<u32>();
            let state = entry.add(PAIR_SECOND_2);
            let actor = ffi::scene_graph_get_object_from_id(
                graph,
                *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            );
            if actor.is_null()
                || ffi::object_get_type(actor) as i32 != MOVEMENT_OBJECT as i32
                || !*actor.add(OBJECT_ENABLED).cast::<bool>()
                || !ffi::movement_object_as_has_var(actor, knocked)
                || ffi::movement_object_as_get_int_var(actor, knocked) != 0
            {
                continue;
            }
            if *state.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                if ffi::movement_object_as_has_var(actor, goal)
                    && ffi::movement_object_as_has_var(actor, escort)
                {
                    bots.insert(seat, actor);
                }
            } else if *state.add(PLAYER_STATE_CONNECTED).cast::<bool>() {
                humans.insert(seat, actor);
            }
        }

        let prior = escorts::snapshot();
        let position =
            |object: Ptr| view::Components::<3>::load(object.add(MOVEMENT_OBJECT_POSITION));
        let mut followers = Vec::with_capacity(bots.len());
        for (&seat, &bot) in &bots {
            let mut previous = prior.get(&seat).copied();
            let mut candidates = Vec::new();
            for (&leader, &human) in &humans {
                if !ffi::movement_object_as_on_same_team(bot, human) {
                    continue;
                }
                candidates.push((
                    leader,
                    position(bot).sub(position(human)).length_squared() as f64,
                ));
                if previous.is_none()
                    && ffi::movement_object_as_get_int_var(bot, escort) == ffi::object_get_id(human)
                {
                    previous = Some(leader);
                }
            }
            followers.push(escorts::Follower {
                bot: seat,
                previous: previous.unwrap_or(escorts::NONE),
                candidates,
            });
        }
        let links = escorts::assign(followers);
        escorts::publish(links.clone());
        for (seat, bot) in bots {
            let leader = links.get(&seat).map(|id| ffi::object_get_id(humans[id]));
            if ffi::movement_object_as_has_var(bot, buddy) {
                ffi::movement_object_as_set_int_var(bot, buddy, leader.unwrap_or(-1));
            }
            // An unavailable target must be cleared even during an attack.
            // Only patrol and escort goals may be redirected immediately.
            let current = ffi::movement_object_as_get_int_var(bot, escort);
            if current >= 0
                && !humans.values().any(|&human| {
                    ffi::object_get_id(human) == current
                        && ffi::movement_object_as_on_same_team(bot, human)
                })
            {
                ffi::movement_object_as_set_int_var(bot, escort, -1);
            }
            let action = ffi::movement_object_as_get_int_var(bot, goal);
            if let Some(id) = leader {
                if action == 0
                    || (action == 4 && ffi::movement_object_as_get_int_var(bot, escort) != id)
                {
                    let message = format!("escort_me {id}");
                    let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let msg = text.create(|p| {
                        crate::text::from_bytes(
                            p,
                            message.as_ptr().cast_mut(),
                            message.len() as u64,
                        )
                    });
                    ffi::object_receive_script_message(bot, msg);
                }
            } else if action == 4 {
                let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let script = text.create(|p| {
                    ffi::init_basic_string_2(p, c_text(c"escort_id = -1; SetGoal(_patrol);"))
                });
                ffi::movement_object_execute(bot, script);
            }
        }
    }
}

// Online::SetNoDataInterpStepOverRide
pub(crate) unsafe extern "C" fn online_set_no_data_interp_step_over_ride(
    this: Ptr,
    override_value: f32,
) {
    unsafe {
        *this.add(ONLINE_NO_DATA_INTERPSTEP_OVERRIDE).cast::<f32>() = override_value;
    }
}

// Online::GetNoDataInterpStepOverRide
pub(crate) unsafe extern "C" fn online_get_no_data_interp_step_over_ride(this: Ptr) -> f32 {
    unsafe { *this.add(ONLINE_NO_DATA_INTERPSTEP_OVERRIDE).cast::<f32>() }
}

// Online::SendPlayerCameraState

// Client side sending camera info to host
pub(crate) unsafe extern "C" fn online_send_player_camera_state(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let camera: Ptr = {
                            ffi::active_cameras_get_camera(crate::math::scalar::maximum::<i32>(
                                0i32,
                                (*player.add(PLAYER_STATE_SCREEN).cast::<i32>()).wrapping_sub(1i32),
                            ))
                        };
                        if (camera == NULL)
                            || (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                == 1i32.wrapping_neg())
                        {
                            break 'body_1;
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_6(
                                this,
                                tmp_4.create(|dst| {
                                    ffi::camera_get_pos(camera).store(dst);
                                }),
                                tmp_5.create(|dst| {
                                    copy_bytes(ffi::camera_get_flat_facing(camera), dst, 12);
                                }),
                                tmp_6.create(|dst| {
                                    copy_bytes(ffi::camera_get_facing(camera), dst, 12);
                                }),
                                tmp_7.create(|dst| {
                                    copy_bytes(ffi::camera_get_up_vector(camera), dst, 12);
                                }),
                                ffi::camera_get_x_rotation(camera),
                                ffi::camera_get_y_rotation(camera),
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_HOST_SUPPORTS_COMPACT_CAMERA))
                                .cast::<bool>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
    }
}

use super::message::{
    kind::PacketKind,
    wire::{self, compression},
};

// Online::SendPlayerInputState
pub(crate) unsafe extern "C" fn online_send_player_input_state(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let input_id: i32 = ffi::input_get_local_player_input_id(
                            ffi::input_instance(),
                            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                        );
                        let input: Ptr = ffi::input_get_controller(ffi::input_instance(), input_id);
                        if (input == NULL)
                            || (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                == 1i32.wrapping_neg())
                        {
                            break 'body_1;
                        }
                        let menu_open: bool =
                            ffi::engine_player_has_menu(ffi::engine_instance(), input_id)
                                || ((ffi::online_coop_cutscene(this)
                                    || ffi::online_remote_cutscene_active(this))
                                    && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                        != ffi::online_campaign_main_avatar_id(this)));
                        let previous_value: Ptr = ffi::map_at_3(
                            this.add(ONLINE_CLIENT_PLAYER_KEY_STATES),
                            player.add(PLAYER_STATE_PLAYER_ID),
                        );
                        // The handshake already supplies the actions this host can decode.
                        {
                            let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_BINDING_ID_MAP);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                ffi::map_begin_3(dst, range2);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                ffi::map_end_4(dst, range2);
                            });
                            while ffi::std_different_5(begin2, end2) {
                                'body_2: {
                                    let action: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                                    {
                                        let binding: Ptr = action.add(PAIR_FIRST_4);
                                        if ((ffi::std_equal(binding, c_text(c"look_left"))
                                            || ffi::std_equal(binding, c_text(c"look_right")))
                                            || ffi::std_equal(binding, c_text(c"look_up")))
                                            || ffi::std_equal(binding, c_text(c"look_down"))
                                        {
                                            break 'body_2;
                                        }
                                        let local_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let local = local_storage.create(|dst| {
                                            ffi::init_key_state(dst);
                                        });
                                        let key_value_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let key_value = key_value_storage.create(|dst| {
                                            ffi::map_find_2(
                                                dst,
                                                input.add(PLAYER_INPUT_KEY_DOWN),
                                                binding,
                                            );
                                        });
                                        if {
                                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                            !menu_open
                                                && ffi::std_different_6(
                                                    key_value,
                                                    tmp_2.create(|dst| {
                                                        ffi::map_end_5(
                                                            dst,
                                                            input.add(PLAYER_INPUT_KEY_DOWN),
                                                        );
                                                    }),
                                                )
                                        } {
                                            ffi::key_state_assign(
                                                local,
                                                ffi::rb_tree_iterator_get_3(key_value)
                                                    .add(PAIR_SECOND_6),
                                            );
                                        }
                                        let remote_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let remote = remote_storage.create(|dst| {
                                            copy_bytes(
                                                ffi::map_at_4(previous_value, binding),
                                                dst,
                                                12,
                                            );
                                        });
                                        if delivery::key_changed(
                                            &*local.cast::<delivery::Key>(),
                                            &*remote.cast::<delivery::Key>(),
                                        ) {
                                            ffi::online_send_7(
                                                this,
                                                *local.add(KEY_STATE_DEPTH).cast::<f32>(),
                                                *local.add(KEY_STATE_DEPTH_COUNT).cast::<i32>(),
                                                *local.add(KEY_STATE_COUNT).cast::<i32>(),
                                                *action.add(PAIR_SECOND_7).cast::<u8>(),
                                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                            );
                                            ffi::key_state_assign(
                                                ffi::map_at_4(previous_value, binding),
                                                local,
                                            );
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_3(begin2);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
    }
}

/// A private game has no remote admission work to perform while a map
/// loads. Its first regular LateUpdate will open this gate at tick zero.
pub(crate) unsafe fn auto_start_local(net: Ptr) -> bool {
    unsafe {
        !net.is_null()
            && ffi::online_is_local_only_session(net)
            && net.add(ONLINE_LOBBY_START_PENDING).cast::<bool>().read()
            && !net.add(ONLINE_LOBBY_WAITING).cast::<bool>().read()
            && !net.add(ONLINE_LOADING).cast::<bool>().read()
            && ffi::online_all_clients_ready(net)
    }
}

// Online::LateUpdate
pub(crate) unsafe extern "C" fn online_late_update(this: Ptr, scenegraph: Ptr) {
    unsafe {
        // Solo session mods can need a roster without a network connection.
        // Keep only persistent events for an explicit later invitation.
        if ffi::online_is_local_only_session(this)
            && (screening::isolated() || !crate::workers::NETWORK.joinable())
        {
            ffi::online_send_message_objects(this);
            ffi::online_message_handler_template_free_unreferenced_messages_one_pass(
                ffi::global_message_handler(),
            );
        }
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            ffi::host_directory_update(this.add(ONLINE_NET));
        }
        if ffi::online_is_client(this) {
            ffi::online_update_direct_connection(this);
        }
        ffi::online_update_lobby_host_migration(this);
        ffi::online_update_respawn_teams(this, scenegraph);
        if ffi::online_is_active(this) || !crate::timeline::active() {
            ffi::match_score_update(scenegraph);
        }
        if (!(*this.add(ONLINE_LOADING).cast::<bool>())
            && *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            && ffi::online_is_active(this)
        {
            if ffi::online_is_competitive(this) {
                ffi::pv_p_rules_update(scenegraph);
            }
            if ffi::online_is_hosting(this) {
                ffi::player_sight_update(scenegraph);
                if ffi::online_is_competitive(this) {
                    ffi::player_sight_equipment(scenegraph);
                }
            }
        }
        ffi::friendly_progression_update();
        ffi::online_update_script_api(this);
        ffi::online_update_editing(this, scenegraph);
        // Overgrowth Online: the session is over: the level scripts go back to
        // offline, and we to our own game speed
        if *this.add(ONLINE_SENT_ROLE).cast::<bool>() && !ffi::online_is_active(this) {
            *this.add(ONLINE_SENT_ROLE).cast::<bool>() = false;
            *this.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>() = -(1.0E+9f64);
            {
                ffi::engine_follow_game_speed(
                    ffi::engine_instance(),
                    crate::internal::config::lookup::float("global_time_scale_mult"),
                );
            }
            if (scenegraph != NULL) && (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"mp_role none"));
                        }),
                    );
                }
            }
        }
        if ffi::online_is_active(this) {
            // Ping twice a second: round trip and clock offset per peer (clock_sync.h)
            if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL)
                && (crate::internal::timer::GAME.wall_time.get()
                    > (*((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_LAST_PING_TIME))
                    .cast::<f32>()
                        + 0.5f32))
            {
                *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_LAST_PING_ID))
                .cast::<u32>() = {
                    let place = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PING_COUNTER);
                    let previous = *place.cast::<u32>();
                    *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                    previous
                };
                *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_LAST_PING_TIME))
                .cast::<f32>() = crate::internal::timer::GAME.wall_time.get();
                ffi::online_send_8(
                    this,
                    *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_LAST_PING_ID))
                    .cast::<u32>(),
                    ffi::online_clock_ms(),
                );
            }
            {
                // GNS admission adds peers on its network thread. Keep map/state
                // transitions serialized with those additions and queue readers.
                let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
                let _guard = guard_storage.create(|dst| {
                    ffi::init_lock_guard(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                    );
                });
                ffi::client_connection_manager_update(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                );
            }
            if ((((ffi::online_is_hosting(this)
                && *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>())
                && !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>()))
                && !(*this.add(ONLINE_LOADING).cast::<bool>()))
                && ffi::engine_is_level_loaded(ffi::engine_instance()))
                && ffi::online_all_clients_ready(this)
            {
                ffi::online_session_started(this, true);
                *ffi::engine_instance()
                    .add(ENGINE_WAITING_FOR_INPUT)
                    .cast::<bool>() = false;
                *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = false;
            }
            if (*this.add(ONLINE_LOBBY_WAITING).cast::<bool>() || (scenegraph == NULL))
                || (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL)
            {
                if ffi::online_is_hosting(this) {
                    ffi::online_handle_connections_to_be_closed(this);
                    ffi::online_sync_host_session_flags(this);
                    if (ffi::online_clock_ms()
                        - *this.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>())
                        > 2000.0f64
                    {
                        *this.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>() =
                            ffi::online_clock_ms();
                        ffi::online_open_to_friends(this, false);
                        ffi::online_update_friend_presence(this, NULL);
                    }
                }
                return;
            }
            if (ffi::online_clock_ms() - *this.add(ONLINE_LAST_LINK_LOG_MS).cast::<f64>())
                > 1.0E+4f64
            {
                *this.add(ONLINE_LAST_LINK_LOG_MS).cast::<f64>() = ffi::online_clock_ms();
                ffi::online_log_links(this);
            }
            ffi::online_update_take_overs(this, scenegraph);
            // Overgrowth Online: level scripts learn whether they run on the host or a client
            if (((scenegraph != NULL)
                && (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL))
                && *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
                && ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>())
                    > 2000.0f64)
            {
                *this.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>() = ffi::online_clock_ms();
                *this.add(ONLINE_SENT_ROLE).cast::<bool>() = true;
                let mine: i32 = {
                    let tmp_3 = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                    *((tmp_3.create(|dst| {
                        ffi::online_get_own_player_state(dst, this);
                    }))
                    .add(PLAYER_STATE_OBJECT_ID))
                    .cast::<i32>()
                };
                let role_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let role = {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    role_storage.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_8.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_6.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_5.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            tmp_4.create(|dst| {
                                                                ffi::init_basic_string_2(
                                                                    dst,
                                                                    c_text(c"mp_role "),
                                                                );
                                                            }),
                                                            if ffi::online_is_hosting(this) {
                                                                c_text(c"host")
                                                            } else {
                                                                c_text(c"client")
                                                            },
                                                        );
                                                    }),
                                                    c_text(c" #"),
                                                );
                                            }),
                                            tmp_7.create(|dst| {
                                                ffi::std_to_string(dst, mine);
                                            }),
                                        );
                                    }),
                                    c_text(c" "),
                                );
                            }),
                            tmp_10.create(|dst| {
                                ffi::std_to_string_2(dst, ffi::online_get_player_count(this));
                            }),
                        );
                    })
                };
                {
                    let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let range3: Ptr = tmp_11.create(|dst| {
                        ffi::online_get_player_states(dst, this);
                    });
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let player: Ptr = view::cursor(begin3);
                            {
                                let name_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let name = name_storage.create(|dst| {
                                    (if view::characters(player.add(PLAYER_STATE_PLAYERNAME))
                                        .is_empty()
                                    {
                                        ffi::init_basic_string_2(dst, c_text(c"Player"))
                                    } else {
                                        ffi::init_basic_string(
                                            dst,
                                            player.add(PLAYER_STATE_PLAYERNAME),
                                        )
                                    });
                                });
                                {
                                    let range4: Ptr = name;
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::characters(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::characters(range4).last);
                                    });
                                    while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let c: Ptr = view::cursor(begin4);
                                            {
                                                if (((*c.cast::<i8>() as i32) == (32i8 as i32))
                                                    || ((*c.cast::<i8>() as i32) == (9i8 as i32)))
                                                    || ((*c.cast::<i8>() as i32) == (35i8 as i32))
                                                {
                                                    *c.cast::<i8>() = 95i8;
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4, 1);
                                    }
                                }
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_add_assign(
                                        role,
                                         tmp_15.create(|dst|{
                                            ffi::std_add_4(
                                                dst,
                                                 tmp_14.create(|dst|{
                                                    ffi::std_add_2(
                                                        dst,
                                                         tmp_13.create(|dst|{
                                                            ffi::std_add(
                                                                dst,
                                                                 c_text(c" #"),
                                                                 tmp_12.create(|dst|{
                                                                    ffi::std_to_string(dst, *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>());
                                                                })
                                                            );
                                                        }),
                                                         c_text(c" ")
                                                    );
                                                }),
                                                 name
                                            );
                                        })
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 72);
                    }
                }
                ffi::level_message(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), role);
                if ffi::online_is_hosting(this) {
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_send_9(
                            this,
                            tmp_17.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"ohg speed "),
                                    tmp_16.create(|dst| {
                                        ffi::std_to_string_3(
                                            dst,
                                            ffi::engine_game_speed(ffi::engine_instance()),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    ffi::online_open_to_friends(this, false);
                    ffi::online_update_friend_presence(this, scenegraph);
                }
            }
            ffi::online_assign_lobby_bots(this);
            if ffi::online_coop_campaign(this) {
                ffi::online_refresh_campaign_factions(this);
                {
                    let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let range3_2: Ptr = tmp_18.create(|dst| {
                        ffi::online_get_player_states(dst, this);
                    });
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let player_2: Ptr = view::cursor(begin3_2);
                            {
                                if *player_2.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() >= 0i32 {
                                    ffi::online_apply_assigned_team(
                                        this,
                                        *player_2.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 72);
                    }
                }
            }
            ffi::online_coop_update(this, scenegraph);
            ffi::online_update_mode_challenge(this, scenegraph);
            ffi::online_update_campaign_difficulty(this, scenegraph);
            ffi::online_apply_progression_equipment(this, scenegraph);
            ffi::online_coop_spectate_update(this, scenegraph);
            ffi::online_resolve_held_hits(this);
            // Characters: a client's switch goes on to everyone (kept for late
            // joiners), then our own choice
            {
                let range2: Ptr = this.add(ONLINE_PENDING_AVATAR_CHARACTERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let c_2: Ptr = view::cursor(begin2);
                        {
                            {
                                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_send_10(
                                    this,
                                    *c_2.add(PAIR_FIRST_5).cast::<i32>(),
                                    tmp_19.create(|dst| {
                                        ffi::init_basic_string(dst, c_2.add(PAIR_SECOND_8));
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 40);
                }
            }
            ffi::vector_clear_4(this.add(ONLINE_PENDING_AVATAR_CHARACTERS));
            ffi::online_apply_own_character(this, scenegraph);
            {
                let range2_2: Ptr = this.add(ONLINE_PENDING_UNSTICKS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let u: Ptr = view::cursor(begin2_2);
                        {
                            ffi::online_send_11(
                                this,
                                *u.add(PAIR_FIRST_6).cast::<i32>(),
                                *u.add(PAIR_SECOND_9).cast::<i32>(),
                            );
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            ffi::vector_clear_5(this.add(ONLINE_PENDING_UNSTICKS));
            {
                let range2_3: Ptr = this.add(ONLINE_PENDING_DROP_ORDERS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let order: Ptr = view::cursor(begin2_3);
                        {
                            {
                                let tmp_20 = std::pin::pin!(Storage::<4>::new(Some(
                                    ffi::drop_online_message_ref
                                )));
                                ffi::online_send_to_owner_of(
                                    this,
                                    *order.add(PAIR_FIRST_6).cast::<i32>(),
                                    tmp_20.create(|dst| {
                                        ffi::online_message_handler_template_create(
                                            dst,
                                            ffi::global_message_handler(),
                                            ffi::online_get_original_id(
                                                this,
                                                *order.add(PAIR_FIRST_6).cast::<i32>(),
                                            ),
                                            ffi::online_get_original_id(
                                                this,
                                                *order.add(PAIR_SECOND_9).cast::<i32>(),
                                            ),
                                        );
                                    }),
                                    false,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
            ffi::vector_clear_5(this.add(ONLINE_PENDING_DROP_ORDERS));
            if ffi::online_is_hosting(this) {
                ffi::online_handle_connections_to_be_closed(this);
                ffi::online_sync_host_session_flags(this);
            }
        }
    }
}

// Online::SyncHostSessionFlags
pub(crate) unsafe extern "C" fn online_sync_host_session_flags(this: Ptr) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let conn: Ptr = view::cursor(begin1);
                    {
                        {
                            let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_HOST_SESSION_FLAGS);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                ffi::map_begin_4(dst, range2);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                ffi::map_end_6(dst, range2);
                            });
                            while ffi::std_different_7(begin2, end2) {
                                {
                                    let flag: Ptr = ffi::rb_tree_iterator_star_3(begin2);
                                    {
                                        if {
                                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_equal_3(
                                                tmp.create(|dst| {
                                                    ffi::map_find_3(
                                                        dst,
                                                        conn.add(PEER_HOST_SESSION_FLAGS),
                                                        flag.add(PAIR_FIRST_7),
                                                    );
                                                }),
                                                tmp_2.create(|dst| {
                                                    ffi::map_end_6(
                                                        dst,
                                                        conn.add(PEER_HOST_SESSION_FLAGS),
                                                    );
                                                }),
                                            ) || ((*((ffi::rb_tree_iterator_get_4(tmp_3.create(
                                                |dst| {
                                                    ffi::map_find_3(
                                                        dst,
                                                        conn.add(PEER_HOST_SESSION_FLAGS),
                                                        flag.add(PAIR_FIRST_7),
                                                    );
                                                },
                                            )))
                                            .add(PAIR_SECOND_10))
                                            .cast::<bool>()
                                                as i32)
                                                != (*flag.add(PAIR_SECOND_10).cast::<bool>()
                                                    as i32))
                                        } {
                                            ffi::online_send_to(
                                                this,
                                                *conn.add(PEER_CONN_ID).cast::<u8>(),
                                                *flag.add(PAIR_FIRST_7).cast::<i32>(),
                                                *flag.add(PAIR_SECOND_10).cast::<bool>(),
                                            );
                                            *(ffi::map_at_5(
                                                conn.add(PEER_HOST_SESSION_FLAGS),
                                                flag.add(PAIR_FIRST_7),
                                            ))
                                            .cast::<bool>() =
                                                *flag.add(PAIR_SECOND_10).cast::<bool>();
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_4(begin2);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::GenerateStateForNewConnection
pub(crate) unsafe extern "C" fn online_generate_state_for_new_connection(this: Ptr, conn: u8) {
    unsafe {
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph != NULL {
            ffi::online_generate_movement_sync_packages(this, conn, graph);
            ffi::online_generate_env_object_sync_packages(this, conn, graph);
        }
    }
}

// Online::GenerateEnvObjectSyncPackages
pub(crate) unsafe extern "C" fn online_generate_env_object_sync_packages(
    this: Ptr,
    conn: u8,
    graph: Ptr,
) {
    unsafe {
        let envobjects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let envobjects = envobjects_storage.create(|dst| {
            ffi::scene_graph_get_objects_of_type(dst, graph, ENV_OBJECT);
        });
        {
            let range1: Ptr = envobjects;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let it: Ptr = view::cursor(begin1);
                    {
                        let eo: Ptr = *it.cast::<Ptr>();
                        if !crate::objects::envobject::at_generated_pose(eo) {
                            ffi::online_send_to_2(this, conn, eo);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// Online::GenerateMovementSyncPackages
pub(crate) unsafe extern "C" fn online_generate_movement_sync_packages(
    this: Ptr,
    conn: u8,
    graph: Ptr,
) {
    unsafe {
        let movobjects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let movobjects = movobjects_storage.create(|dst| {
            ffi::scene_graph_get_objects_of_type(dst, graph, MOVEMENT_OBJECT);
        });
        for &mov in view::elements::<8>(movobjects).read_slice::<Ptr>() {
            let avatar = ffi::object_get_id(mov);
            let rig = ffi::movement_object_rigged_object(mov);
            morph_packets::sync(rig, |packet| {
                ffi::online_send_to_3(this, conn, avatar, packet)
            });
        }
    }
}

// Online::SetLevelLoaded
pub(crate) unsafe extern "C" fn online_set_level_loaded(this: Ptr) {
    unsafe {
        if ffi::online_is_client(this) {
            *this.add(ONLINE_LOADING).cast::<bool>() = false;
            // We notify the host about having loaded, the host can only finish loading if we have.
            // From the client's perspective! The host might already be ingame, client doesn't know.
            ffi::online_send_12(this);
            *this.add(ONLINE_PRELOAD_LOADED).cast::<bool>() =
                !(view::characters(this.add(ONLINE_PRELOADED_LEVEL)).is_empty())
                    && ffi::std_equal_4(
                        this.add(ONLINE_PRELOADED_LEVEL),
                        this.add(ONLINE_LEVEL_NAME),
                    );
        }
        // Host finished loading
        if ffi::online_is_hosting(this) {
            *this.add(ONLINE_LOADING).cast::<bool>() = false;
            let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            if *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() && !graph.is_null() {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        this.add(ONLINE_LEVEL_NAME),
                        tmp.create(|dst| {
                            ffi::path_get_original_path_str(dst, graph.add(SCENE_GRAPH_LEVEL_PATH));
                        }),
                    );
                }
            }
            ffi::online_remove_all_avatar_ids(this);
            ffi::online_add_free_avatars_ids(this);
            *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = if view::elements::<4>(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_FREE_AVATARS),
            )
            .is_empty()
            {
                1i32.wrapping_neg()
            } else {
                *(view::elements::<4>(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_FREE_AVATARS),
                )
                .first)
                    .cast::<i32>()
            };
            if !(ffi::unordered_map_count(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID),
            ) != 0u64)
            {
                *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() =
                    ffi::online_lobby_player_id_for_local_index(this, 0i32 as u32);
            }
            ffi::online_assign_peer_avatars(this, ffi::online_local_peer_id(this));
            ffi::online_broadcast_lobby(this);
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_CAMPAIGN_ID),
                    tmp_2.create(|dst| {
                        campaign_for_level(dst, this, this.add(ONLINE_LEVEL_NAME));
                    }),
                );
            }
            // Empty levels have no source path. Some stock campaign manifests use
            // different capitalization from the resolved level on disk.
            let loaded_path: Ptr = graph.add(SCENE_GRAPH_LEVEL_PATH);
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<4108>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !((!ffi::path_is_valid(loaded_path)
                    || ffi::std_equal_4(
                        this.add(ONLINE_LEVEL_NAME),
                        tmp_3.create(|dst| {
                            ffi::path_get_original_path_str(dst, loaded_path);
                        }),
                    ))
                    || ffi::std_equal_4(
                        tmp_5.create(|dst| {
                            ffi::path_get_full_path_str(
                                dst,
                                tmp_4.create(|dst| {
                                    ffi::find_file_path(
                                        dst,
                                        this.add(ONLINE_LEVEL_NAME),
                                        K_ANY_PATH as i32,
                                        false,
                                    );
                                }),
                            );
                        }),
                        tmp_6.create(|dst| {
                            ffi::path_get_full_path_str(dst, loaded_path);
                        }),
                    ))
            } {
                {
                    crate::logging::Line::new(FATAL, b"__", b"regroup.cpp", 1029)
                        .bytes(b"Failed assert \x22!loaded_path.isValid() || level_name == loaded_path.GetOriginalPathStr() || FindFilePath(level_name, kAnyPath, false).GetFullPathStr() == loaded_path.GetFullPathStr()\x22")
                        .newline();
                }
            }
        }
    }
}

// Online::GetIfPendingAngelScriptUpdates
pub(crate) unsafe extern "C" fn online_get_if_pending_angel_script_updates(this: Ptr) -> bool {
    unsafe {
        (ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
        ) as i32)
            == (false as i32)
    }
}

// Online::GetIfPendingAngelScriptStates
pub(crate) unsafe extern "C" fn online_get_if_pending_angel_script_states(this: Ptr) -> bool {
    unsafe {
        (ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
        ) as i32)
            == (false as i32)
    }
}

// Online::GetAngelScriptUpdate
pub(crate) unsafe extern "C" fn online_get_angel_script_update(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
        ) as i32)
            == (false as i32)
        {
            ffi::init_angel_script_update(
                output,
                ffi::queue_front(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
                ),
            );
            return output;
        }
        ffi::init_angel_script_update_2(output);
        output
    }
}

// Online::MoveAngelScriptQueueForward
pub(crate) unsafe extern "C" fn online_move_angel_script_queue_forward(this: Ptr) {
    unsafe {
        ffi::queue_pop(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
        );
    }
}

// Online::MoveAngelStateQueueForward
pub(crate) unsafe extern "C" fn online_move_angel_state_queue_forward(this: Ptr) {
    unsafe {
        ffi::queue_pop(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
        );
    }
}

// Online::GetAngelScriptStates
pub(crate) unsafe extern "C" fn online_get_angel_script_states(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
        ) as i32)
            == (false as i32)
        {
            ffi::init_angel_script_update(
                output,
                ffi::queue_front(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
                ),
            );
            return output;
        }
        ffi::init_angel_script_update_2(output);
        output
    }
}

// Online::AddSyncState
pub(crate) unsafe extern "C" fn online_add_sync_state(this: Ptr, state: u32, data: Ptr) -> u32 {
    unsafe {
        let temp_2_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_angel_script_update)));
        let temp_2 = temp_2_storage.create(|dst| {
            ffi::init_angel_script_update_2(dst);
        });
        *temp_2.add(ANGEL_SCRIPT_UPDATE_STATE).cast::<u32>() = state;
        ffi::vector_assign(temp_2.add(ANGEL_SCRIPT_UPDATE_DATA), data);
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_STATE_PACKAGES_LOCK),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::angel_script_update_assign(
                ffi::unordered_map_at_3(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_STATE_PACKAGES),
                    tmp.put(state as i32),
                ),
                temp_2,
            );
        }
        state
    }
}

// Online::RegisterMPState
pub(crate) unsafe extern "C" fn online_register_mp_state(this: Ptr, state: Ptr) -> u32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_4(
                tmp.create(|dst| {
                    ffi::unordered_map_find_4(dst, this.add(ONLINE_STATES), state);
                }),
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_4(dst, this.add(ONLINE_STATES));
                }),
            )
        } {
            return *(ffi::unordered_map_at_4(this.add(ONLINE_STATES), state)).cast::<u32>();
        }
        *(ffi::unordered_map_at_4(this.add(ONLINE_STATES), state)).cast::<u32>() = {
            let place = this.add(ONLINE_NEXT_AVAILABLE_STATE_ID);
            let previous = *place.cast::<u32>();
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            previous
        };
        *(ffi::unordered_map_at_4(this.add(ONLINE_STATES), state)).cast::<u32>()
    }
}

// Online::SetTickperiod
pub(crate) unsafe extern "C" fn online_set_tickperiod(this: Ptr, tickperiod: Ptr) {
    unsafe {
        *this.add(ONLINE_TICK_PERIOD).cast::<u32>() = *tickperiod.cast::<u32>();
    }
}

// Online::IsActive
pub(crate) unsafe extern "C" fn online_is_active(this: Ptr) -> bool {
    unsafe {
        (ffi::online_is_hosting(this) || ffi::online_is_client(this))
            && (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL)
    }
}

// Online::IsHosting
pub(crate) unsafe extern "C" fn online_is_hosting(this: Ptr) -> bool {
    unsafe { ffi::atomic_as_multiplayer_mode(this.add(ONLINE_MODE)) == HOST }
}

// Online::IsAwaitingShutdown
pub(crate) unsafe extern "C" fn online_is_awaiting_shutdown(this: Ptr) -> bool {
    unsafe { ffi::atomic_as_multiplayer_mode(this.add(ONLINE_MODE)) == AWAITING_SHUTDOWN }
}

// Online::StartMultiplayer
pub(crate) unsafe extern "C" fn online_start_multiplayer(
    this: Ptr,
    multiplayer_mode: u8,
    adopting_world: bool,
) {
    unsafe { begin_session(this, multiplayer_mode, adopting_world, adopting_world) }
}

// A lobby needs a seat table before it needs any network transport. Replays
// also restore local lobbies and must never start a network worker for them.
pub(crate) unsafe fn begin_session(
    this: Ptr,
    multiplayer_mode: u8,
    adopting_world: bool,
    local: bool,
) {
    unsafe {
        screening::reset();
        if !adopting_world {
            ffi::online_clear_single_player(this);
        }
        ffi::online_close_host_browser(this);
        *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() = local;
        *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() = 4294967295u32;
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ONLINE_REMOTE_CUTSCENE_ACTIVE).cast::<bool>() = false;
        ffi::atomic_assign(this.add(ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST), false);
        ffi::map_clear_5(this.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        if view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).is_empty() {
            let profile_storage =
                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_local_lobby_profile)));
            let profile = profile_storage.create(|dst| {
                ffi::init_local_lobby_profile(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    profile.add(LOCAL_LOBBY_PROFILE_NAME),
                    tmp.create(|dst| {
                        ffi::online_utility_get_player_name(dst);
                    }),
                );
            }
            ffi::vector_push_back_6(this.add(ONLINE_LOCAL_LOBBY_PROFILES), profile);
        }
        if multiplayer_mode == CLIENT {
            *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = true;
        }
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            {
                crate::logging::Line::new(ERROR, b"__", b"regroup.cpp", 1137)
                    .bytes(b"Attempting to start multiplayer while the previous session is still valid!")
                    .newline();
            }
        }
        if !local && ffi::online_utility_has_active_incompatible_mods() {
            {
                crate::logging::Line::new(ERROR, b"__", b"regroup.cpp", 1142)
                    .bytes(b"Online multiplayer was enabled despite using unsupported mods, this might cause issues!")
                    .newline();
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(ERROR, b"__", b"regroup.cpp", 1143)
                    .bytes(b"Incompatible mods: ")
                    .text(tmp_5.create(|dst| {
                        ffi::online_utility_get_active_incompatible_mods_string(dst);
                    }))
                    .newline();
            }
        }
        if !adopting_world && !ffi::session_saves_loading() {
            ffi::session_mods_clear();
        }
        ffi::friendly_progression_new_session();
        ffi::player_sight_reset();
        ffi::pv_p_rules_reset();
        ffi::local_profiles_reset_lobby();
        ffi::map_clear_6(this.add(ONLINE_LOBBY_SLOTS));
        *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>() = MODE;
        *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>() = true;
        *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>() = true;
        if !ffi::online_single_player_run(this) {
            *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() = false;
        }
        *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() =
            ffi::new_online_session(local && !adopting_world && multiplayer_mode == HOST);
        *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = false;
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            *(ffi::map_at_6(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_HOST_SESSION_FLAGS),
                tmp_6.put(ALLOWSEDITOR),
            ))
            .cast::<bool>() = false;
        }
        ffi::atomic_assign_2(this.add(ONLINE_MODE), multiplayer_mode);
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            ffi::input_set_up_for_x_players(
                ffi::input_instance(),
                view::elements::<32>(tmp_7.create(|dst| {
                    ffi::online_local_lobby_names(dst, this);
                }))
                .len() as u32,
                true,
            );
        }
        let engine: Ptr = ffi::engine_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        let mpcachedir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let mpcachedir = {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            mpcachedir_storage.create(|dst| {
                ffi::std_add_3(
                    dst,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string_2(dst, ffi::global_write_path());
                    }),
                    tmp_9.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"multiplayercache/"));
                    }),
                );
            })
        };
        ffi::create_parent_dirs(mpcachedir);
        ffi::add_path(view::characters(mpcachedir).first, K_DATA_PATHS);
        if ffi::atomic_as_multiplayer_mode(this.add(ONLINE_MODE)) == HOST {
            // TODO this might never be true due to how we handle starting multiplayer now
            if ffi::engine_is_level_loaded(engine) && (ffi::engine_get_scene_graph(engine) != NULL)
            {
                ffi::online_remove_all_avatar_ids(this);
                ffi::online_add_free_avatars_ids(this);
                *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = true;
                // index 0 is probably not correct
                let sc: Ptr = ffi::engine_get_current_campaign(engine);
                if sc != NULL {
                    {
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign(
                            this.add(ONLINE_CAMPAIGN_ID),
                            tmp_10.create(|dst| {
                                ffi::scriptable_campaign_get_campaign_id(dst, sc);
                            }),
                        );
                    }
                } else {
                    ffi::basic_string_assign_3(this.add(ONLINE_CAMPAIGN_ID), c_text(c""));
                }
                // you can check with scenegraph
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        this.add(ONLINE_LEVEL_NAME),
                        tmp_11.create(|dst| {
                            ffi::path_get_original_path_str(dst, graph.add(SCENE_GRAPH_LEVEL_PATH));
                        }),
                    );
                }
            }
            // Assign mappings for input bindings.
            {
                let tmp_12 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                let range2: Ptr = tmp_12.create(|dst| {
                    ffi::input_get_all_available_bindings(dst, ffi::input_instance());
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::set_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::set_end(dst, range2);
                });
                while ffi::std_different_8(begin2, end2) {
                    {
                        let binding: Ptr = ffi::rb_tree_const_iterator_star(begin2);
                        {
                            {
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_assign_bind_id(
                                    this,
                                    tmp_13.create(|dst| {
                                        ffi::init_basic_string(dst, binding);
                                    }),
                                );
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next(begin2);
                }
            }
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
            .cast::<u32>() = 255i32 as u32;
            *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() = 256i32 as u32;
            {
                let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
                ffi::online_establish_peer_players(
                    this,
                    255i32 as u8,
                    tmp_14.create(|dst| {
                        ffi::online_local_lobby_names(dst, this);
                    }),
                );
            }
        }
        *engine.add(ENGINE_MENU_PAUSED).cast::<bool>() = false;
        ffi::engine_commit_pause(engine);
        *this.add(ONLINE_TICK_PERIOD).cast::<u32>() = 30i32 as u32;
        if !local {
            ffi::online_start_network_worker(this);
        }
    }
}

// Online::StartNetworkWorker
pub(crate) unsafe extern "C" fn online_start_network_worker(this: Ptr) {
    unsafe {
        ffi::transport_initialize(this.add(ONLINE_NET));
        if !crate::workers::NETWORK.joinable()
            && !crate::workers::NETWORK.start_owner(this, online_network_data_thread)
        {
            ffi::atomic_assign_2(this.add(ONLINE_MODE), AWAITING_SHUTDOWN);
        }
    }
}

// Online::StartHostingMultiplayer
pub(crate) unsafe extern "C" fn online_start_hosting_multiplayer(this: Ptr) {
    if screening::isolated() {
        return;
    }
    unsafe {
        if !ffi::online_is_active(this) {
            ffi::online_start_multiplayer(this, HOST);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_create_listen_socket_ip(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c""));
                    }),
                );
            }
        } else {
            if ffi::online_is_hosting(this) && *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() {
                // A busy port must leave the private lobby offline.
                let start_worker = !crate::workers::NETWORK.joinable();
                if start_worker {
                    ffi::transport_initialize(this.add(ONLINE_NET));
                }
                let mut socket: u8 = {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::transport_create_listen_socket_ip(
                        this.add(ONLINE_NET),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c""));
                        }),
                    )
                };
                if (socket as i32) != 0i32 {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_3.create(|dst| {
                            ffi::unordered_set_insert(
                                dst,
                                this.add(ONLINE_LISTEN_SOCKETS),
                                (&raw mut socket).cast::<u8>(),
                            );
                        });
                    }
                    *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() = false;
                    if this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>().read() {
                        crate::profiles::forget_solo();
                        this.add(ONLINE_SINGLE_PLAYER_RUN)
                            .cast::<bool>()
                            .write(false);
                    }
                    if start_worker
                        && !crate::workers::NETWORK.start_owner(this, online_network_data_thread)
                    {
                        ffi::atomic_assign_2(this.add(ONLINE_MODE), AWAITING_SHUTDOWN);
                    }
                } else if start_worker {
                    ffi::transport_dispose(this.add(ONLINE_NET));
                }
            }
        }
    }
}

// Online::PerformLevelChangeCleanUp
pub(crate) unsafe extern "C" fn online_perform_level_change_clean_up(this: Ptr) {
    unsafe {
        *this.add(ONLINE_LOADING).cast::<bool>() = true;
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let player: Ptr = ffi::node_iterator_star(begin2);
                        {
                            *player
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>() = 1i32.wrapping_neg();
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_STATE_PACKAGES_LOCK),
            );
        });
        ffi::unordered_map_clear_8(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_STATE_PACKAGES),
        );
    }
}

// Online::GetPeers
pub(crate) unsafe extern "C" fn online_get_peers(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        ffi::init_vector_9(
            output,
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_CONNECTED_PEERS),
        );
        output
    }
}

// Online::GetPeerFromConnection
pub(crate) unsafe extern "C" fn online_get_peer_from_connection(this: Ptr, conn_id: u8) -> Ptr {
    unsafe {
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connected_peer: Ptr = view::cursor(begin1);
                    {
                        if (*connected_peer.add(PEER_CONN_ID).cast::<u8>() as i32)
                            == (conn_id as i32)
                        {
                            return connected_peer;
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
        NULL
    }
}

// Online::GetPeerFromID
pub(crate) unsafe extern "C" fn online_get_peer_from_id(this: Ptr, peer_id: u8) -> Ptr {
    unsafe {
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connected_peer: Ptr = view::cursor(begin1);
                    {
                        if (*connected_peer.add(PEER_PEER_ID).cast::<u8>() as i32)
                            == (peer_id as i32)
                        {
                            return connected_peer;
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
        NULL
    }
}

// Online::GetPeerIt
pub(crate) unsafe extern "C" fn online_get_peer_it(this: Ptr, conn_id: u8) -> Ptr {
    unsafe {
        let session = this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS))
            .find(|entry| entry.add(PEER_CONN_ID).read() == conn_id)
    }
}

// Online::QueueStopMultiplayer
pub(crate) unsafe extern "C" fn online_queue_stop_multiplayer(this: Ptr, transport_lost: bool) {
    unsafe {
        ffi::atomic_assign(
            this.add(ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST),
            transport_lost,
        );
        // Explicit Leave/Cancel also cancels a handoff while it is temporarily
        // between sessions. It must not be mistaken for a recoverable link loss.
        if !transport_lost {
            ffi::online_on_lobby_session_stopping(this);
        }
        let mut expected: u8 = ffi::atomic_load(this.add(ONLINE_MODE));
        'cycle_1: while (expected == HOST) || (expected == CLIENT) {
            if ffi::atomic_compare_exchange_weak(
                this.add(ONLINE_MODE),
                (&raw mut expected).cast::<u8>(),
                AWAITING_SHUTDOWN,
            ) {
                break 'cycle_1;
            }
        }
    }
}

// Online::StopMultiplayer
pub(crate) unsafe extern "C" fn online_stop_multiplayer(this: Ptr) {
    unsafe { stop_multiplayer(this, true) }
}

// A menu-linked simulation is dismantled inside an existing UI transition.
// Issuing another callback there would pop the multiplayer menu as well.
pub(crate) unsafe fn stop_multiplayer(this: Ptr, return_to_main: bool) {
    super::escorts::reset();
    crate::timeline::local_world(false);
    unsafe {
        ffi::online_clear_single_player(this);
        ffi::player_sight_reset();
        ffi::pv_p_rules_reset();
        super::host_directory::directory::cancel(this.addr());
        ffi::basic_string_clear(this.add(ONLINE_DIRECT_ADDRESS));
        ffi::atomic_assign(this.add(ONLINE_DIRECT_ALTERNATIVE), false);
        ffi::atomic_assign(this.add(ONLINE_RETRY_DIRECT), false);
        ffi::session_mods_clear();
        ffi::session_saves_leave_lobby();
        *this.add(ONLINE_REMOTE_LOBBY_SAVE_SLOT).cast::<i32>() = 1i32.wrapping_neg();
        ffi::online_on_lobby_session_stopping(this);
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = false;
        *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() = false;
        *this.add(ONLINE_REMOTE_CUTSCENE_ACTIVE).cast::<bool>() = false;
        ffi::map_clear_5(this.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        if ffi::online_is_active(this)
            || (ffi::atomic_as_multiplayer_mode(this.add(ONLINE_MODE)) == AWAITING_SHUTDOWN)
        {
            ffi::atomic_assign_2(this.add(ONLINE_MODE), CLEAN_UP);
            // The worker may still be finishing a callback or a receive/send pass.
            // Stop it before closing its handles or touching script-owned objects
            // and session queues. Cancel used to dismantle these underneath it.
            let had_transport = !screening::isolated() && crate::workers::NETWORK.join();
            screening::reset();
            // Connection IDs may be reused by the next attempt. Delayed packets
            // from the cancelled session must never be delivered to that attempt.
            ffi::deque_clear(this.add(ONLINE_NET_SIM_QUEUE));
            {
                let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
                let _guard = guard_storage.create(|dst| {
                    ffi::init_lock_guard(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                    );
                });
                {
                    let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS);
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range2).first);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range2).last);
                    });
                    while view::cursor(begin2) != view::cursor(end2) {
                        {
                            let it: Ptr = view::cursor(begin2);
                            {
                                // We kill the connection on the socket directly, we no longer want to keep track of any connection changes
                                // We can't call CloseConnectionImmediate here, as it modifies the array we are iterating over and uses the same lock
                                ffi::transport_close_connection(
                                    this.add(ONLINE_NET),
                                    *it.add(PEER_CONN_ID).cast::<u8>(),
                                    HOST_STOPPED_HOSTING,
                                );
                            }
                        }
                        view::advance_cursor(begin2, 152);
                    }
                }
                ffi::vector_clear_7(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS),
                );
                ffi::online_stop_listening(this);
                // Overgrowth Online: a connection still being made (the player
                // cancelled, or it never answered) is closed too; it went on forever
                if *this.add(ONLINE_HAS_PENDING_CONNECTION).cast::<bool>() {
                    ffi::transport_close_connection(
                        this.add(ONLINE_NET),
                        *this.add(ONLINE_PENDING_CONNECTION).cast::<u8>(),
                        DISCONNECTED,
                    );
                    *this.add(ONLINE_HAS_PENDING_CONNECTION).cast::<bool>() = false;
                }
            }
            // Also retire direct-IP greetings that never became gameplay peers.
            // The migration listener and handoff probes have their own lifetime.
            if had_transport {
                ffi::transport_dispose(this.add(ONLINE_NET));
            }
            // Clear up on the fly
            let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            if graph != NULL {
                let objects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let objects = objects_storage.create(|dst| {
                    ffi::scene_graph_get_objects_of_type(dst, graph, MOVEMENT_OBJECT);
                });
                {
                    let range3: Ptr = objects;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let it_2: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                if *it_2.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() {
                                    let removed_id: i32 = ffi::object_get_id(it_2);
                                    ffi::map_editor_remove_object(
                                        *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                        it_2,
                                        graph,
                                        true,
                                    );
                                    ffi::online_de_register_host_client_id_translation(
                                        this, removed_id,
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            *this.add(ONLINE_NEXT_AVAILABLE_STATE_ID).cast::<u32>() = 1i32 as u32;
            *this.add(ONLINE_NEXT_FREE_PEER_ID).cast::<u8>() = 1i32 as u8;
            *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = false;
            *this.add(ONLINE_LOADING).cast::<bool>() = false;
            *this.add(ONLINE_P2P_SOCKETS_ACTIVE).cast::<bool>() = false;
            ffi::vector_clear_2(this.add(ONLINE_HELD_HITS));
            if return_to_main
                && (*ffi::engine_instance()
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    != (K_ENGINE_SCRIPTABLE_UI_STATE as i32)
            {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::engine_scriptable_ui_callback(
                        ffi::engine_instance(),
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"back_to_main_menu"));
                        }),
                    );
                }
            }
            ffi::atomic_assign_2(this.add(ONLINE_MODE), NO_MULTIPLAYER);
            ffi::delete_online_session(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>());
            *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() = NULL;
        }
    }
}

// Online::IsLocalAvatar
pub(crate) unsafe extern "C" fn online_is_local_avatar(this: Ptr, avatar_id: i32) -> bool {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            // Everything is local when playing offline
            return true;
        }
        // Handed to a machine for a throw, choke or drag (Overgrowth Online)
        let ov_storage = std::pin::pin!(Storage::<8>::new(None));
        let ov = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ov_storage.create(|dst| {
                ffi::unordered_map_find_5(
                    dst,
                    this.add(ONLINE_OWNER_OVERRIDES),
                    tmp.put(ffi::online_get_original_id(this, avatar_id)),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_5(
                ov,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_5(dst, this.add(ONLINE_OWNER_OVERRIDES));
                }),
            )
        } {
            return *ffi::node_const_iterator_get_2(ov)
                .add(PAIR_SECOND_11)
                .add(OWNER_OVERRIDE_ENTRY_OWNER)
                .cast::<u32>()
                == *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>();
        }
        // Is this avatar controlled by a playerstate? If yes, is it us?
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if *it
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>()
                            == avatar_id
                        {
                            return (*it.add(PAIR_SECOND_2).add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                as i32)
                                == (ffi::online_local_peer_id(this) as i32);
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        // As a host, everything not convered in a playerstate is local
        // As a client, everything not controlled by us playerstate is remote
        ffi::online_is_hosting(this)
    }
}

// Online::TestSendMalformed
pub(crate) unsafe extern "C" fn online_test_send_malformed(this: Ptr, mode: i32) {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            return;
        }
        let mut conn: u8 = 0u8;
        {
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                );
            });
            if view::elements::<152>(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS),
            )
            .is_empty()
            {
                return;
            }
            conn = *((view::elements::<152>(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS),
            )
            .get(0i32 as u64))
            .add(PEER_CONN_ID))
            .cast::<u8>();
        }
        let raw_value_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let raw_value = raw_value_storage.create(|dst| {
            ffi::init_vector_10(dst);
        });
        let buf_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let buf = buf_storage.create(|dst| {
            ffi::init_vector_10(dst);
        });
        if mode == 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                ffi::vector_assign_2(raw_value, 64i32 as u64, tmp.put(171i32 as i8));
            }
        } else {
            if mode == 1i32 {
                let junk_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                let junk = {
                    let tmp_2 = std::pin::pin!(Storage::<1>::new(None));
                    junk_storage.create(|dst| {
                        ffi::init_vector_11(dst, 40i32 as u64, tmp_2.put(120i8));
                    })
                };
                let n: u64 =
                    ffi::online_compress_data(this, buf, view::elements::<1>(junk).read_slice());
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::vector_assign_3(
                        raw_value,
                        tmp_3.create(|dst| {
                            view::set_pointer(dst, view::elements::<1>(buf).first);
                        }),
                        tmp_5.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::cursor(tmp_4.create(|dst| {
                                    view::set_pointer(dst, view::elements::<1>(buf).first);
                                }))
                                .wrapping_offset(((n as i64) as isize).wrapping_mul(1)),
                            );
                        }),
                    );
                }
            } else {
                let bad = wire::Writer::object().packet(if mode == 2 { 100 } else { -5 });
                let n_2 = ffi::online_compress_data(this, buf, bad.bytes());
                {
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::vector_assign_3(
                        raw_value,
                        tmp_6.create(|dst| {
                            view::set_pointer(dst, view::elements::<1>(buf).first);
                        }),
                        tmp_8.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::cursor(tmp_7.create(|dst| {
                                    view::set_pointer(dst, view::elements::<1>(buf).first);
                                }))
                                .wrapping_offset(((n_2 as i64) as isize).wrapping_mul(1)),
                            );
                        }),
                    );
                }
            }
        }
        ffi::online_send_message_to_connection(
            this,
            conn,
            view::elements::<1>(raw_value).first,
            view::elements::<1>(raw_value).len() as u32,
            true,
            true,
        );
    }
}

// Online::PeerMayChange
pub(crate) unsafe extern "C" fn online_peer_may_change(this: Ptr, from: u8, id: i32) -> bool {
    unsafe {
        if (!ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL))
            || ((from as u32)
                == *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>())
        {
            return true;
        }
        if (*this.add(ONLINE_BUILD_SESSION).cast::<bool>()
            && ffi::online_is_builder(this, ffi::online_api_player_id(this, from)))
            && !ffi::online_is_player_character(this, id)
        {
            // (a builder in a build session: anything but a player's character, or what another builder holds)
            return !(ffi::online_claimed_by_other(
                this,
                ffi::online_get_original_id(this, id),
                ffi::online_api_player_id(this, from),
            ));
        }
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        if o == NULL {
            return false;
        }
        if (ffi::object_get_type(o) as i32) == (ITEM_OBJECT as i32) {
            let holder: i32 = ffi::item_object_held_by_whom(o);
            return (holder != 1i32.wrapping_neg())
                && (ffi::online_get_avatar_owner(this, holder) == (from as u32));
        }
        ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32))
            && (ffi::online_get_avatar_owner(this, id) == (from as u32))
    }
}

// Online::HostOnlyMessage

// What only the host sends: the world, the session, the players' states
pub(crate) unsafe extern "C" fn online_host_only_message(_this: Ptr, type_value: u16) -> bool {
    delivery::host_only(type_value)
}

// Online::IsPlayerCharacter
pub(crate) unsafe extern "C" fn online_is_player_character(this: Ptr, id: i32) -> bool {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            return false;
        }
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if *it
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>()
                            == id
                        {
                            return true;
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        false
    }
}

// Online::GetAvatarOwner
pub(crate) unsafe extern "C" fn online_get_avatar_owner(this: Ptr, avatar_id: i32) -> u32 {
    unsafe {
        let ov_storage = std::pin::pin!(Storage::<8>::new(None));
        let ov = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ov_storage.create(|dst| {
                ffi::unordered_map_find_5(
                    dst,
                    this.add(ONLINE_OWNER_OVERRIDES),
                    tmp.put(ffi::online_get_original_id(this, avatar_id)),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_5(
                ov,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_5(dst, this.add(ONLINE_OWNER_OVERRIDES));
                }),
            )
        } {
            return *ffi::node_const_iterator_get_2(ov)
                .add(PAIR_SECOND_11)
                .add(OWNER_OVERRIDE_ENTRY_OWNER)
                .cast::<u32>();
        }
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let it: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if *it
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == avatar_id
                            {
                                return *it.add(PAIR_SECOND_2).add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                    as u32;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        // Not a player's character: the host's (NPCs, free avatars)
        if ffi::online_is_hosting(this) && (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL)
        {
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>()
        } else {
            0i32 as u32
        }
    }
}

// Online::StreamCharacters
pub(crate) unsafe extern "C" fn online_stream_characters(this: Ptr, sg: Ptr) {
    unsafe {
        if (*this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>()
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            super::impacts::reset();
            ffi::unordered_map_clear_4(this.add(ONLINE_STREAM_LATEST));
            ffi::map_clear_2(this.add(ONLINE_STREAM_SENT));
            ffi::unordered_map_clear_5(this.add(ONLINE_STREAM_OWNED));
            ffi::unordered_map_clear_2(this.add(ONLINE_OWNER_OVERRIDES));
            ffi::unordered_map_clear_3(this.add(ONLINE_HANDED_BACK_MS));
            return;
        }
        let now: f64 = ffi::online_clock_ms();
        let me: u32 = *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
            .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
        .cast::<u32>();
        let urgent = capture::records(this, sg, me, now);
        send::characters(this, sg, &urgent, now);
    }
}

// Online::ReceiveSnapshots
pub(crate) unsafe extern "C" fn online_receive_snapshots(
    this: Ptr,
    from: u8,
    data: Ptr,
    size: u64,
) {
    unsafe { receive::packet(this, from, data, size as usize) }
}

// Online::SendToOwnerOf

// Overgrowth Online, Phase 4: a message about a character goes to the machine
// that runs it. A client sends to the host; the host forwards what it doesn't
// run to that player's connection. (Inside message handling the peers lock
// is already held.)
pub(crate) unsafe extern "C" fn online_send_to_owner_of(
    this: Ptr,
    id: i32,
    ref_value: Ptr,
    peers_locked: bool,
) {
    unsafe {
        if !ffi::online_is_active(this) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            return;
        }
        if ffi::online_is_client(this) {
            ffi::online_send_13(this, ref_value);
            return;
        }
        let owner: u32 = ffi::online_get_avatar_owner(this, id);
        if owner
            == *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
            .cast::<u32>()
        {
            return;
        }
        let mut conn: u8 = 0i32 as u8;
        let mut found: bool = false;
        {
            let guard_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_unique_lock)));
            let guard = {
                guard_storage.create(|dst| {
                    ffi::init_unique_lock(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                    );
                })
            };
            if !peers_locked {
                ffi::unique_lock_lock(guard);
            }
            {
                let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let peer: Ptr = view::cursor(begin1);
                        {
                            if (*peer.add(PEER_PEER_ID).cast::<u8>() as u32) == owner {
                                conn = *peer.add(PEER_CONN_ID).cast::<u8>();
                                found = true;
                            }
                        }
                    }
                    view::advance_cursor(begin1, 152);
                }
            }
        }
        if found {
            ffi::online_send_to_5(this, conn, ref_value);
        }
    }
}

// Online::IsBuilder
pub(crate) unsafe extern "C" fn online_is_builder(this: Ptr, mut player: i32) -> bool {
    unsafe {
        if !ffi::online_is_active(this) {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            (player == 0i32)
                || (view::cursor(tmp_3.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(this.add(ONLINE_BUILDERS)).first,
                            );
                        }),
                        tmp_2.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(this.add(ONLINE_BUILDERS)).last,
                            );
                        }),
                        (&raw mut player).cast::<u8>(),
                    );
                })) != view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(this.add(ONLINE_BUILDERS)).last);
                })))
        }
    }
}

// Online::MayUseEditor
pub(crate) unsafe extern "C" fn online_may_use_editor(this: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_active(this) || ffi::online_is_hosting(this) {
            return true;
        }
        *this.add(ONLINE_BUILD_SESSION).cast::<bool>()
            && ffi::online_is_builder(this, ffi::online_own_api_player_id(this))
    }
}

// Online::SetBuildSession

// guests' editors (Engine: MayUseEditor)
pub(crate) unsafe extern "C" fn online_set_build_session(this: Ptr, on: bool) {
    unsafe {
        if !ffi::online_is_hosting(this)
            || ((on as i32) == (*this.add(ONLINE_BUILD_SESSION).cast::<bool>() as i32))
        {
            return;
        }
        *this.add(ONLINE_BUILD_SESSION).cast::<bool>() = on;
        *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
        if !on {
            ffi::online_flush_edit_tallies(this, true);
            ffi::online_set_time_frozen(this, false);
        }
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 1898)
                .bytes(b"Overgrowth Online editing: building ")
                .c_string(if on {
                    c_text(c"allowed")
                } else {
                    c_text(c"off")
                })
                .bytes(b" in this session")
                .newline();
        }
    }
}

// Online::SetTimeFrozen

// Freeze time: the session paused for everyone (builders' editors work on)
pub(crate) unsafe extern "C" fn online_set_time_frozen(this: Ptr, on: bool) {
    unsafe {
        if !ffi::online_is_hosting(this) {
            return;
        }
        ffi::set_clear(this.add(ONLINE_MENU_PAUSERS));
        if (on as i32) == (*this.add(ONLINE_TIME_FROZEN).cast::<bool>() as i32) {
            return;
        }
        *this.add(ONLINE_TIME_FROZEN).cast::<bool>() = on;
        *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
        ffi::engine_commit_pause(ffi::engine_instance());
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 1911)
                .bytes(b"Overgrowth Online editing: time ")
                .c_string(if on {
                    c_text(c"frozen")
                } else {
                    c_text(c"runs again")
                })
                .newline();
        }
    }
}

// Online::ReleaseMenuPause
pub(crate) unsafe extern "C" fn online_release_menu_pause(this: Ptr, mut player: u32) {
    unsafe {
        if (ffi::set_erase(
            this.add(ONLINE_MENU_PAUSERS),
            (&raw mut player).cast::<u8>(),
        ) != 0u64)
            && ffi::set_empty(this.add(ONLINE_MENU_PAUSERS))
        {
            ffi::online_set_time_frozen(this, false);
        }
    }
}

// Online::RestartLevel
pub(crate) unsafe extern "C" fn online_restart_level(this: Ptr, sg: Ptr) {
    unsafe {
        if (!ffi::online_is_hosting(this) || (sg == NULL))
            || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL)
        {
            return;
        }
        ffi::online_flush_edit_tallies(this, true);
        ffi::online_maybe_rebuild_nav_mesh(this, sg);
        *this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>() = ffi::online_clock_ms() + 1000.0f64;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"reset"));
                }),
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 1926)
                .bytes(b"Overgrowth Online editing: the level restarted")
                .newline();
        }
    }
}

// Online::NavMeshOutOfDate
pub(crate) unsafe extern "C" fn online_nav_mesh_out_of_date(this: Ptr, sg: Ptr) -> bool {
    unsafe {
        if ((sg == NULL) || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL))
            || ((ffi::scene_graph_get_nav_mesh(sg) == NULL)
                && !(*(((*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                    .add(LEVEL_NAV_MESH_PARAMETERS))
                .add(NAV_MESH_PARAMETERS_GENERATE))
                .cast::<bool>()))
        {
            return false;
        }
        (*this
            .add(ONLINE_EDIT_SYNC)
            .add(EDIT_SYNC_BATCHES_SENT)
            .cast::<i32>())
        .wrapping_add(
            *this
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_BATCHES_APPLIED)
                .cast::<i32>(),
        ) != *this.add(ONLINE_NAV_MARK).cast::<i32>()
    }
}

// Online::EditorKeyPressed

// F1 in a session: the editor opens or closes here only (the game runs on). A guest's refused F1
// says why
pub(crate) unsafe extern "C" fn online_editor_key_pressed(this: Ptr, open: bool, done: bool) {
    unsafe {
        if ((!ffi::online_is_active(this) || ffi::online_is_hosting(this)) || !open) || done {
            return;
        }
        let host_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let host = host_storage.create(|dst| {
            ffi::online_api_player_name(dst, this, 0i32);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                host,
                if view::characters(host).is_empty() {
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"the host"));
                    })
                } else {
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, host);
                    })
                },
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_hint(
                this,
                if !(*this.add(ONLINE_BUILD_SESSION).cast::<bool>()) {
                    tmp_5.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"Building is off in this session ("),
                                        );
                                    }),
                                    host,
                                );
                            }),
                            c_text(c" turns it on)"),
                        );
                    })
                } else {
                    tmp_7.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::std_add_5(dst, c_text(c"You can't build: "), host);
                            }),
                            c_text(c" decides who builds"),
                        );
                    })
                },
            );
        }
    }
}

// Online::Hint
pub(crate) unsafe extern "C" fn online_hint(this: Ptr, text: Ptr) {
    unsafe {
        if (ffi::online_clock_ms() - *this.add(ONLINE_LAST_HINT_MS).cast::<f64>()) < 1500.0f64 {
            return;
        }
        *this.add(ONLINE_LAST_HINT_MS).cast::<f64>() = ffi::online_clock_ms();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_add_local_chat_message(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, text);
                }),
            );
        }
    }
}

// Online::SessionBanner
pub(crate) unsafe extern "C" fn online_session_banner(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if !ffi::online_is_active(this) || !(*this.add(ONLINE_BUILD_SESSION).cast::<bool>()) {
            ffi::init_basic_string_2(output, c_text(c""));
            return output;
        }
        let k_sep: Ptr = c_text(c"     |     ");
        let host_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let host = host_storage.create(|dst| {
            ffi::online_api_player_name(dst, this, 0i32);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                host,
                if view::characters(host).is_empty() {
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"the host"));
                    })
                } else {
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, host);
                    })
                },
            );
        }
        let editor_open: bool = (*ffi::engine_instance()
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_EDITOR_LEVEL_STATE as i32);
        let editor_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let editor = editor_storage.create(|dst| {
            ffi::init_basic_string_2(
                dst,
                if editor_open {
                    c_text(c"F1: close the editor")
                } else {
                    c_text(c"F1: open the editor")
                },
            );
        });
        if ffi::online_is_hosting(this) {
            let mut guests: i32 = 0i32;
            {
                let range2: Ptr = this.add(ONLINE_BUILDERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let player: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            guests = guests.wrapping_add(if player > 0i32 { 1i32 } else { 0i32 });
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            let who_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let who = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                who_storage.create(|dst| {
                    (if guests == 0i32 {
                        ffi::init_basic_string_2(dst, c_text(c"only you build"))
                    } else {
                        if guests == 1i32 {
                            ffi::init_basic_string_2(dst, c_text(c"1 guest builds"))
                        } else {
                            ffi::std_add_2(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::std_to_string(dst, guests);
                                }),
                                c_text(c" guests build"),
                            )
                        }
                    });
                })
            };
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add_4(
                    output,
                     tmp_11.create(|dst|{
                        ffi::std_add_2(
                            dst,
                             tmp_10.create(|dst|{
                                ffi::std_add_2(
                                    dst,
                                     tmp_9.create(|dst|{
                                        ffi::std_add_2(
                                            dst,
                                             tmp_8.create(|dst|{
                                                ffi::std_add_2(
                                                    dst,
                                                     tmp_7.create(|dst|{
                                                        ffi::std_add_2(
                                                            dst,
                                                             tmp_6.create(|dst|{
                                                                ffi::std_add_4(
                                                                    dst,
                                                                     tmp_5.create(|dst|{
                                                                        ffi::std_add_2(
                                                                            dst,
                                                                             tmp_4.create(|dst|{ffi::init_basic_string_2(dst, c_text(c"BUILD SESSION"));}),
                                                                             k_sep
                                                                        );
                                                                    }),
                                                                     editor
                                                                );
                                                            }),
                                                             k_sep
                                                        );
                                                    }),
                                                     c_text(c"Ctrl+S: save")
                                                );
                                            }),
                                             k_sep
                                        );
                                    }),
                                     if *this.add(ONLINE_TIME_FROZEN).cast::<bool>() {c_text(c"TIME FROZEN")} else {c_text(c"time runs")}
                                );
                            }),
                             k_sep
                        );
                    }),
                     who
                );
                return output;
            }
        }
        let time_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let time = time_storage.create(|dst| {
            (if *this.add(ONLINE_TIME_FROZEN).cast::<bool>() {
                ffi::std_add_5(dst, c_text(c"TIME FROZEN by "), host)
            } else {
                ffi::init_basic_string_2(dst, c_text(c"time runs"))
            });
        });
        if !(ffi::online_is_builder(this, ffi::online_own_api_player_id(this))) {
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add_4(
                    output,
                    tmp_16.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_15.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_14.create(|dst| {
                                        ffi::std_add_4(
                                            dst,
                                            tmp_13.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_12.create(|dst| {
                                                        ffi::std_add_5(
                                                            dst,
                                                            c_text(c"BUILD SESSION with "),
                                                            host,
                                                        );
                                                    }),
                                                    k_sep,
                                                );
                                            }),
                                            host,
                                        );
                                    }),
                                    c_text(c" decides who builds"),
                                );
                            }),
                            k_sep,
                        );
                    }),
                    time,
                );
                return output;
            }
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_4(
                output,
                 tmp_24.create(|dst|{
                    ffi::std_add_2(
                        dst,
                         tmp_23.create(|dst|{
                            ffi::std_add_2(
                                dst,
                                 tmp_22.create(|dst|{
                                    ffi::std_add_4(
                                        dst,
                                         tmp_21.create(|dst|{
                                            ffi::std_add_2(
                                                dst,
                                                 tmp_20.create(|dst|{
                                                    ffi::std_add_2(
                                                        dst,
                                                         tmp_19.create(|dst|{
                                                            ffi::std_add_4(
                                                                dst,
                                                                 tmp_18.create(|dst|{
                                                                    ffi::std_add_2(
                                                                        dst,
                                                                         tmp_17.create(|dst|{
                                                                            ffi::std_add_5(dst, c_text(c"BUILD SESSION with "), host);
                                                                        }),
                                                                         k_sep
                                                                    );
                                                                }),
                                                                 editor
                                                            );
                                                        }),
                                                         k_sep
                                                    );
                                                }),
                                                 c_text(c"Ctrl+S: ask ")
                                            );
                                        }),
                                         host
                                    );
                                }),
                                 c_text(c" to save")
                            );
                        }),
                         k_sep
                    );
                }),
                 time
            );
            output
        }
    }
}

// Online::SetBuilder
pub(crate) unsafe extern "C" fn online_set_builder(this: Ptr, mut player: i32, on: bool) {
    unsafe {
        if !ffi::online_is_hosting(this) || (player <= 0i32) {
            return;
        }
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            found_storage.create(|dst| {
                ffi::std_find_2(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(ONLINE_BUILDERS)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(this.add(ONLINE_BUILDERS)).last);
                    }),
                    (&raw mut player).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            on && (view::cursor(found)
                == view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(this.add(ONLINE_BUILDERS)).last);
                })))
        } {
            ffi::vector_push_back_10(this.add(ONLINE_BUILDERS), (&raw mut player).cast::<u8>());
        } else {
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                !on && (view::cursor(found)
                    != view::cursor(tmp_4.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(this.add(ONLINE_BUILDERS)).last);
                    })))
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_6.create(|dst| {
                        ffi::vector_erase_4(
                            dst,
                            this.add(ONLINE_BUILDERS),
                            tmp_5.create(|dst| {
                                ffi::init_normal_iterator(dst, found);
                            }),
                        );
                    });
                }
            } else {
                return;
            }
        }
        *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 1993)
                .bytes(b"Overgrowth Online editing: player ")
                .number((player) as i32)
                .c_string(if on {
                    c_text(c" may build")
                } else {
                    c_text(c" may not build")
                })
                .newline();
        }
    }
}

// Online::ReceiveBuildState
pub(crate) unsafe extern "C" fn online_receive_build_state(
    this: Ptr,
    building: bool,
    builders: Ptr,
    saved_ago: i32,
    autosaved_ago: i32,
    unsaved: i32,
    frozen: bool,
) {
    unsafe {
        let mut me: i32 = ffi::online_own_api_player_id(this);
        let builder: bool = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(tmp_3.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(builders).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(builders).last);
                    }),
                    (&raw mut me).cast::<u8>(),
                );
            })) != view::cursor(tmp_4.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(builders).last);
            }))
        };
        let session_changed: bool =
            (building as i32) != (*this.add(ONLINE_BUILD_SESSION).cast::<bool>() as i32);
        ffi::vector_assign_5(this.add(ONLINE_BUILDERS), builders);
        *this.add(ONLINE_BUILD_SESSION).cast::<bool>() = building;
        if !(*this.add(ONLINE_BUILD_STATE_SEEN).cast::<bool>()) && building {
            let host_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let host = host_storage.create(|dst| {
                ffi::online_api_player_name(dst, this, 0i32);
            });
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    host,
                    if view::characters(host).is_empty() {
                        tmp_5.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"the host"));
                        })
                    } else {
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, host);
                        })
                    },
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_add_local_chat_message(
                    this,
                     tmp_11.create(|dst|{
                        ffi::std_add_3(
                            dst,
                             tmp_8.create(|dst|{
                                ffi::std_add_2(
                                    dst,
                                     tmp_7.create(|dst|{ffi::std_add_5(dst, c_text(c"You joined "), host);}),
                                     c_text(c"'s build session: ")
                                );
                            }),
                             if builder {
                                tmp_9.create(|dst|{
                                    ffi::init_basic_string_2(
                                        dst,
                                         c_text(c"F1 opens the editor; the game runs on while anyone builds")
                                    );
                                })
                            } else {
                                tmp_10.create(|dst|{
                                    ffi::std_add_6(dst, host, c_text(c" decides who builds"));
                                })
                            }
                        );
                    })
                );
            }
        }
        *this.add(ONLINE_BUILD_STATE_SEEN).cast::<bool>() = true;
        *this.add(ONLINE_GUEST_SAVED_AGO).cast::<i32>() = saved_ago;
        *this.add(ONLINE_GUEST_AUTOSAVED_AGO).cast::<i32>() = autosaved_ago;
        *this.add(ONLINE_GUEST_UNSAVED).cast::<i32>() = unsaved;
        *this.add(ONLINE_GUEST_SAVE_STATE_MS).cast::<f64>() = ffi::online_clock_ms();
        if (frozen as i32) != (*this.add(ONLINE_TIME_FROZEN).cast::<bool>() as i32) {
            *this.add(ONLINE_TIME_FROZEN).cast::<bool>() = frozen;
            ffi::engine_commit_pause(ffi::engine_instance());
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2016)
                    .bytes(b"Overgrowth Online editing: the host ")
                    .c_string(if frozen {
                        c_text(c"froze time")
                    } else {
                        c_text(c"let time run again")
                    })
                    .newline();
            }
        }
        if session_changed {
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2019)
                    .bytes(b"Overgrowth Online editing: the host ")
                    .c_string(if building {
                        c_text(c"allows building")
                    } else {
                        c_text(c"turned building off")
                    })
                    .newline();
            }
        }
    }
}

// Online::SendEditBatch
pub(crate) unsafe extern "C" fn online_send_edit_batch(this: Ptr, origin: i32, blob: Ptr, to: i32) {
    unsafe {
        if !ffi::online_is_active(this) || view::characters(blob).is_empty() {
            return;
        }
        if ffi::online_is_client(this) || (to == 1i32.wrapping_neg()) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_14(
                    this,
                    origin,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, blob);
                    }),
                );
            }
            return;
        }
        let ref_value_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
        let ref_value = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::online_message_handler_template_create_2(
                    dst,
                    ffi::global_message_handler(),
                    origin,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, blob);
                    }),
                );
            })
        };
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let peer: Ptr = view::cursor(begin1);
                    {
                        if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32) == to {
                            ffi::online_send_to_5(
                                this,
                                *peer.add(PEER_CONN_ID).cast::<u8>(),
                                ref_value,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::LinkEditedObject
pub(crate) unsafe extern "C" fn online_link_edited_object(
    this: Ptr,
    mut host: i32,
    mut local: i32,
) {
    unsafe {
        let common_storage = std::pin::pin!(Storage::<8>::new(None));
        let common = common_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_COMMON_ID),
                (&raw mut local).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                common,
                tmp.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_COMMON_ID));
                }),
            ) && (*ffi::node_iterator_get(common)
                .add(PAIR_SECOND)
                .cast::<i32>()
                != host)
        } {
            let object_storage = std::pin::pin!(Storage::<8>::new(None));
            let object = object_storage.create(|dst| {
                ffi::unordered_map_find(
                    dst,
                    this.add(ONLINE_TO_OBJECT_ID),
                    ffi::node_iterator_get(common).add(PAIR_SECOND),
                );
            });
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different(
                    object,
                    tmp_2.create(|dst| {
                        ffi::unordered_map_end(dst, this.add(ONLINE_TO_OBJECT_ID));
                    }),
                ) && (*ffi::node_iterator_get(object)
                    .add(PAIR_SECOND)
                    .cast::<i32>()
                    == local)
            } {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_4.create(|dst| {
                        ffi::unordered_map_erase_2(
                            dst,
                            this.add(ONLINE_TO_OBJECT_ID),
                            tmp_3.create(|dst| {
                                copy_bytes(object, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
        let object_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let object_2 = object_2_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_OBJECT_ID),
                (&raw mut host).cast::<u8>(),
            );
        });
        if {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                object_2,
                tmp_5.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_OBJECT_ID));
                }),
            ) && (*ffi::node_iterator_get(object_2)
                .add(PAIR_SECOND)
                .cast::<i32>()
                != local)
        } {
            let stale_storage = std::pin::pin!(Storage::<8>::new(None));
            let stale = stale_storage.create(|dst| {
                ffi::unordered_map_find(
                    dst,
                    this.add(ONLINE_TO_COMMON_ID),
                    ffi::node_iterator_get(object_2).add(PAIR_SECOND),
                );
            });
            if {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different(
                    stale,
                    tmp_6.create(|dst| {
                        ffi::unordered_map_end(dst, this.add(ONLINE_TO_COMMON_ID));
                    }),
                ) && (*ffi::node_iterator_get(stale).add(PAIR_SECOND).cast::<i32>() == host)
            } {
                {
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_8.create(|dst| {
                        ffi::unordered_map_erase_2(
                            dst,
                            this.add(ONLINE_TO_COMMON_ID),
                            tmp_7.create(|dst| {
                                copy_bytes(stale, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
        *(ffi::unordered_map_at(this.add(ONLINE_TO_OBJECT_ID), (&raw mut host).cast::<u8>()))
            .cast::<i32>() = local;
        *(ffi::unordered_map_at(this.add(ONLINE_TO_COMMON_ID), (&raw mut local).cast::<u8>()))
            .cast::<i32>() = host;
    }
}

// Online::UnlinkEditedObject
pub(crate) unsafe extern "C" fn online_unlink_edited_object(this: Ptr, mut local: i32) {
    unsafe {
        let common_storage = std::pin::pin!(Storage::<8>::new(None));
        let common = common_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                this.add(ONLINE_TO_COMMON_ID),
                (&raw mut local).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                common,
                tmp.create(|dst| {
                    ffi::unordered_map_end(dst, this.add(ONLINE_TO_COMMON_ID));
                }),
            )
        } {
            let object_storage = std::pin::pin!(Storage::<8>::new(None));
            let object = object_storage.create(|dst| {
                ffi::unordered_map_find(
                    dst,
                    this.add(ONLINE_TO_OBJECT_ID),
                    ffi::node_iterator_get(common).add(PAIR_SECOND),
                );
            });
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different(
                    object,
                    tmp_2.create(|dst| {
                        ffi::unordered_map_end(dst, this.add(ONLINE_TO_OBJECT_ID));
                    }),
                ) && (*ffi::node_iterator_get(object)
                    .add(PAIR_SECOND)
                    .cast::<i32>()
                    == local)
            } {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_4.create(|dst| {
                        ffi::unordered_map_erase_2(
                            dst,
                            this.add(ONLINE_TO_OBJECT_ID),
                            tmp_3.create(|dst| {
                                copy_bytes(object, dst, 8);
                            }),
                        );
                    });
                }
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                tmp_6.create(|dst| {
                    ffi::unordered_map_erase_2(
                        dst,
                        this.add(ONLINE_TO_COMMON_ID),
                        tmp_5.create(|dst| {
                            copy_bytes(common, dst, 8);
                        }),
                    );
                });
            }
        }
    }
}

// Online::ReceivePresence
pub(crate) unsafe extern "C" fn online_receive_presence(
    this: Ptr,
    mut player: i32,
    camera: Ptr,
    editing: bool,
    selection: Ptr,
) {
    unsafe {
        let p: Ptr = ffi::map_at_8(this.add(ONLINE_PRESENCE), (&raw mut player).cast::<u8>());
        view::Components::<3>::load(camera).store(p.add(PRESENCE_CAMERA));
        *p.add(PRESENCE_EDITING).cast::<bool>() = editing;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            ffi::vector_assign_5(
                p.add(PRESENCE_SELECTION),
                if editing {
                    tmp.create(|dst| {
                        ffi::init_vector_19(dst, selection);
                    })
                } else {
                    tmp_2.create(|dst| {
                        ffi::init_vector_14(dst);
                    })
                },
            );
        }
        *p.add(PRESENCE_MS).cast::<f64>() = ffi::online_clock_ms();
        if !ffi::online_is_hosting(this) {
            return;
        }
        // Claims: what it selected is its own unless someone selecting it already has it; what it let
        // go of is free
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_5(dst, this.add(ONLINE_CLAIMS));
            });
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_9(
                    it,
                    tmp_3.create(|dst| {
                        ffi::map_end_7(dst, this.add(ONLINE_CLAIMS));
                    }),
                )
            } {
                let still: bool = {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    (*ffi::rb_tree_iterator_get_5(it)
                        .add(PAIR_SECOND)
                        .cast::<i32>()
                        != player)
                        || (view::cursor(tmp_6.create(|dst| {
                            ffi::std_find_2(
                                dst,
                                tmp_4.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(p.add(PRESENCE_SELECTION)).first,
                                    );
                                }),
                                tmp_5.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(p.add(PRESENCE_SELECTION)).last,
                                    );
                                }),
                                ffi::rb_tree_iterator_get_5(it).add(PAIR_FIRST_9),
                            );
                        })) != view::cursor(tmp_7.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(p.add(PRESENCE_SELECTION)).last,
                            );
                        })))
                };
                {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_iterator_assign_2(
                        it,
                        if still {
                            tmp_9.create(|dst| {
                                ffi::std_next(
                                    dst,
                                    tmp_8.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            })
                        } else {
                            tmp_11.create(|dst| {
                                ffi::map_erase_3(
                                    dst,
                                    this.add(ONLINE_CLAIMS),
                                    tmp_10.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            })
                        },
                    );
                }
            }
        }
        {
            let range1: Ptr = p.add(PRESENCE_SELECTION);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mut id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        let claim_storage = std::pin::pin!(Storage::<8>::new(None));
                        let claim = claim_storage.create(|dst| {
                            ffi::map_find_4(
                                dst,
                                this.add(ONLINE_CLAIMS),
                                (&raw mut id).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_5(
                                claim,
                                tmp_12.create(|dst| {
                                    ffi::map_end_7(dst, this.add(ONLINE_CLAIMS));
                                }),
                            ) || !ffi::online_claimed_by_other(this, id, player)
                        } {
                            *(ffi::map_at_9(this.add(ONLINE_CLAIMS), (&raw mut id).cast::<u8>()))
                                .cast::<i32>() = player;
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
    }
}

// Online::ClaimedByOther
pub(crate) unsafe extern "C" fn online_claimed_by_other(
    this: Ptr,
    mut shared_id: i32,
    player: i32,
) -> bool {
    unsafe {
        let claim_storage = std::pin::pin!(Storage::<8>::new(None));
        let claim = claim_storage.create(|dst| {
            ffi::map_find_5(
                dst,
                this.add(ONLINE_CLAIMS),
                (&raw mut shared_id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_6(
                claim,
                tmp.create(|dst| {
                    ffi::map_end_8(dst, this.add(ONLINE_CLAIMS));
                }),
            ) || (*ffi::rb_tree_const_iterator_get(claim)
                .add(PAIR_SECOND)
                .cast::<i32>()
                == player)
        } {
            return false;
        }
        let p_storage = std::pin::pin!(Storage::<8>::new(None));
        let p = p_storage.create(|dst| {
            ffi::map_find_6(
                dst,
                this.add(ONLINE_PRESENCE),
                ffi::rb_tree_const_iterator_get(claim).add(PAIR_SECOND),
            );
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            ((ffi::std_different_10(
                p,
                tmp_2.create(|dst| {
                    ffi::map_end_9(dst, this.add(ONLINE_PRESENCE));
                }),
            ) && *ffi::rb_tree_const_iterator_get_2(p)
                .add(PAIR_SECOND_14)
                .add(PRESENCE_EDITING)
                .cast::<bool>())
                && ((ffi::online_clock_ms()
                    - *ffi::rb_tree_const_iterator_get_2(p)
                        .add(PAIR_SECOND_14)
                        .add(PRESENCE_MS)
                        .cast::<f64>())
                    < 3000.0f64))
                && (view::cursor(tmp_5.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp_3.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(
                                    ffi::rb_tree_const_iterator_get_2(p)
                                        .add(PAIR_SECOND_14)
                                        .add(PRESENCE_SELECTION),
                                )
                                .first,
                            );
                        }),
                        tmp_4.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(
                                    ffi::rb_tree_const_iterator_get_2(p)
                                        .add(PAIR_SECOND_14)
                                        .add(PRESENCE_SELECTION),
                                )
                                .last,
                            );
                        }),
                        (&raw mut shared_id).cast::<u8>(),
                    );
                })) != view::cursor(tmp_6.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<4>(
                            ffi::rb_tree_const_iterator_get_2(p)
                                .add(PAIR_SECOND_14)
                                .add(PRESENCE_SELECTION),
                        )
                        .last,
                    );
                })))
        }
    }
}

// (anonymous namespace)::BuilderColor
pub(crate) unsafe fn anonymous_namespace_builder_color(player: i32) -> crate::view::Components<4> {
    unsafe {
        static ONCE_COLORS: OnceValue<96> = OnceValue::new(None);
        let colors = ONCE_COLORS.get(|dst| {
            {
                zero_bytes(dst, 96);
                (view::Components::<4>([1.0f32, 0.75f32, 0.2_f32, 1.0f32])).store(dst.add(0));
                (view::Components::<4>([0.3_f32, 0.8_f32, 1.0f32, 1.0f32])).store(dst.add(16));
                (view::Components::<4>([0.5f32, 1.0f32, 0.4_f32, 1.0f32])).store(dst.add(32));
                (view::Components::<4>([1.0f32, 0.45_f32, 0.8_f32, 1.0f32])).store(dst.add(48));
                (view::Components::<4>([0.75f32, 0.55_f32, 1.0f32, 1.0f32])).store(dst.add(64));
                (view::Components::<4>([1.0f32, 0.5f32, 0.35_f32, 1.0f32])).store(dst.add(80));
            };
        });
        crate::view::Components::<4>::load(array_element::<16>(
            colors,
            (if player < 0i32 { 0i32 } else { player }).wrapping_rem(6i32) as isize,
        ))
    }
}

// (anonymous namespace)::DrawObjectBox
pub(crate) unsafe extern "C" fn anonymous_namespace_draw_object_box(obj: Ptr, color: Ptr) {
    unsafe {
        let transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let transform = transform_storage.create(|dst| {
            ffi::init_mat4(dst, ffi::object_get_transform(obj));
        });
        let box_value: Ptr = obj.add(OBJECT_BOX);
        let corners_storage = std::pin::pin!(Storage::<96>::new(None));
        let corners = corners_storage.create(|dst| crate::math::values::clear::<24>(dst));
        {
            let mut i: i32 = 0i32;
            while i < 8i32 {
                {
                    let local_storage = std::pin::pin!(Storage::<12>::new(None));
                    let local = local_storage.create(|dst| {
                        (view::Components::<3>([
                            (if (i & 1i32) != 0i32 { 0.5f32 } else { -0.5f32 }),
                            (if (i & 2i32) != 0i32 { 0.5f32 } else { -0.5f32 }),
                            (if (i & 4i32) != 0i32 { 0.5f32 } else { -0.5f32 }),
                        ]))
                        .store(dst);
                    });
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_2.create(|dst| {
                            view::Components::<3>::load(box_value.add(BOX_CENTER))
                                .add(view::Components::<3>::load(tmp.create(|dst| {
                                    (view::Components::<3>([
                                        (*(local.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            * *(box_value
                                                .add(BOX_DIMS)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()),
                                        (*(local.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            * *(box_value
                                                .add(BOX_DIMS)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()),
                                        (*(local.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            * *(box_value
                                                .add(BOX_DIMS)
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()),
                                    ]))
                                    .store(dst);
                                })))
                                .store(dst);
                        }))
                        .store(local);
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_3.create(|dst| {
                            ffi::mat4_star(transform, local).store(dst);
                        }))
                        .store(array_element::<12>(corners, i as isize));
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        static ONCE_EDGES: OnceValue<96> = OnceValue::new(None);
        let edges = ONCE_EDGES.get(|dst| {
            {
                zero_bytes(dst, 96);
                {
                    zero_bytes(dst.add(0), 8);
                    *dst.add(0).add(0).cast::<i32>() = 0i32;
                    *dst.add(0).add(4).cast::<i32>() = 1i32;
                };
                {
                    zero_bytes(dst.add(8), 8);
                    *dst.add(8).add(0).cast::<i32>() = 2i32;
                    *dst.add(8).add(4).cast::<i32>() = 3i32;
                };
                {
                    zero_bytes(dst.add(16), 8);
                    *dst.add(16).add(0).cast::<i32>() = 4i32;
                    *dst.add(16).add(4).cast::<i32>() = 5i32;
                };
                {
                    zero_bytes(dst.add(24), 8);
                    *dst.add(24).add(0).cast::<i32>() = 6i32;
                    *dst.add(24).add(4).cast::<i32>() = 7i32;
                };
                {
                    zero_bytes(dst.add(32), 8);
                    *dst.add(32).add(0).cast::<i32>() = 0i32;
                    *dst.add(32).add(4).cast::<i32>() = 2i32;
                };
                {
                    zero_bytes(dst.add(40), 8);
                    *dst.add(40).add(0).cast::<i32>() = 1i32;
                    *dst.add(40).add(4).cast::<i32>() = 3i32;
                };
                {
                    zero_bytes(dst.add(48), 8);
                    *dst.add(48).add(0).cast::<i32>() = 4i32;
                    *dst.add(48).add(4).cast::<i32>() = 6i32;
                };
                {
                    zero_bytes(dst.add(56), 8);
                    *dst.add(56).add(0).cast::<i32>() = 5i32;
                    *dst.add(56).add(4).cast::<i32>() = 7i32;
                };
                {
                    zero_bytes(dst.add(64), 8);
                    *dst.add(64).add(0).cast::<i32>() = 0i32;
                    *dst.add(64).add(4).cast::<i32>() = 4i32;
                };
                {
                    zero_bytes(dst.add(72), 8);
                    *dst.add(72).add(0).cast::<i32>() = 1i32;
                    *dst.add(72).add(4).cast::<i32>() = 5i32;
                };
                {
                    zero_bytes(dst.add(80), 8);
                    *dst.add(80).add(0).cast::<i32>() = 2i32;
                    *dst.add(80).add(4).cast::<i32>() = 6i32;
                };
                {
                    zero_bytes(dst.add(88), 8);
                    *dst.add(88).add(0).cast::<i32>() = 3i32;
                    *dst.add(88).add(4).cast::<i32>() = 7i32;
                };
            };
        });
        {
            let range1: Ptr = edges;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((12i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let e: Ptr = begin1;
                    {
                        ffi::debug_draw_add_line(
                            ffi::debug_draw_instance(),
                            array_element::<12>(corners, *e.cast::<i32>() as isize),
                            array_element::<12>(corners, *e.wrapping_add(4).cast::<i32>() as isize),
                            color,
                            DELETE_ON_UPDATE,
                        );
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// Online::UpdateEditing
pub(crate) unsafe extern "C" fn online_update_editing(this: Ptr, sg: Ptr) {
    unsafe {
        if !ffi::online_is_active(this) || (sg == NULL) {
            ffi::set_clear(this.add(ONLINE_MENU_PAUSERS));
            if *this.add(ONLINE_TIME_FROZEN).cast::<bool>() {
                *this.add(ONLINE_TIME_FROZEN).cast::<bool>() = false;
                ffi::engine_commit_pause(ffi::engine_instance());
            }
            ffi::vector_clear(this.add(ONLINE_BUILDERS));
            ffi::set_clear_2(this.add(ONLINE_EDIT_CAUGHT_UP));
            *this.add(ONLINE_EDITOR_WAS_OPEN).cast::<bool>() = false;
            *this.add(ONLINE_EVERYONE_BUILDS).cast::<bool>() = false;
            *this.add(ONLINE_BUILD_SESSION).cast::<bool>() = false;
            *this.add(ONLINE_BUILD_STATE_SEEN).cast::<bool>() = false;
            ffi::set_clear_3(this.add(ONLINE_AUTO_BUILDERS));
            ffi::map_clear_7(this.add(ONLINE_RECEIVED_LEVELS));
            ffi::vector_clear_6(this.add(ONLINE_INCOMING_PARTS));
            return;
        }
        ffi::edit_sync_apply_queued(this.add(ONLINE_EDIT_SYNC), sg);
        // Reflection captures see the level as it was: re-rendered on every machine once the edits
        // pause (1.5 s), like a newly placed capture is
        {
            let mark: i32 = (*this
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_BATCHES_SENT)
                .cast::<i32>())
            .wrapping_add(
                *this
                    .add(ONLINE_EDIT_SYNC)
                    .add(EDIT_SYNC_BATCHES_APPLIED)
                    .cast::<i32>(),
            );
            if mark != *this.add(ONLINE_REFL_MARK).cast::<i32>() {
                *this.add(ONLINE_REFL_MARK).cast::<i32>() = mark;
                *this.add(ONLINE_REFL_EDIT_MS).cast::<f64>() = ffi::online_clock_ms();
                *this.add(ONLINE_REFL_PENDING).cast::<bool>() = true;
            }
            if *this.add(ONLINE_REFL_PENDING).cast::<bool>()
                && ((ffi::online_clock_ms() - *this.add(ONLINE_REFL_EDIT_MS).cast::<f64>())
                    > 1500.0f64)
            {
                *this.add(ONLINE_REFL_PENDING).cast::<bool>() = false;
                let mut count: i32 = 0i32;
                {
                    let range2: Ptr = sg.add(SCENE_GRAPH_OBJECTS);
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).first);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).last);
                    });
                    while view::cursor(begin2) != view::cursor(end2) {
                        {
                            let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                            {
                                if (ffi::object_get_type(obj) as i32)
                                    == (REFLECTION_CAPTURE_OBJECT as i32)
                                {
                                    *obj.add(REFLECTION_CAPTURE_OBJECT_DIRTY).cast::<bool>() = true;
                                    count = count.wrapping_add(1i32);
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
                {
                    let place = this.add(ONLINE_REFL_REFRESHES);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
                *this.add(ONLINE_REFL_LAST_COUNT).cast::<i32>() = count;
                if count > 0i32 {
                    {
                        crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2167)
                            .bytes(b"Overgrowth Online editing: ")
                            .number((count) as i32)
                            .bytes(b" reflection capture(s) to re-render")
                            .newline();
                    }
                }
            }
        }
        // Build mode switched a second ago (the level reset since): that's the baseline
        if (*this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>() >= 0.0f64)
            && (ffi::online_clock_ms() >= *this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>())
        {
            *this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>() = -1.0f64;
            ffi::edit_sync_rebaseline(this.add(ONLINE_EDIT_SYNC), sg);
        }
        // editor changed without an undo save)
        let editor_open: bool = (*ffi::engine_instance()
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_EDITOR_LEVEL_STATE as i32);
        if editor_open && !(*this.add(ONLINE_EDITOR_WAS_OPEN).cast::<bool>()) {
            ffi::edit_sync_rebaseline(this.add(ONLINE_EDIT_SYNC), sg);
        }
        *this.add(ONLINE_EDITOR_WAS_OPEN).cast::<bool>() = editor_open;
        // just done is scanned as one, with its history save: a character placed counted as the
        // game's (known, never sent) when this scan fell between the placing and that save)
        let mid_operation: bool = (*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() != NULL)
            && (ffi::map_editor_history_save_pending(
                *sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
            ) || (((*((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                != (K_IDLE as i32))
                && ((*((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                    .cast::<u32>() as i32)
                    != (K_IN_GAME as i32))));
        if (editor_open && !mid_operation)
            && ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_EDIT_SCAN_MS).cast::<f64>())
                > 1000.0f64)
        {
            *this.add(ONLINE_LAST_EDIT_SCAN_MS).cast::<f64>() = ffi::online_clock_ms();
            ffi::edit_sync_scan(this.add(ONLINE_EDIT_SYNC), sg, false);
        }
        // Our presence while building: where we look from and what we hold, five times a second; once
        // more when we leave the editor
        let editing: bool = editor_open && ffi::online_may_use_editor(this);
        if (editing
            && ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_PRESENCE_MS).cast::<f64>())
                > 200.0f64))
            || (!editing && *this.add(ONLINE_PRESENCE_SENT_EDITING).cast::<bool>())
        {
            *this.add(ONLINE_LAST_PRESENCE_MS).cast::<f64>() = ffi::online_clock_ms();
            *this.add(ONLINE_PRESENCE_SENT_EDITING).cast::<bool>() = editing;
            let selection_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let selection = selection_storage.create(|dst| {
                ffi::init_vector_14(dst);
            });
            if editing {
                {
                    let range3: Ptr = sg.add(SCENE_GRAPH_OBJECTS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let obj_2: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                if (ffi::object_selected(obj_2) != 0u32)
                                    && (*obj_2.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                                {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_3(
                                            selection,
                                            tmp_2.put(ffi::online_get_original_id(
                                                this,
                                                ffi::object_get_id(obj_2),
                                            )),
                                        );
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            let camera_storage = std::pin::pin!(Storage::<12>::new(None));
            let camera = camera_storage.create(|dst| {
                (if !ffi::active_cameras_get().is_null() {
                    {
                        ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                    }
                } else {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                });
            });
            let me: i32 = ffi::online_own_api_player_id(this);
            if ffi::online_is_hosting(this) {
                ffi::online_receive_presence(this, me, camera, editing, selection);
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                ffi::online_send_15(
                    this,
                    me,
                    tmp_3.create(|dst| {
                        copy_bytes(camera, dst, 12);
                    }),
                    editing,
                    tmp_4.create(|dst| {
                        ffi::init_vector_19(dst, selection);
                    }),
                );
            }
        }
        // The others' presence, drawn while we edit: a marker with the name where each looks from, and
        // what each holds outlined in its colour
        if editor_open {
            {
                let range2_2: Ptr = this.add(ONLINE_PRESENCE);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::map_begin_6(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::map_end_10(dst, range2_2);
                });
                while ffi::std_different_11(begin2_2, end2_2) {
                    'body_3: {
                        let entry: Ptr = ffi::rb_tree_iterator_star_4(begin2_2);
                        {
                            let p: Ptr = entry.add(PAIR_SECOND_14);
                            if ((*entry.add(PAIR_FIRST_10).cast::<i32>()
                                == ffi::online_own_api_player_id(this))
                                || !(*p.add(PRESENCE_EDITING).cast::<bool>()))
                                || ((ffi::online_clock_ms() - *p.add(PRESENCE_MS).cast::<f64>())
                                    > 3000.0f64)
                            {
                                break 'body_3;
                            }
                            let color_storage = std::pin::pin!(Storage::<16>::new(None));
                            let color = color_storage.create(|dst| {
                                ffi::anonymous_namespace_builder_color(
                                    *entry.add(PAIR_FIRST_10).cast::<i32>(),
                                )
                                .store(dst);
                            });
                            ffi::debug_draw_add_wire_sphere(
                                ffi::debug_draw_instance(),
                                p.add(PRESENCE_CAMERA),
                                0.35_f32,
                                color,
                                DELETE_ON_UPDATE,
                            );
                            let name_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let name = name_storage.create(|dst| {
                                ffi::online_api_player_name(
                                    dst,
                                    this,
                                    *entry.add(PAIR_FIRST_10).cast::<i32>(),
                                );
                            });
                            {
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::debug_draw_add_text(
                                    ffi::debug_draw_instance(),
                                    tmp_6.create(|dst| {
                                        view::Components::<3>::load(p.add(PRESENCE_CAMERA))
                                            .add(view::Components::<3>::load(tmp_5.create(|dst| {
                                                (view::Components::<3>([0.0f32, 0.6_f32, 0.0f32]))
                                                    .store(dst);
                                            })))
                                            .store(dst);
                                    }),
                                    if view::characters(name).is_empty() {
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"Builder"));
                                        })
                                    } else {
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(dst, name);
                                        })
                                    },
                                    tmp_9.put(1.0f32),
                                    DELETE_ON_UPDATE,
                                    tmp_10.put(DD_NO_FLAG),
                                    color,
                                );
                            }
                            {
                                let range3_2: Ptr = p.add(PRESENCE_SELECTION);
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let shared: i32 = *view::cursor(begin3_2).cast::<i32>();
                                        {
                                            let local: i32 =
                                                ffi::online_get_object_id(this, shared);
                                            if ffi::scene_graph_does_object_with_id_exist(sg, local)
                                            {
                                                ffi::anonymous_namespace_draw_object_box(
                                                    ffi::scene_graph_get_object_from_id(sg, local),
                                                    color,
                                                );
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 4);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_5(begin2_2);
                }
            }
        }
        if ffi::online_is_hosting(this) {
            // A build session: no "Press any key to continue" after a level loads (the level isn't drawn
            // behind it, and the editor opened over it showed only black); guests still loading come in
            // as late joiners do
            if (((*this.add(ONLINE_BUILD_ON_LOAD).cast::<bool>()
                || *this.add(ONLINE_BUILD_SESSION).cast::<bool>())
                && (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL))
                && !(*this.add(ONLINE_LOADING).cast::<bool>()))
                && !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            {
                ffi::online_session_started(this, true);
                *ffi::engine_instance()
                    .add(ENGINE_WAITING_FOR_INPUT)
                    .cast::<bool>() = false;
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2245)
                        .bytes(b"Overgrowth Online editing: the session starts without the key press (building)")
                        .newline();
                }
            }
            // Build a level: the hosted level is here; a build session, the host's editor open, joiners
            // may build; the game runs
            if *this.add(ONLINE_BUILD_ON_LOAD).cast::<bool>()
                && (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL)
            {
                *this.add(ONLINE_BUILD_ON_LOAD).cast::<bool>() = false;
                *this.add(ONLINE_EVERYONE_BUILDS).cast::<bool>() = true;
                ffi::online_set_build_session(this, true);
                ffi::engine_set_editor_open(ffi::engine_instance(), true);
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2254)
                        .bytes(b"Overgrowth Online editing: building ")
                        .text(this.add(ONLINE_LEVEL_NAME))
                        .newline();
                }
            }
            if *this.add(ONLINE_EVERYONE_BUILDS).cast::<bool>() {
                {
                    let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                    let range3_3: Ptr = tmp_13.create(|dst| {
                        ffi::online_api_player_i_ds(dst, this);
                    });
                    let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_3 = begin3_3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3_3).first);
                    });
                    let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_3 = end3_3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3_3).last);
                    });
                    while view::cursor(begin3_3) != view::cursor(end3_3) {
                        {
                            let mut player: i32 = *view::cursor(begin3_3).cast::<i32>();
                            {
                                if {
                                    let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                                    (player > 0i32)
                                        && *((tmp_14.create(|dst| {
                                            ffi::set_insert(
                                                dst,
                                                this.add(ONLINE_AUTO_BUILDERS),
                                                (&raw mut player).cast::<u8>(),
                                            );
                                        }))
                                        .add(PAIR_SECOND_15))
                                        .cast::<bool>()
                                } {
                                    ffi::online_set_builder(this, player, true);
                                    let who_storage = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let who = who_storage.create(|dst| {
                                        ffi::online_api_player_name(dst, this, player);
                                    });
                                    {
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::online_add_local_chat_message(
                                            this,
                                            tmp_17.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    if view::characters(who).is_empty() {
                                                        tmp_15.create(|dst| {
                                                            ffi::init_basic_string_2(
                                                                dst,
                                                                c_text(c"A player"),
                                                            );
                                                        })
                                                    } else {
                                                        tmp_16.create(|dst| {
                                                            ffi::init_basic_string(dst, who);
                                                        })
                                                    },
                                                    c_text(c" joined and can build"),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3_3, 4);
                    }
                }
            }
            if *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>()
                || ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_BUILD_STATE_MS).cast::<f64>())
                    > 2000.0f64)
            {
                *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = false;
                *this.add(ONLINE_LAST_BUILD_STATE_MS).cast::<f64>() = ffi::online_clock_ms();
                {
                    let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                    ffi::online_send_16(
                        this,
                        *this.add(ONLINE_BUILD_SESSION).cast::<bool>(),
                        tmp_18.create(|dst| {
                            ffi::init_vector_19(dst, this.add(ONLINE_BUILDERS));
                        }),
                        ffi::online_saved_ago(this),
                        ffi::online_autosaved_ago(this),
                        ffi::online_unsaved_count(this),
                        *this.add(ONLINE_TIME_FROZEN).cast::<bool>(),
                    );
                }
            }
            ffi::online_flush_edit_tallies(this, false);
            // A builder asked to save: at once when builders may and no dialog is needed; otherwise
            // the host is asked (the prompt in the editor's Multiplayer window, a chat line here)
            if *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() >= 0i32 {
                if !(ffi::online_is_builder(
                    this,
                    *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>(),
                )) {
                    *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() = 1i32.wrapping_neg();
                } else {
                    if *this.add(ONLINE_BUILDERS_MAY_SAVE).cast::<bool>()
                        && !ffi::level_loader_save_needs_dialog(sg)
                    {
                        ffi::online_answer_save_request(this, true);
                    } else {
                        if !(*this.add(ONLINE_SAVE_REQUEST_TOLD).cast::<bool>()) {
                            *this.add(ONLINE_SAVE_REQUEST_TOLD).cast::<bool>() = true;
                            let who_2_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let who_2 = who_2_storage.create(|dst| {
                                ffi::online_api_player_name(
                                    dst,
                                    this,
                                    *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>(),
                                );
                            });
                            {
                                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_add_local_chat_message(
                                    this,
                                    tmp_21.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            if view::characters(who_2).is_empty() {
                                                tmp_19.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        c_text(c"A builder"),
                                                    );
                                                })
                                            } else {
                                                tmp_20.create(|dst| {
                                                    ffi::init_basic_string(dst, who_2);
                                                })
                                            },
                                            c_text(c" asks you to save the level"),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
            }
            // An autosave while building, every five minutes when something changed: to the write
            // folder (Data/Levels/autosave/<level>_autosave.xml), never over the level's file
            let mark_2: i32 = (*this
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_BATCHES_SENT)
                .cast::<i32>())
            .wrapping_add(
                *this
                    .add(ONLINE_EDIT_SYNC)
                    .add(EDIT_SYNC_BATCHES_APPLIED)
                    .cast::<i32>(),
            );
            if (*this.add(ONLINE_BUILD_SESSION).cast::<bool>()
                && (mark_2 != *this.add(ONLINE_AUTOSAVE_MARK).cast::<i32>()))
                && ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_AUTOSAVE_MS).cast::<f64>())
                    > 3.0E+5f64)
            {
                *this.add(ONLINE_LAST_AUTOSAVE_MS).cast::<f64>() = ffi::online_clock_ms();
                *this.add(ONLINE_AUTOSAVED_MS).cast::<f64>() = ffi::online_clock_ms();
                *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
                *this.add(ONLINE_AUTOSAVE_MARK).cast::<i32>() = mark_2;
                let name_2_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let name_2 = name_2_storage.create(|dst| {
                    (if view::characters(sg.add(SCENE_GRAPH_LEVEL_NAME)).is_empty() {
                        ffi::init_basic_string_2(dst, c_text(c"level"))
                    } else {
                        ffi::init_basic_string(dst, sg.add(SCENE_GRAPH_LEVEL_NAME))
                    });
                });
                let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let path = {
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    path_storage.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_24.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_23.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_22.create(|dst| {
                                                ffi::get_write_path(
                                                    dst,
                                                    ffi::global_core_game_mod_id(),
                                                );
                                            }),
                                            c_text(c"Data/Levels/autosave/"),
                                        );
                                    }),
                                    name_2,
                                );
                            }),
                            c_text(c"_autosave.xml"),
                        );
                    })
                };
                ffi::level_loader_save_level_copy(sg, path);
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2296)
                        .bytes(b"Overgrowth Online editing: autosaved to ")
                        .text(path)
                        .newline();
                }
            }
            // A guest who loaded the level file: the edits since it was loaded or saved
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                );
            });
            let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
            let present = present_storage.create(|dst| {
                ffi::init_set(dst);
            });
            {
                let range2_3: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let peer: Ptr = view::cursor(begin2_3);
                        {
                            {
                                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_26.create(|dst| {
                                    ffi::set_insert_2(dst, present, peer.add(PEER_PEER_ID));
                                });
                            }
                            if ((ffi::set_count(
                                this.add(ONLINE_EDIT_CAUGHT_UP),
                                peer.add(PEER_PEER_ID),
                            ) == (0i32 as u64))
                                && ffi::client_connection_manager_is_client_loaded(
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                                    *peer.add(PEER_PEER_ID).cast::<u8>(),
                                ))
                                && ffi::client_connection_manager_has_client_gotten_persistent_queue(
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                                    *peer.add(PEER_PEER_ID).cast::<u8>(),
                                )
                            {
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_27.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            this.add(ONLINE_EDIT_CAUGHT_UP),
                                            peer.add(PEER_PEER_ID),
                                        );
                                    });
                                }
                                let blob_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let blob = blob_storage.create(|dst| {
                                    ffi::edit_sync_catch_up_blob(
                                        dst,
                                        this.add(ONLINE_EDIT_SYNC),
                                        sg,
                                    );
                                });
                                if !view::characters(blob).is_empty() {
                                    {
                                        let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_29 = std::pin::pin!(Storage::<4>::new(Some(
                                            ffi::drop_online_message_ref
                                        )));
                                        ffi::online_send_to_5(
                                            this,
                                            *peer.add(PEER_CONN_ID).cast::<u8>(),
                                            tmp_29.create(|dst| {
                                                ffi::online_message_handler_template_create_2(
                                                    dst,
                                                    ffi::global_message_handler(),
                                                    1i32.wrapping_neg(),
                                                    tmp_28.create(|dst| {
                                                        ffi::init_basic_string(dst, blob);
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                    {
                                        crate::logging::Line::new(
                                            INFO,
                                            b"__",
                                            b"regroup.cpp",
                                            2311,
                                        )
                                        .bytes(b"Overgrowth Online editing: player ")
                                        .number(
                                            (*peer.add(PEER_PEER_ID).cast::<u8>() as i32) as i32,
                                        )
                                        .bytes(b" gets ")
                                        .number(
                                            (ffi::edit_sync_edited_count(
                                                this.add(ONLINE_EDIT_SYNC),
                                            )) as i32,
                                        )
                                        .bytes(b" edit(s)")
                                        .newline();
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 152);
                }
            }
            {
                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                let it = it_storage.create(|dst| {
                    ffi::set_begin_2(dst, this.add(ONLINE_EDIT_CAUGHT_UP));
                });
                while {
                    let tmp_33 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_12(
                        it,
                        tmp_33.create(|dst| {
                            ffi::set_end_2(dst, this.add(ONLINE_EDIT_CAUGHT_UP));
                        }),
                    )
                } {
                    {
                        let tmp_34 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_35 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_const_iterator_assign(
                            it,
                            if ffi::set_count(present, ffi::rb_tree_const_iterator_star_2(it))
                                != 0u64
                            {
                                tmp_35.create(|dst| {
                                    ffi::std_next_2(
                                        dst,
                                        tmp_34.create(|dst| {
                                            copy_bytes(it, dst, 8);
                                        }),
                                    );
                                })
                            } else {
                                tmp_37.create(|dst| {
                                    ffi::set_erase_2(
                                        dst,
                                        this.add(ONLINE_EDIT_CAUGHT_UP),
                                        tmp_36.create(|dst| {
                                            copy_bytes(it, dst, 8);
                                        }),
                                    );
                                })
                            },
                        );
                    }
                }
            }
        }
    }
}

// Online::NoteLevelLoaded
pub(crate) unsafe extern "C" fn online_note_level_loaded(this: Ptr, _sg: Ptr) {
    unsafe {
        *this.add(ONLINE_SAVED_MS).cast::<f64>() = {
            let place = this.add(ONLINE_AUTOSAVED_MS);
            *place.cast::<f64>() = -1.0f64;
            *place.cast::<f64>()
        };
        *this.add(ONLINE_GUEST_SAVED_AGO).cast::<i32>() = {
            let place = this.add(ONLINE_GUEST_AUTOSAVED_AGO);
            *place.cast::<i32>() = 1i32.wrapping_neg();
            *place.cast::<i32>()
        };
        *this.add(ONLINE_GUEST_UNSAVED).cast::<i32>() = 0i32;
        ffi::map_clear_8(this.add(ONLINE_EDIT_TALLIES));
        let mark: i32 = (*this
            .add(ONLINE_EDIT_SYNC)
            .add(EDIT_SYNC_BATCHES_SENT)
            .cast::<i32>())
        .wrapping_add(
            *this
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_BATCHES_APPLIED)
                .cast::<i32>(),
        );
        *this.add(ONLINE_REFL_MARK).cast::<i32>() = {
            let place = this.add(ONLINE_NAV_MARK);
            *place.cast::<i32>() = {
                let place = this.add(ONLINE_AUTOSAVE_MARK);
                *place.cast::<i32>() = mark;
                *place.cast::<i32>()
            };
            *place.cast::<i32>()
        };
        *this.add(ONLINE_REFL_PENDING).cast::<bool>() = {
            let place = this.add(ONLINE_NAV_CURRENT_UNSAVED);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>() = -1.0f64;
        *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
    }
}

// Online::NoteHostSaved
pub(crate) unsafe extern "C" fn online_note_host_saved(this: Ptr, sg: Ptr) {
    unsafe {
        if !ffi::online_is_active(this) || !ffi::online_is_hosting(this) {
            return;
        }
        *this.add(ONLINE_SAVED_MS).cast::<f64>() = ffi::online_clock_ms();
        *this.add(ONLINE_BUILD_STATE_DIRTY).cast::<bool>() = true;
        // somewhere new, that's the level's name from now on
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((sg != NULL) && ffi::path_is_valid(sg.add(SCENE_GRAPH_LEVEL_PATH)))
                && ffi::std_different_13(
                    tmp.create(|dst| {
                        ffi::path_get_original_path_str(dst, sg.add(SCENE_GRAPH_LEVEL_PATH));
                    }),
                    this.add(ONLINE_LEVEL_NAME),
                )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_LEVEL_NAME),
                    tmp_2.create(|dst| {
                        ffi::path_get_original_path_str(dst, sg.add(SCENE_GRAPH_LEVEL_PATH));
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_CAMPAIGN_ID),
                    tmp_3.create(|dst| {
                        campaign_for_level(dst, this, this.add(ONLINE_LEVEL_NAME));
                    }),
                );
            }
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2347)
                    .bytes(b"Overgrowth Online editing: joiners now load ")
                    .text(this.add(ONLINE_LEVEL_NAME))
                    .newline();
            }
        }
        if (*this.add(ONLINE_NAV_CURRENT_UNSAVED).cast::<bool>() && (sg != NULL))
            && (ffi::scene_graph_get_nav_mesh(sg) != NULL)
        {
            ffi::scene_graph_save_nav_mesh(sg);
            *this.add(ONLINE_NAV_CURRENT_UNSAVED).cast::<bool>() = false;
        }
        let me_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let me = me_storage.create(|dst| {
            ffi::online_api_player_name(dst, this, ffi::online_own_api_player_id(this));
        });
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_raw_chat_message(
                this,
                tmp_7.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        if view::characters(me).is_empty() {
                            tmp_5.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"The host"));
                            })
                        } else {
                            tmp_6.create(|dst| {
                                ffi::init_basic_string(dst, me);
                            })
                        },
                        c_text(c" saved the level"),
                    );
                }),
            );
        }
    }
}

// Online::SavedAgo
pub(crate) unsafe extern "C" fn online_saved_ago(this: Ptr) -> i32 {
    unsafe {
        if ffi::online_is_hosting(this) {
            return if *this.add(ONLINE_SAVED_MS).cast::<f64>() < 0.0f64 {
                1i32.wrapping_neg()
            } else {
                ((ffi::online_clock_ms() - *this.add(ONLINE_SAVED_MS).cast::<f64>()) / 1000.0f64)
                    as i32
            };
        }
        if *this.add(ONLINE_GUEST_SAVED_AGO).cast::<i32>() < 0i32 {
            1i32.wrapping_neg()
        } else {
            (*this.add(ONLINE_GUEST_SAVED_AGO).cast::<i32>()).wrapping_add(
                ((ffi::online_clock_ms() - *this.add(ONLINE_GUEST_SAVE_STATE_MS).cast::<f64>())
                    / 1000.0f64) as i32,
            )
        }
    }
}

// Online::AutosavedAgo
pub(crate) unsafe extern "C" fn online_autosaved_ago(this: Ptr) -> i32 {
    unsafe {
        if ffi::online_is_hosting(this) {
            return if *this.add(ONLINE_AUTOSAVED_MS).cast::<f64>() < 0.0f64 {
                1i32.wrapping_neg()
            } else {
                ((ffi::online_clock_ms() - *this.add(ONLINE_AUTOSAVED_MS).cast::<f64>())
                    / 1000.0f64) as i32
            };
        }
        if *this.add(ONLINE_GUEST_AUTOSAVED_AGO).cast::<i32>() < 0i32 {
            1i32.wrapping_neg()
        } else {
            (*this.add(ONLINE_GUEST_AUTOSAVED_AGO).cast::<i32>()).wrapping_add(
                ((ffi::online_clock_ms() - *this.add(ONLINE_GUEST_SAVE_STATE_MS).cast::<f64>())
                    / 1000.0f64) as i32,
            )
        }
    }
}

// Online::UnsavedCount
pub(crate) unsafe extern "C" fn online_unsaved_count(this: Ptr) -> i32 {
    unsafe {
        if ffi::online_is_hosting(this) {
            ffi::edit_sync_unsaved_count(this.add(ONLINE_EDIT_SYNC))
        } else {
            *this.add(ONLINE_GUEST_UNSAVED).cast::<i32>()
        }
    }
}

// AgoText
unsafe fn ago_text(output: Ptr, seconds: i32) -> Ptr {
    unsafe {
        if seconds < 60i32 {
            ffi::init_basic_string_2(output, c_text(c"just now"));
            return output;
        }
        if seconds < 3600i32 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add_2(
                    output,
                    tmp.create(|dst| {
                        ffi::std_to_string(dst, seconds.wrapping_div(60i32));
                    }),
                    c_text(c" min ago"),
                );
                return output;
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_2(
                output,
                tmp_5.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::std_to_string(dst, seconds.wrapping_div(3600i32));
                                }),
                                c_text(c" h "),
                            );
                        }),
                        tmp_4.create(|dst| {
                            ffi::std_to_string(
                                dst,
                                seconds.wrapping_div(60i32).wrapping_rem(60i32),
                            );
                        }),
                    );
                }),
                c_text(c" min ago"),
            );
            output
        }
    }
}

// Online::SaveStateText
pub(crate) unsafe extern "C" fn online_save_state_text(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if !ffi::online_is_active(this) {
            ffi::init_basic_string_3(output);
            return output;
        }
        let saved: i32 = ffi::online_saved_ago(this);
        let autosaved: i32 = ffi::online_autosaved_ago(this);
        let unsaved: i32 = ffi::online_unsaved_count(this);
        let text_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let text = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            text_storage.create(|dst| {
                (if saved < 0i32 {
                    ffi::init_basic_string_2(dst, c_text(c"Not saved since the level loaded"))
                } else {
                    ffi::std_add(
                        dst,
                        c_text(c"Saved "),
                        tmp.create(|dst| {
                            ago_text(dst, saved);
                        }),
                    )
                });
            })
        };
        if unsaved > 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign(
                    text,
                    tmp_4.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c", "),
                                    tmp_2.create(|dst| {
                                        ffi::std_to_string(dst, unsaved);
                                    }),
                                );
                            }),
                            if unsaved == 1i32 {
                                c_text(c" unsaved change")
                            } else {
                                c_text(c" unsaved changes")
                            },
                        );
                    }),
                );
            }
        } else {
            if saved >= 0i32 {
                ffi::basic_string_add_assign_2(text, c_text(c", no changes since"));
            }
        }
        if autosaved >= 0i32 {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign(
                    text,
                    tmp_7.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" (autosaved "),
                                    tmp_5.create(|dst| {
                                        ago_text(dst, autosaved);
                                    }),
                                );
                            }),
                            c_text(c")"),
                        );
                    }),
                );
            }
        }
        ffi::init_basic_string_4(output, text);
        output
    }
}

// Online::TallyEdits
pub(crate) unsafe extern "C" fn online_tally_edits(this: Ptr, mut player: i32, entries: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(this) || view::elements::<40>(entries).is_empty() {
            return;
        }
        let t: Ptr = ffi::map_at_10(
            this.add(ONLINE_EDIT_TALLIES),
            (&raw mut player).cast::<u8>(),
        );
        if *t.add(EDIT_TALLY_FIRST_MS).cast::<f64>() <= 0.0f64 {
            *t.add(EDIT_TALLY_FIRST_MS).cast::<f64>() = ffi::online_clock_ms();
        }
        *t.add(EDIT_TALLY_LAST_MS).cast::<f64>() = ffi::online_clock_ms();
        {
            let range1: Ptr = entries;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let e: Ptr = view::cursor(begin1);
                    {
                        {
                            match *e.add(ENTRY_KIND).cast::<u8>() as i32 {
                                key if key == (K_NEW as i32) || key == (K_RESTORE as i32) => {
                                    {
                                        let tmp = std::pin::pin!(Storage::<16>::new(None));
                                        tmp.create(|dst| {
                                            ffi::set_insert(
                                                dst,
                                                t.add(EDIT_TALLY_PLACED),
                                                e.add(ENTRY_ID),
                                            );
                                        });
                                    }
                                    ffi::set_erase_3(t.add(EDIT_TALLY_REMOVED), e.add(ENTRY_ID));
                                }
                                key if key == (K_CHANGED as i32) => {
                                    if !(ffi::set_count_2(
                                        t.add(EDIT_TALLY_PLACED),
                                        e.add(ENTRY_ID),
                                    ) != 0u64)
                                    {
                                        {
                                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_2.create(|dst| {
                                                ffi::set_insert(
                                                    dst,
                                                    t.add(EDIT_TALLY_CHANGED),
                                                    e.add(ENTRY_ID),
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (K_REMOVED as i32) => {
                                    ffi::set_erase_3(t.add(EDIT_TALLY_CHANGED), e.add(ENTRY_ID));
                                    if !(ffi::set_erase_3(
                                        t.add(EDIT_TALLY_PLACED),
                                        e.add(ENTRY_ID),
                                    ) != 0u64)
                                    {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_3.create(|dst| {
                                                ffi::set_insert(
                                                    dst,
                                                    t.add(EDIT_TALLY_REMOVED),
                                                    e.add(ENTRY_ID),
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (K_SKY as i32) => {
                                    *t.add(EDIT_TALLY_SKY).cast::<bool>() = true;
                                }
                                key if key == (K_LEVEL_PARAMS as i32) => {
                                    *t.add(EDIT_TALLY_PARAMS).cast::<bool>() = true;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
    }
}

// Online::FlushEditTallies

// The chat line once a player's edits pause (3 s), or every 15 s while it keeps editing
pub(crate) unsafe extern "C" fn online_flush_edit_tallies(this: Ptr, all: bool) {
    unsafe {
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_7(dst, this.add(ONLINE_EDIT_TALLIES));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_14(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_11(dst, this.add(ONLINE_EDIT_TALLIES));
                    }),
                )
            } {
                'body_1: {
                    let t: Ptr = ffi::rb_tree_iterator_get_6(it).add(PAIR_SECOND_16);
                    if (!all
                        && ((ffi::online_clock_ms() - *t.add(EDIT_TALLY_LAST_MS).cast::<f64>())
                            < 3000.0f64))
                        && ((ffi::online_clock_ms() - *t.add(EDIT_TALLY_FIRST_MS).cast::<f64>())
                            < 15000.0f64)
                    {
                        ffi::rb_tree_iterator_next_6(it);
                        break 'body_1;
                    }
                    let objects_storage = std::pin::pin!(Storage::<1>::new(None));
                    let objects = objects_storage.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    });
                    let parts_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
                    let parts = parts_storage.create(|dst| {
                        ffi::init_vector_20(dst);
                    });
                    if !(ffi::set_empty_2(t.add(EDIT_TALLY_PLACED))) {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_11(
                                parts,
                                tmp_2.create(|dst| {
                                    online_flush_edit_tallies_objects(
                                        dst,
                                        objects,
                                        c_text(c"placed"),
                                        ffi::set_size(t.add(EDIT_TALLY_PLACED)),
                                    );
                                }),
                            );
                        }
                    }
                    if !(ffi::set_empty_2(t.add(EDIT_TALLY_CHANGED))) {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_11(
                                parts,
                                tmp_3.create(|dst| {
                                    online_flush_edit_tallies_objects(
                                        dst,
                                        objects,
                                        c_text(c"changed"),
                                        ffi::set_size(t.add(EDIT_TALLY_CHANGED)),
                                    );
                                }),
                            );
                        }
                    }
                    if !(ffi::set_empty_2(t.add(EDIT_TALLY_REMOVED))) {
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_11(
                                parts,
                                tmp_4.create(|dst| {
                                    online_flush_edit_tallies_objects(
                                        dst,
                                        objects,
                                        c_text(c"removed"),
                                        ffi::set_size(t.add(EDIT_TALLY_REMOVED)),
                                    );
                                }),
                            );
                        }
                    }
                    if *t.add(EDIT_TALLY_SKY).cast::<bool>() {
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_11(
                                parts,
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"changed the sky"));
                                }),
                            );
                        }
                    }
                    if *t.add(EDIT_TALLY_PARAMS).cast::<bool>() {
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_11(
                                parts,
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string_2(
                                        dst,
                                        c_text(c"changed the level settings"),
                                    );
                                }),
                            );
                        }
                    }
                    if (!(view::elements::<32>(parts).is_empty())
                        && *this.add(ONLINE_EDIT_CHAT).cast::<bool>())
                        && ffi::online_is_active(this)
                    {
                        let who_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let who = who_storage.create(|dst| {
                            ffi::online_api_player_name(
                                dst,
                                this,
                                *ffi::rb_tree_iterator_get_6(it)
                                    .add(PAIR_FIRST_11)
                                    .cast::<i32>(),
                            );
                        });
                        let line_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let line = line_storage.create(|dst| {
                            (if view::characters(who).is_empty() {
                                ffi::init_basic_string_2(dst, c_text(c"A builder"))
                            } else {
                                ffi::init_basic_string(dst, who)
                            });
                        });
                        {
                            let mut i: u64 = 0i32 as u64;
                            while i < view::elements::<32>(parts).len() {
                                {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_add_assign(
                                            line,
                                            tmp_7.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    if i == (0i32 as u64) {
                                                        c_text(c" ")
                                                    } else {
                                                        if i.wrapping_add(1i32 as u64)
                                                            == view::elements::<32>(parts).len()
                                                        {
                                                            c_text(c" and ")
                                                        } else {
                                                            c_text(c", ")
                                                        }
                                                    },
                                                    view::elements::<32>(parts).get(i),
                                                );
                                            }),
                                        );
                                    }
                                }
                                i = i.wrapping_add(1u64);
                            }
                        }
                        ffi::online_send_raw_chat_message(this, line);
                    }
                    {
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_3(
                            it,
                            tmp_9.create(|dst| {
                                ffi::map_erase_4(
                                    dst,
                                    this.add(ONLINE_EDIT_TALLIES),
                                    tmp_8.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn online_flush_edit_tallies_objects(
    output: Ptr,
    _environment: Ptr,
    verb: Ptr,
    n: u64,
) -> Ptr {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add_2(
                    output,
                    tmp_4.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string_2(dst, verb);
                                    }),
                                    c_text(c" "),
                                );
                            }),
                            tmp_3.create(|dst| {
                                ffi::std_to_string_4(dst, n);
                            }),
                        );
                    }),
                    if n == (1i32 as u64) {
                        c_text(c" object")
                    } else {
                        c_text(c" objects")
                    },
                );
                output
            }
        }
    }
}

// Online::TellPlayer
pub(crate) unsafe extern "C" fn online_tell_player(this: Ptr, player: i32, text: Ptr) {
    unsafe {
        if !ffi::online_is_active(this) || view::characters(text).is_empty() {
            return;
        }
        let recipient: u8 = ffi::online_api_player_peer(this, player);
        if ((recipient as i32) != 0i32)
            && ((recipient as i32) == (ffi::online_local_peer_id(this) as i32))
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_add_local_chat_message(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, text);
                    }),
                );
            }
            return;
        }
        if !ffi::online_is_hosting(this) {
            return;
        }
        let ref_value_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
        let ref_value = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::online_message_handler_template_create_3(
                    dst,
                    ffi::global_message_handler(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, text);
                    }),
                );
            })
        };
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let peer: Ptr = view::cursor(begin1);
                    {
                        if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32) == (recipient as i32) {
                            ffi::online_send_to_5(
                                this,
                                *peer.add(PEER_CONN_ID).cast::<u8>(),
                                ref_value,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::ClaimHolder
pub(crate) unsafe extern "C" fn online_claim_holder(this: Ptr, mut shared_id: i32) -> i32 {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find_5(
                dst,
                this.add(ONLINE_CLAIMS),
                (&raw mut shared_id).cast::<u8>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_equal_6(
                found,
                tmp.create(|dst| {
                    ffi::map_end_8(dst, this.add(ONLINE_CLAIMS));
                }),
            ) {
                1i32.wrapping_neg()
            } else {
                *ffi::rb_tree_const_iterator_get(found)
                    .add(PAIR_SECOND)
                    .cast::<i32>()
            }
        }
    }
}

// Online::RequestSave
pub(crate) unsafe extern "C" fn online_request_save(this: Ptr) {
    unsafe {
        if !ffi::online_is_client(this) {
            return;
        }
        if (ffi::online_clock_ms() - *this.add(ONLINE_LAST_SAVE_REQUEST_MS).cast::<f64>())
            < 3000.0f64
        {
            return;
        }
        *this.add(ONLINE_LAST_SAVE_REQUEST_MS).cast::<f64>() = ffi::online_clock_ms();
        ffi::online_send_17(this, 1i32);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_add_local_chat_message(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Asked the host to save the level"));
                }),
            );
        }
    }
}

// Online::ReceiveBuildRequest
pub(crate) unsafe extern "C" fn online_receive_build_request(this: Ptr, player: i32, what: i32) {
    unsafe {
        if ((what == 1i32) && ffi::online_is_builder(this, player)) && (player != 0i32) {
            if *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() != player {
                *this.add(ONLINE_SAVE_REQUEST_TOLD).cast::<bool>() = false;
            }
            *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() = player;
        }
    }
}

// Online::AnswerSaveRequest
pub(crate) unsafe extern "C" fn online_answer_save_request(this: Ptr, save: bool) {
    unsafe {
        let player: i32 = *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>();
        *this.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>() = 1i32.wrapping_neg();
        if player < 0i32 {
            return;
        }
        if save {
            let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            if (sg != NULL) && (*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() != NULL) {
                ffi::map_editor_save_level(
                    *sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                    K_SAVE_IN_PLACE,
                );
            }
        } else {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_tell_player(
                    this,
                    player,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(
                            dst,
                            c_text(c"The host didn't save the level now"),
                        );
                    }),
                );
            }
        }
    }
}

// Online::MaybeRebuildNavMesh

// Going to Play: the AI walks the navmesh, and only the host runs the AI. Rebuilt when anything
// changed since it was built, for levels that have one (or make one when loading)
pub(crate) unsafe extern "C" fn online_maybe_rebuild_nav_mesh(this: Ptr, sg: Ptr) {
    unsafe {
        let mark: i32 = (*this
            .add(ONLINE_EDIT_SYNC)
            .add(EDIT_SYNC_BATCHES_SENT)
            .cast::<i32>())
        .wrapping_add(
            *this
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_BATCHES_APPLIED)
                .cast::<i32>(),
        );
        if ((sg == NULL) || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL))
            || (mark == *this.add(ONLINE_NAV_MARK).cast::<i32>())
        {
            return;
        }
        if (ffi::scene_graph_get_nav_mesh(sg) == NULL)
            && !(*(((*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_NAV_MESH_PARAMETERS))
                .add(NAV_MESH_PARAMETERS_GENERATE))
            .cast::<bool>())
        {
            return;
        }
        if (*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() != NULL)
            && ffi::map_editor_get_terrain_preview_mode(
                *sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
            )
        {
            return;
        }
        *this.add(ONLINE_NAV_MARK).cast::<i32>() = mark;
        let start: f64 = ffi::online_clock_ms();
        ffi::scene_graph_create_nav_mesh(sg);
        *this.add(ONLINE_NAV_BUILD_MS).cast::<f64>() = ffi::online_clock_ms() - start;
        {
            let place = this.add(ONLINE_NAV_BUILDS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        *this.add(ONLINE_NAV_CURRENT_UNSAVED).cast::<bool>() = true;
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2550)
                .bytes(b"Overgrowth Online editing: navmesh rebuilt for Play in ")
                .number((*this.add(ONLINE_NAV_BUILD_MS).cast::<f64>() as i32) as i32)
                .bytes(b" ms")
                .newline();
        }
    }
}

// Online::SendLevelFile
pub(crate) unsafe extern "C" fn online_send_level_file(this: Ptr, mut conn: u8, level: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(this)
            || view::characters(level).is_empty()
            || crate::generated::level(crate::text::bytes(level))
        {
            return;
        }
        if (((conn as i32) != 0i32)
            && ffi::std_equal_4(level, this.add(ONLINE_LEVEL_FILE_BROADCAST)))
            && (ffi::set_count(
                this.add(ONLINE_LEVEL_FILE_BROADCAST_TO),
                (&raw mut conn).cast::<u8>(),
            ) != 0u64)
        {
            return;
        }
        if (conn as i32) == 0i32 {
            ffi::basic_string_clear(this.add(ONLINE_LEVEL_FILE_BROADCAST));
            ffi::set_clear_2(this.add(ONLINE_LEVEL_FILE_BROADCAST_TO));
        }
        let path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let path = path_storage.create(|dst| {
            ffi::find_file_path(dst, level, K_ANY_PATH as i32, false);
        });
        if !ffi::path_is_valid(path) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_assign(
                    path,
                    tmp_2.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            tmp.create(|dst| {
                                ffi::std_add_5(dst, c_text(c"Data/Levels/"), level);
                            }),
                            K_ANY_PATH as i32,
                            false,
                        );
                    }),
                );
            }
        }
        // The game's levels and the mods' every player has (the same mods are a must)
        if !ffi::path_is_valid(path)
            || !(((*path.add(PATH_SOURCE).cast::<u32>() as i32)
                & ((K_WRITE_DIR as i32) | (K_ABS_PATH as i32)))
                != 0i32)
        {
            return;
        }
        // user folder like "Документы", so no level of the host's own was ever sent)
        let raw_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let raw_value = raw_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        {
            let file: Ptr = ffi::my_fopen(ffi::path_get_full_path(path), c_text(c"rb"));
            if !file.is_null() {
                let mut buffer_storage = Box::pin(Storage::<65536>::new(None));
                let buffer_storage = buffer_storage.as_mut();
                let buffer = buffer_storage.zeroed();
                let mut got: u64 = 0u64;
                while ({
                    got = ffi::fread(buffer, 1i32 as u64, 65536u64, file);
                    got
                } > (0i32 as u64))
                    && (view::characters(raw_value).len() <= 67108864u64)
                {
                    ffi::basic_string_append(raw_value, buffer, got);
                }
                ffi::fclose(file);
            }
        }
        if view::characters(raw_value).is_empty()
            || (view::characters(raw_value).len() > 67108864u64)
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 2589)
                    .bytes(b"Overgrowth Online: the level file ")
                    .c_string(ffi::path_get_full_path(path))
                    .bytes(b" isn't sent (")
                    .number((view::characters(raw_value).len()) as u64)
                    .bytes(b" bytes)")
                    .newline();
            }
            return;
        }
        let Some(packed) = compression::pack(crate::text::bytes(raw_value), 9) else {
            return;
        };
        let chunks = packed.chunks(262144);
        let parts = chunks.len() as i32;
        for (i, bytes) in chunks.enumerate() {
            let label = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let data = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let label = label.create(|p| {
                ffi::init_basic_string(p, level);
            });
            let data = data.create(|p| {
                crate::text::from_bytes(p, bytes.as_ptr().cast_mut(), bytes.len() as u64);
            });
            if conn == 0 {
                ffi::online_send_18(this, label, i as i32, parts, data);
            } else {
                ffi::online_send_to_6(this, conn, label, i as i32, parts, data);
            }
        }
        if (conn as i32) == 0i32 {
            ffi::basic_string_assign_2(this.add(ONLINE_LEVEL_FILE_BROADCAST), level);
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                );
            });
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let peer: Ptr = view::cursor(begin2);
                        {
                            {
                                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_9.create(|dst| {
                                    ffi::set_insert_2(
                                        dst,
                                        this.add(ONLINE_LEVEL_FILE_BROADCAST_TO),
                                        peer.add(PEER_CONN_ID),
                                    );
                                });
                            }
                        }
                    }
                    view::advance_cursor(begin2, 152);
                }
            }
        }
        {
            let place = this.add(ONLINE_LEVEL_FILES_SENT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2615)
                .bytes(b"Overgrowth Online: sent the level file ")
                .text(level)
                .bytes(b" (")
                .number((view::characters(raw_value).len()) as u64)
                .bytes(b" bytes, ")
                .number((packed.len() as u64) as u64)
                .bytes(b" packed)")
                .newline();
        }
    }
}

// Online::ReceiveLevelChunk
pub(crate) unsafe extern "C" fn online_receive_level_chunk(
    this: Ptr,
    name: Ptr,
    part: i32,
    parts: i32,
    bytes: Ptr,
) {
    unsafe {
        if crate::generated::level(crate::text::bytes(name)) {
            return;
        }
        if ((((parts <= 0i32) || (parts > (67108864u64.wrapping_div(262144u64) as i32)))
            || (part < 0i32))
            || (part >= parts))
            || (view::characters(bytes).len() > 262144u64)
        {
            return;
        }
        if ffi::std_different_13(name, this.add(ONLINE_INCOMING_LEVEL))
            || ((view::elements::<32>(this.add(ONLINE_INCOMING_PARTS)).len() as i32) != parts)
        {
            ffi::basic_string_assign_2(this.add(ONLINE_INCOMING_LEVEL), name);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_assign_6(
                    this.add(ONLINE_INCOMING_PARTS),
                    parts as u64,
                    tmp.create(|dst| {
                        ffi::init_basic_string_3(dst);
                    }),
                );
            }
        }
        ffi::basic_string_assign_2(
            view::elements::<32>(this.add(ONLINE_INCOMING_PARTS)).get(part as u64),
            bytes,
        );
        {
            let range1: Ptr = this.add(ONLINE_INCOMING_PARTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let p: Ptr = view::cursor(begin1);
                    {
                        if view::characters(p).is_empty() {
                            return;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        let packed_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let packed = packed_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        {
            let range1_2: Ptr = this.add(ONLINE_INCOMING_PARTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let p_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::basic_string_add_assign(packed, p_2);
                    }
                }
                view::advance_cursor(begin1_2, 32);
            }
        }
        ffi::vector_clear_6(this.add(ONLINE_INCOMING_PARTS));
        let Some(raw) = compression::unpack(crate::text::bytes(packed), 64 << 20) else {
            eprintln!("Discarding invalid or oversize level frame");
            return;
        };
        // Ours under its own name (a name only: nothing from the host chooses a folder)
        let base_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let base = base_storage.create(|dst| {
            ffi::basic_string_substr_2(
                dst,
                name,
                if ffi::basic_string_find_last_of(name, c_text(c"/\x5c")) == u64::MAX {
                    0i32 as u64
                } else {
                    (ffi::basic_string_find_last_of(name, c_text(c"/\x5c")))
                        .wrapping_add(1i32 as u64)
                },
            );
        });
        {
            let range1_3: Ptr = base;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::characters(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::characters(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let c: Ptr = view::cursor(begin1_3);
                    {
                        if !((((ffi::isalnum((*c.cast::<i8>() as u8) as i32) != 0i32)
                            || ((*c.cast::<i8>() as i32) == (95i8 as i32)))
                            || ((*c.cast::<i8>() as i32) == (45i8 as i32)))
                            || ((*c.cast::<i8>() as i32) == (46i8 as i32)))
                        {
                            *c.cast::<i8>() = 95i8;
                        }
                    }
                }
                view::advance_cursor(begin1_3, 1);
            }
        }
        if ((view::characters(base).len() < (5i32 as u64))
            || (ffi::basic_string_compare(
                base,
                view::characters(base).len().wrapping_sub(4i32 as u64),
                4i32 as u64,
                c_text(c".xml"),
            ) != 0i32))
            || ((*(view::characters(base).get(0i32 as u64)).cast::<i8>() as i32) == (46i8 as i32))
        {
            ffi::basic_string_add_assign_2(base, c_text(c".xml"));
        }
        let rel_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let rel = rel_storage.create(|dst| {
            ffi::std_add_5(dst, c_text(c"Data/Levels/_online/"), base);
        });
        let full_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let full = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            full_storage.create(|dst| {
                ffi::std_add_4(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }),
                    rel,
                );
            })
        };
        ffi::create_parent_dirs(full);
        let out_value: Ptr = ffi::my_fopen(view::characters(full).first, c_text(c"wb"));
        let mut written = !out_value.is_null()
            && ffi::fwrite(raw.as_ptr().cast_mut(), 1, raw.len() as u64, out_value)
                == raw.len() as u64;
        if (out_value != NULL) && (ffi::fclose(out_value) != 0i32) {
            written = false;
        }
        if !written {
            {
                crate::logging::Line::new(ERROR, b"__", b"regroup.cpp", 2667)
                    .bytes(b"Overgrowth Online: couldn't write the level file to ")
                    .text(full)
                    .newline();
            }
            return;
        }
        ffi::basic_string_assign_2(ffi::map_at_11(this.add(ONLINE_RECEIVED_LEVELS), name), rel);
        {
            let place = this.add(ONLINE_LEVEL_FILES_RECEIVED);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        ffi::clear_file_lookups();
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2673)
                .bytes(b"Overgrowth Online: got the level file ")
                .text(name)
                .bytes(b" (")
                .number((raw.len() as u64) as u64)
                .bytes(b" bytes) as ")
                .text(rel)
                .newline();
        }
    }
}

// Online::ReceivedLevel
pub(crate) unsafe extern "C" fn online_received_level(output: Ptr, this: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find_7(dst, this.add(ONLINE_RECEIVED_LEVELS), name);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (if ffi::std_equal_7(
                found,
                tmp.create(|dst| {
                    ffi::map_end_12(dst, this.add(ONLINE_RECEIVED_LEVELS));
                }),
            ) {
                ffi::init_basic_string_3(output)
            } else {
                ffi::init_basic_string(
                    output,
                    ffi::rb_tree_const_iterator_get_3(found).add(PAIR_SECOND_17),
                )
            });
            output
        }
    }
}

// Online::SavedLevels
pub(crate) unsafe extern "C" fn online_saved_levels(output: Ptr) -> Ptr {
    unsafe {
        let dir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let dir = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            dir_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }),
                    c_text(c"Data/Levels"),
                );
            })
        };
        let files_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
        let files = files_storage.create(|dst| {
            ffi::init_vector_20(dst);
        });
        let levels_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
        let levels = levels_storage.create(|dst| {
            ffi::init_vector_20(dst);
        });
        if ffi::file_exist(view::characters(dir).first) {
            ffi::get_deep_manifest(view::characters(dir).first, c_text(c""), files);
        }
        {
            let range1: Ptr = files;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let f: Ptr = view::cursor(begin1);
                    {
                        if ((view::characters(f).len() > (4i32 as u64))
                            && (ffi::basic_string_compare(
                                f,
                                view::characters(f).len().wrapping_sub(4i32 as u64),
                                4i32 as u64,
                                c_text(c".xml"),
                            ) == 0i32))
                            && (ffi::basic_string_compare(
                                f,
                                0i32 as u64,
                                8i32 as u64,
                                c_text(c"_online/"),
                            ) != 0i32)
                            && !crate::text::bytes(f).starts_with(b"_gen/")
                        {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::vector_push_back_11(
                                    levels,
                                    tmp_2.create(|dst| {
                                        ffi::std_add_5(dst, c_text(c"Data/Levels/"), f);
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(levels).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(levels).last);
                }),
            );
        }
        ffi::init_vector_21(output, levels);
        output
    }
}

// Online::OwnApiPlayerID
pub(crate) unsafe extern "C" fn online_own_api_player_id(this: Ptr) -> i32 {
    unsafe {
        if !ffi::online_is_active(this) {
            return 1i32.wrapping_neg();
        }
        ffi::online_api_player_id_2(this, ffi::online_local_lobby_leader_player_id(this))
    }
}

// Online::ApiPlayerPeer
pub(crate) unsafe extern "C" fn online_api_player_peer(this: Ptr, player: i32) -> u8 {
    unsafe {
        if ffi::online_is_active(this) && (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL) {
            let mut id: u32 = if player == 0i32 {
                ffi::online_lobby_host_player_id(this)
            } else {
                player as u32
            };
            let found_storage = std::pin::pin!(Storage::<8>::new(None));
            let found = found_storage.create(|dst| {
                ffi::unordered_map_find_3(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id).cast::<u8>(),
                );
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different_3(
                    found,
                    tmp.create(|dst| {
                        ffi::unordered_map_end_3(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                        );
                    }),
                )
            } {
                return *ffi::node_iterator_get_2(found)
                    .add(PAIR_SECOND_2)
                    .add(PLAYER_STATE_PEER_ID)
                    .cast::<u8>();
            }
        }
        0i32 as u8
    }
}

// Online::ApiPlayerIDs
pub(crate) unsafe extern "C" fn online_api_player_i_ds(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ids = ids_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        if ffi::online_is_active(this) {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_3(
                                    ids,
                                    tmp.put(ffi::online_api_player_id_2(
                                        this,
                                        *entry.add(PAIR_FIRST_2).cast::<u32>(),
                                    )),
                                );
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_2(
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(ids).first);
                    }),
                    tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(ids).last);
                    }),
                );
            }
        }
        ffi::init_vector_22(output, ids);
        output
    }
}

// Online::ApiPlayerName
pub(crate) unsafe extern "C" fn online_api_player_name(output: Ptr, this: Ptr, player: i32) -> Ptr {
    unsafe {
        if ffi::online_is_active(this) {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if ffi::online_api_player_id_2(
                                this,
                                *entry.add(PAIR_FIRST_2).cast::<u32>(),
                            ) == player
                            {
                                ffi::init_basic_string(
                                    output,
                                    entry.add(PAIR_SECOND_2).add(PLAYER_STATE_PLAYERNAME),
                                );
                                return output;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        ffi::init_basic_string_3(output);
        output
    }
}

// Online::ApiPlayerCharacter
pub(crate) unsafe extern "C" fn online_api_player_character(this: Ptr, player: i32) -> i32 {
    unsafe {
        if !ffi::online_is_active(this) {
            return 1i32.wrapping_neg();
        }
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if ffi::online_api_player_id_2(this, *entry.add(PAIR_FIRST_2).cast::<u32>())
                            == player
                        {
                            let id: i32 = *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>();
                            if ((sg != NULL) && ffi::scene_graph_does_object_with_id_exist(sg, id))
                                && ((ffi::object_get_type(ffi::scene_graph_get_object_from_id(
                                    sg, id,
                                )) as i32)
                                    == (MOVEMENT_OBJECT as i32))
                            {
                                return id;
                            }
                            return 1i32.wrapping_neg();
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        1i32.wrapping_neg()
    }
}

// Online::CharacterApiPlayer
pub(crate) unsafe extern "C" fn online_character_api_player(this: Ptr, character: i32) -> i32 {
    unsafe {
        if ffi::online_is_active(this) && (character != 1i32.wrapping_neg()) {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if *entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == character
                            {
                                return ffi::online_api_player_id_2(
                                    this,
                                    *entry.add(PAIR_FIRST_2).cast::<u32>(),
                                );
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        1i32.wrapping_neg()
    }
}

// Online::SendScriptMessage
pub(crate) unsafe extern "C" fn online_send_script_message(
    this: Ptr,
    to: i32,
    channel: Ptr,
    text: Ptr,
) -> bool {
    unsafe {
        if !ffi::online_is_active(this) {
            return false;
        }
        if ((view::characters(channel).is_empty()
            || (view::characters(channel).len()
                > *ffi::global_k_script_channel_max().cast::<u64>()))
            || (view::characters(text).len() > *ffi::global_k_script_text_max().cast::<u64>()))
            || (ffi::basic_string_compare(channel, 0i32 as u64, 7i32 as u64, c_text(c"online:"))
                == 0i32)
        {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 2770)
                    .bytes(b"Overgrowth Online script API: a message refused (channel \x22")
                    .text(tmp_2.create(|dst| {
                        ffi::basic_string_substr(dst, channel, 0i32 as u64, 80i32 as u64);
                    }))
                    .bytes(b"\x22, ")
                    .number((view::characters(text).len()) as u64)
                    .bytes(b" bytes; channels 1-")
                    .number((ffi::global_k_script_channel_max()).cast::<u64>().read())
                    .bytes(b" characters, not \x22online:...\x22, text up to ")
                    .number((ffi::global_k_script_text_max()).cast::<u64>().read())
                    .bytes(b" bytes)")
                    .newline();
            }
            return false;
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_script_api_outgoing)));
            ffi::vector_push_back_12(
                this.add(ONLINE_SCRIPT_API_OUTGOING),
                tmp_4.create(|dst| {
                    {
                        zero_bytes(dst, 72);
                        *dst.add(SCRIPT_API_OUTGOING_TO).cast::<i32>() = to;
                        ffi::init_basic_string(dst.add(SCRIPT_API_OUTGOING_CHANNEL), channel);
                        ffi::init_basic_string(dst.add(SCRIPT_API_OUTGOING_TEXT), text);
                    };
                }),
            );
        }
        true
    }
}

// Online::AcceptScriptMessage

// The host about a guest's message: its channel and size, and at most 240 a second from one guest
pub(crate) unsafe extern "C" fn online_accept_script_message(
    this: Ptr,
    mut from: u8,
    channel: Ptr,
    text: Ptr,
) -> bool {
    unsafe {
        let mut ok: bool = ((!view::characters(channel).is_empty()
            && (view::characters(channel).len()
                <= *ffi::global_k_script_channel_max().cast::<u64>()))
            && (view::characters(text).len() <= *ffi::global_k_script_text_max().cast::<u64>()))
            && (ffi::basic_string_compare(channel, 0i32 as u64, 7i32 as u64, c_text(c"online:"))
                != 0i32);
        let rate: Ptr = ffi::map_at_12(
            this.add(ONLINE_SCRIPT_API_RATE),
            (&raw mut from).cast::<u8>(),
        );
        let mut now: f64 = ffi::online_clock_ms();
        if (now - *rate.add(PAIR_FIRST_12).cast::<f64>()) > 1000.0f64 {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::pair_assign(
                    rate,
                    tmp_2.create(|dst| {
                        ffi::init_pair(dst, (&raw mut now).cast::<u8>(), tmp.put(0i32));
                    }),
                );
            }
        }
        ok = ok
            && ({
                let place = rate.add(PAIR_SECOND_18);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                *place.cast::<i32>()
            } <= 240i32);
        if !ok
            && (({
                let place = this.add(ONLINE_SCRIPT_API_DROPPED);
                let previous = *place.cast::<i32>();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                previous
            })
            .wrapping_rem(100i32)
                == 0i32)
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 2790)
                    .bytes(b"Overgrowth Online script API: player ")
                    .number((from as i32) as i32)
                    .bytes(b"'s messages refused (")
                    .number((this.add(ONLINE_SCRIPT_API_DROPPED)).cast::<i32>().read())
                    .bytes(
                        b" so far: a reserved or oversized channel or text, or over 240 a second)",
                    )
                    .newline();
            }
        }
        ok
    }
}

// Online::QueueScriptDelivery
pub(crate) unsafe extern "C" fn online_queue_script_delivery(
    this: Ptr,
    from: i32,
    channel: Ptr,
    text: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_script_api_delivery)));
            ffi::vector_push_back_13(
                this.add(ONLINE_SCRIPT_API_DELIVERIES),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 72);
                        *dst.add(SCRIPT_API_DELIVERY_FROM).cast::<i32>() = from;
                        ffi::init_basic_string(dst.add(SCRIPT_API_DELIVERY_CHANNEL), channel);
                        ffi::init_basic_string(dst.add(SCRIPT_API_DELIVERY_TEXT), text);
                    };
                }),
            );
        }
    }
}

// Online::RelayScriptMessage
pub(crate) unsafe extern "C" fn online_relay_script_message(this: Ptr, ref_value: Ptr, from: u8) {
    unsafe {
        let m: Ptr = ffi::online_message_ref_get_data(ref_value);
        if *m.add(SCRIPT_MESSAGE_TO).cast::<i32>() == -1i32 {
            ffi::online_relay_from_peer(this, ref_value, from);
        } else {
            if *m.add(SCRIPT_MESSAGE_TO).cast::<i32>() > 0i32 {
                let recipient: u8 =
                    ffi::online_api_player_peer(this, *m.add(SCRIPT_MESSAGE_TO).cast::<i32>());
                {
                    let range3: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let peer: Ptr = view::cursor(begin3);
                            {
                                if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32)
                                    == (recipient as i32)
                                {
                                    ffi::online_send_to_5(
                                        this,
                                        *peer.add(PEER_CONN_ID).cast::<u8>(),
                                        ref_value,
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 152);
                    }
                }
            }
        }
    }
}

// Online::UpdateScriptApi
pub(crate) unsafe extern "C" fn online_update_script_api(this: Ptr) {
    unsafe {
        // What scripts sent since the last update (queued: a script may run inside message handling,
        // with the peers locked)
        if ffi::online_is_active(this)
            && !(view::elements::<72>(this.add(ONLINE_SCRIPT_API_OUTGOING)).is_empty())
        {
            let me: i32 = ffi::online_own_api_player_id(this);
            let outgoing_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_17)));
            let outgoing = outgoing_storage.create(|dst| {
                ffi::init_vector_23(dst);
            });
            ffi::vector_swap(outgoing, this.add(ONLINE_SCRIPT_API_OUTGOING));
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                );
            });
            {
                let range2: Ptr = outgoing;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let out_value: Ptr = view::cursor(begin2);
                        {
                            let recipient: u8 = ffi::online_api_player_peer(
                                this,
                                *out_value.add(SCRIPT_API_OUTGOING_TO).cast::<i32>(),
                            );
                            if ((recipient as i32) != 0i32)
                                && ((recipient as i32) == (ffi::online_local_peer_id(this) as i32))
                            {
                                ffi::online_queue_script_delivery(
                                    this,
                                    me,
                                    out_value.add(SCRIPT_API_OUTGOING_CHANNEL),
                                    out_value.add(SCRIPT_API_OUTGOING_TEXT),
                                );
                            } else {
                                if ffi::online_is_client(this) {
                                    {
                                        let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::online_send_19(
                                            this,
                                            *out_value.add(SCRIPT_API_OUTGOING_TO).cast::<i32>(),
                                            me,
                                            tmp.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    out_value.add(SCRIPT_API_OUTGOING_CHANNEL),
                                                );
                                            }),
                                            tmp_2.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    out_value.add(SCRIPT_API_OUTGOING_TEXT),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if *out_value.add(SCRIPT_API_OUTGOING_TO).cast::<i32>() == -1i32
                                    {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::online_send_19(
                                                this,
                                                *out_value
                                                    .add(SCRIPT_API_OUTGOING_TO)
                                                    .cast::<i32>(),
                                                me,
                                                tmp_3.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        out_value.add(SCRIPT_API_OUTGOING_CHANNEL),
                                                    );
                                                }),
                                                tmp_4.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        out_value.add(SCRIPT_API_OUTGOING_TEXT),
                                                    );
                                                }),
                                            );
                                        }
                                    } else {
                                        let ref_value_storage = std::pin::pin!(Storage::<4>::new(
                                            Some(ffi::drop_online_message_ref)
                                        ));
                                        let ref_value = {
                                            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ref_value_storage.create(|dst| {
                                                ffi::online_message_handler_template_create_4(
                                                    dst,
                                                    ffi::global_message_handler(),
                                                    *out_value
                                                        .add(SCRIPT_API_OUTGOING_TO)
                                                        .cast::<i32>(),
                                                    me,
                                                    tmp_5.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            out_value
                                                                .add(SCRIPT_API_OUTGOING_CHANNEL),
                                                        );
                                                    }),
                                                    tmp_6.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            out_value.add(SCRIPT_API_OUTGOING_TEXT),
                                                        );
                                                    }),
                                                );
                                            })
                                        };
                                        {
                                            let range6: Ptr =
                                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                                    .add(ONLINE_SESSION_CONNECTED_PEERS);
                                            let begin6_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin6 = begin6_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<152>(range6).first,
                                                );
                                            });
                                            let end6_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end6 = end6_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<152>(range6).last,
                                                );
                                            });
                                            while view::cursor(begin6) != view::cursor(end6) {
                                                {
                                                    let peer: Ptr = view::cursor(begin6);
                                                    {
                                                        if (*peer.add(PEER_PEER_ID).cast::<u8>()
                                                            as i32)
                                                            == (recipient as i32)
                                                        {
                                                            ffi::online_send_to_5(
                                                                this,
                                                                *peer
                                                                    .add(PEER_CONN_ID)
                                                                    .cast::<u8>(),
                                                                ref_value,
                                                            );
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin6, 152);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        } else {
            if !ffi::online_is_active(this) {
                ffi::vector_clear_11(this.add(ONLINE_SCRIPT_API_OUTGOING));
                ffi::map_clear_9(this.add(ONLINE_SCRIPT_API_RATE));
            }
        }
        // Players who came and went since the last update: the "online:joined" / "online:left" events
        // (everyone left when the session ends)
        let now_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_3)));
        let now = now_storage.create(|dst| {
            ffi::init_map_3(dst);
        });
        if ffi::online_is_active(this) {
            {
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                let range2_2: Ptr = tmp_7.create(|dst| {
                    ffi::online_api_player_i_ds(dst, this);
                });
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let mut id: i32 = *view::cursor(begin2_2).cast::<i32>();
                        {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    ffi::map_at_13(now, (&raw mut id).cast::<u8>()),
                                    tmp_8.create(|dst| {
                                        ffi::online_api_player_name(dst, this, id);
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
        }
        {
            let range1: Ptr = this.add(ONLINE_SCRIPT_API_PLAYERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_8(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_13(dst, range1);
            });
            while ffi::std_different_15(begin1, end1) {
                {
                    let known: Ptr = ffi::rb_tree_iterator_star_5(begin1);
                    {
                        if {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_8(
                                tmp_9.create(|dst| {
                                    ffi::map_find_8(dst, now, known.add(PAIR_FIRST_13));
                                }),
                                tmp_10.create(|dst| {
                                    ffi::map_end_13(dst, now);
                                }),
                            )
                        } {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_queue_script_delivery(
                                    this,
                                    *known.add(PAIR_FIRST_13).cast::<i32>(),
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"online:left"));
                                    }),
                                    known.add(PAIR_SECOND_19),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_7(begin1);
            }
        }
        {
            let range1_2: Ptr = now;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_8(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_13(dst, range1_2);
            });
            while ffi::std_different_15(begin1_2, end1_2) {
                {
                    let player: Ptr = ffi::rb_tree_iterator_star_5(begin1_2);
                    {
                        if {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_8(
                                tmp_12.create(|dst| {
                                    ffi::map_find_8(
                                        dst,
                                        this.add(ONLINE_SCRIPT_API_PLAYERS),
                                        player.add(PAIR_FIRST_13),
                                    );
                                }),
                                tmp_13.create(|dst| {
                                    ffi::map_end_13(dst, this.add(ONLINE_SCRIPT_API_PLAYERS));
                                }),
                            )
                        } {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_queue_script_delivery(
                                    this,
                                    *player.add(PAIR_FIRST_13).cast::<i32>(),
                                    tmp_14.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"online:joined"));
                                    }),
                                    player.add(PAIR_SECOND_19),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_7(begin1_2);
            }
        }
        ffi::map_swap(this.add(ONLINE_SCRIPT_API_PLAYERS), now);
        // Deliveries: to every script listening on the channel (a script may queue more meanwhile:
        // those go with the next update)
        if !(view::elements::<72>(this.add(ONLINE_SCRIPT_API_DELIVERIES)).is_empty()) {
            let deliveries_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_18)));
            let deliveries = deliveries_storage.create(|dst| {
                ffi::init_vector_24(dst);
            });
            ffi::vector_swap_2(deliveries, this.add(ONLINE_SCRIPT_API_DELIVERIES));
            {
                let range2_3: Ptr = deliveries;
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let d: Ptr = view::cursor(begin2_3);
                        {
                            ffi::as_context_deliver_online_message(
                                *d.add(SCRIPT_API_DELIVERY_FROM).cast::<i32>(),
                                d.add(SCRIPT_API_DELIVERY_CHANNEL),
                                d.add(SCRIPT_API_DELIVERY_TEXT),
                            );
                        }
                    }
                    view::advance_cursor(begin2_3, 72);
                }
            }
        }
    }
}

// Online::RelayFromPeer
pub(crate) unsafe extern "C" fn online_relay_from_peer(this: Ptr, ref_value: Ptr, from: u8) {
    unsafe {
        if !ffi::online_is_hosting(this) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            return;
        }
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let peer: Ptr = view::cursor(begin1);
                    {
                        if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32) != (from as i32) {
                            ffi::online_send_to_5(
                                this,
                                *peer.add(PEER_CONN_ID).cast::<u8>(),
                                ref_value,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::SendHitRequest
pub(crate) unsafe extern "C" fn online_send_hit_request(
    this: Ptr,
    target: i32,
    type_value: Ptr,
    attack_path: Ptr,
    mut dir: crate::view::Components<3>,
    mut pos: crate::view::Components<3>,
    attacker: i32,
    damage_mult: f32,
    knockback_mult: f32,
    max_range: f32,
) {
    let dir = (&raw mut dir).cast::<u8>();
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        if !ffi::online_is_active(this) || ffi::online_is_local_avatar(this, target) {
            return;
        }
        let ref_value_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
        let ref_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ref_value_storage.create(|dst| {
                ffi::online_message_handler_template_create_5(
                    dst,
                    ffi::global_message_handler(),
                    ffi::online_get_original_id(this, attacker),
                    ffi::online_get_original_id(this, target),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, type_value);
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, attack_path);
                    }),
                    tmp_3.create(|dst| {
                        copy_bytes(dir, dst, 12);
                    }),
                    tmp_4.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    damage_mult,
                    knockback_mult,
                    max_range,
                );
            })
        };
        let request: Ptr = ffi::online_message_ref_get_data(ref_value);
        *request.add(HIT_REQUEST_SRC_MS).cast::<u32>() = ffi::online_clock_ms() as u32;
        {
            let tmp_5 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_tuple)));
            *(ffi::map_at_14(
                this.add(ONLINE_PENDING_HIT_REQUESTS),
                tmp_5.create(|dst| {
                    ffi::std_make_tuple(
                        dst,
                        request.add(HIT_REQUEST_ATTACKER),
                        request.add(HIT_REQUEST_TARGET),
                        type_value,
                    );
                }),
            ))
            .cast::<u32>() = *request.add(HIT_REQUEST_SRC_MS).cast::<u32>();
        }
        ffi::online_send_to_owner_of(this, target, ref_value, false);
        ffi::atomic_base_next(this.add(ONLINE_HITS_REQUESTED));
    }
}

// (anonymous namespace)::KnownHitType
pub(crate) unsafe extern "C" fn anonymous_namespace_known_hit_type(type_value: Ptr) -> bool {
    unsafe {
        ((ffi::std_equal(type_value, c_text(c"blockprepare"))
            || ffi::std_equal(type_value, c_text(c"attackimpact")))
            || ffi::std_equal(type_value, c_text(c"attackblocked")))
            || ffi::std_equal(type_value, c_text(c"grabbed"))
    }
}

// (anonymous namespace)::CharacterByID
pub(crate) unsafe extern "C" fn anonymous_namespace_character_by_id(id: i32) -> Ptr {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        if (o != NULL) && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)) {
            o
        } else {
            NULL
        }
    }
}

// Online::NetworkWasHit

// A script of ours hit a character another machine runs: ask its owner, and
// give the attack the usual guess meanwhile (aschar.as values: _miss 0,
// _hit 2, _block_impact 3). The reach the defender checks against is ours.
pub(crate) unsafe extern "C" fn online_network_was_hit(
    this: Ptr,
    target: Ptr,
    type_value: Ptr,
    attack_path: Ptr,
    mut dir: crate::view::Components<3>,
    mut pos: crate::view::Components<3>,
    attacker: i32,
    damage_mult: f32,
    knockback_mult: f32,
) -> i32 {
    let dir = (&raw mut dir).cast::<u8>();
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let a: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, attacker)
        } else {
            NULL
        };
        let reach: f32 = if a != NULL {
            ffi::distance(
                ffi::object_get_translation(a),
                target.add(MOVEMENT_OBJECT_POSITION),
            )
        } else {
            0.0f32
        };
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_hit_request(
                this,
                ffi::object_get_id(target),
                type_value,
                attack_path,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(dir, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                attacker,
                damage_mult,
                knockback_mult,
                reach,
            );
        }
        if ffi::std_equal(type_value, c_text(c"attackimpact")) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return if ffi::movement_object_network_vitals_supported(target)
                    && (ffi::movement_object_as_get_int_var(
                        target,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                        }),
                    ) != 0i32)
                {
                    0i32
                } else {
                    2i32
                };
            }
        } else {
            if ffi::std_equal(type_value, c_text(c"attackblocked")) {
                return 3i32;
            }
        }
        0i32
    }
}

// Online::ReceiveHitRequest

// We run the defender: decide the hit on its own state, as its player saw it
pub(crate) unsafe extern "C" fn online_receive_hit_request(
    this: Ptr,
    ref_value: Ptr,
    m: Ptr,
    from: u8,
) {
    unsafe {
        if !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            || !(ffi::anonymous_namespace_known_hit_type(m.add(HIT_REQUEST_TYPE)))
        {
            return;
        }
        let target_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_REQUEST_TARGET).cast::<i32>());
        let attacker_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_REQUEST_ATTACKER).cast::<i32>());
        let target: Ptr = ffi::anonymous_namespace_character_by_id(target_id);
        let attacker: Ptr = ffi::anonymous_namespace_character_by_id(attacker_id);
        if ((target.is_null() || attacker.is_null())
            || (!(view::characters(m.add(HIT_REQUEST_ATTACK_PATH)).is_empty())
                && !(ffi::online_utility_is_safe_asset_path(m.add(HIT_REQUEST_ATTACK_PATH)))))
            || !(ffi::anonymous_namespace_lich_hit_validate(
                m.add(HIT_REQUEST_DIR),
                m.add(HIT_REQUEST_POS),
                m.add(HIT_REQUEST_DAMAGE_MULT),
                m.add(HIT_REQUEST_KNOCKBACK_MULT),
            ))
        {
            return;
        }
        if ffi::online_is_hosting(this)
            && (ffi::online_get_avatar_owner(this, attacker_id) != (from as u32))
        {
            return;
        }
        if !ffi::online_is_local_avatar(this, target_id) {
            if ffi::online_is_hosting(this) {
                ffi::online_send_to_owner_of(this, target_id, ref_value, true);
            }
            return;
        }
        // Shown in the past here (a proxy): hold it until we see the attacker land it
        let wait: f64 = ffi::anonymous_namespace_lich_hit_wait(
            *attacker.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>(),
            *m.add(HIT_REQUEST_SRC_MS).cast::<u32>(),
            ffi::buffer_render_src_ms(attacker.add(MOVEMENT_OBJECT_NET_BUFFER)),
        );
        if wait > 0.0f64 {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_held_hit)));
                ffi::vector_push_back_14(
                    this.add(ONLINE_HELD_HITS),
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            ffi::init_online_message_ref(dst.add(HELD_HIT_REF), ref_value);
                            *dst.add(HELD_HIT_FROM).cast::<u8>() = from;
                            *dst.add(HELD_HIT_RESOLVE_AT_MS).cast::<f64>() =
                                ffi::online_clock_ms() + wait;
                        };
                    }),
                );
            }
            return;
        }
        ffi::online_resolve_hit_request(this, m, true);
    }
}

// Online::LogLinks

// Every 10 s: how each connection does (a drop shows what led to it)
pub(crate) unsafe extern "C" fn online_log_links(this: Ptr) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let peer: Ptr = view::cursor(begin1);
                    {
                        let s_storage = std::pin::pin!(Storage::<56>::new(None));
                        let s = s_storage.create(|dst| {
                            zero_bytes(dst, 56);
                        });
                        ffi::online_get_connection_status(this, peer, s);
                        {
                            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 2974)
                                .bytes(b"Link peer ")
                                .number((*peer.add(PEER_PEER_ID).cast::<u8>() as i32) as i32)
                                .bytes(b": ping ")
                                .number((s.add(CONNECTION_STATUS_MS_PING)).cast::<i32>().read())
                                .bytes(b" ms, quality ")
                                .float(
                                    (s.add(CONNECTION_STATUS_CONNECTION_QUALITY_LOCAL))
                                        .cast::<f32>()
                                        .read(),
                                )
                                .bytes(b"/")
                                .float(
                                    (s.add(CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE))
                                        .cast::<f32>()
                                        .read(),
                                )
                                .bytes(b", out ")
                                .number(
                                    (*s.add(CONNECTION_STATUS_OUT_BYTES_PER_SEC).cast::<f32>()
                                        as i32) as i32,
                                )
                                .bytes(b" B/s, in ")
                                .number(
                                    (*s.add(CONNECTION_STATUS_IN_BYTES_PER_SEC).cast::<f32>()
                                        as i32) as i32,
                                )
                                .bytes(b" B/s, rate ")
                                .number(
                                    (s.add(CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND))
                                        .cast::<i32>()
                                        .read(),
                                )
                                .bytes(b", pending ")
                                .number(
                                    (s.add(CONNECTION_STATUS_PENDING_RELIABLE))
                                        .cast::<i32>()
                                        .read(),
                                )
                                .bytes(b"+")
                                .number(
                                    (s.add(CONNECTION_STATUS_PENDING_UNRELIABLE))
                                        .cast::<i32>()
                                        .read(),
                                )
                                .bytes(b" (unacked ")
                                .number(
                                    (s.add(CONNECTION_STATUS_SENT_UNACKED_RELIABLE))
                                        .cast::<i32>()
                                        .read(),
                                )
                                .bytes(b"), queue ")
                                .number(
                                    ((*s.add(CONNECTION_STATUS_USEC_QUEUE_TIME).cast::<i64>())
                                        .wrapping_div(1000i32 as i64))
                                        as i64,
                                )
                                .bytes(b" ms")
                                .newline();
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::ResolveHeldHits

// Held hits whose attacker we now show landing them (main thread, LateUpdate)
pub(crate) unsafe extern "C" fn online_resolve_held_hits(this: Ptr) {
    unsafe {
        let now: f64 = ffi::online_clock_ms();
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(this.add(ONLINE_HELD_HITS)).first);
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(it)
                    != view::cursor(tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<16>(this.add(ONLINE_HELD_HITS)).last,
                        );
                    }))
            } {
                'body_1: {
                    if *view::cursor(it).add(HELD_HIT_RESOLVE_AT_MS).cast::<f64>() > now {
                        view::advance_cursor(it, 16);
                        break 'body_1;
                    }
                    ffi::online_resolve_hit_request(
                        this,
                        ffi::online_message_ref_get_data(view::cursor(it).add(HELD_HIT_REF)),
                        false,
                    );
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            it,
                            tmp_3.create(|dst| {
                                ffi::vector_erase_5(
                                    dst,
                                    this.add(ONLINE_HELD_HITS),
                                    tmp_2.create(|dst| {
                                        ffi::init_normal_iterator_5(dst, it);
                                    }),
                                );
                            }),
                        );
                    }
                }
            }
        }
    }
}

// Online::ResolveHitRequest
pub(crate) unsafe extern "C" fn online_resolve_hit_request(this: Ptr, m: Ptr, peers_locked: bool) {
    unsafe {
        let target_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_REQUEST_TARGET).cast::<i32>());
        let attacker_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_REQUEST_ATTACKER).cast::<i32>());
        let target: Ptr = ffi::anonymous_namespace_character_by_id(target_id);
        let attacker: Ptr = ffi::anonymous_namespace_character_by_id(attacker_id);
        if ((target == NULL) || (attacker == NULL)) || !ffi::online_is_local_avatar(this, target_id)
        {
            return;
        }
        let mut result_2: i32 = 0i32;
        // Within the attacker's reach as it saw it, and within any melee reach here
        // whatever it claims (a guest's word: no hits from across the map)
        let attacker_position_storage = std::pin::pin!(Storage::<12>::new(None));
        let attacker_position = attacker_position_storage.create(|dst| {
            copy_bytes(attacker.add(MOVEMENT_OBJECT_POSITION), dst, 12);
        });
        let mut oldest: u32 = 0i32 as u32;
        let mut newest: u32 = 0i32 as u32;
        if *attacker.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>()
            && (*m.add(HIT_REQUEST_SRC_MS).cast::<u32>() != 0u32)
        {
            ffi::buffer_source_time_range(
                attacker.add(MOVEMENT_OBJECT_NET_BUFFER),
                (&raw mut oldest).cast::<u8>(),
                (&raw mut newest).cast::<u8>(),
            );
            ffi::buffer_position_at(
                attacker.add(MOVEMENT_OBJECT_NET_BUFFER),
                *m.add(HIT_REQUEST_SRC_MS).cast::<u32>(),
                attacker_position,
            );
        }
        let impact: i32 = ffi::anonymous_namespace_lich_hit_resolve(
            attacker_position,
            target.add(MOVEMENT_OBJECT_POSITION),
            *m.add(HIT_REQUEST_MAX_RANGE).cast::<f32>(),
            ffi::std_equal(m.add(HIT_REQUEST_TYPE), c_text(c"attackblocked")),
            *m.add(HIT_REQUEST_SRC_MS).cast::<u32>(),
            oldest,
            newest,
        );
        if impact != REACH {
            ffi::atomic_base_next(this.add(ONLINE_HITS_OUT_OF_RANGE));
        }
        if impact != MISS {
            {
                let place = this.add(ONLINE_OWNED_SCRIPT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                result_2 = ffi::movement_object_resolve_remote_hit(
                    target,
                    m.add(HIT_REQUEST_TYPE),
                    m.add(HIT_REQUEST_ATTACK_PATH),
                    tmp.create(|dst| {
                        copy_bytes(m.add(HIT_REQUEST_DIR), dst, 12);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(m.add(HIT_REQUEST_POS), dst, 12);
                    }),
                    attacker_id,
                    *m.add(HIT_REQUEST_DAMAGE_MULT).cast::<f32>(),
                    *m.add(HIT_REQUEST_KNOCKBACK_MULT).cast::<f32>(),
                );
            }
            {
                let place = this.add(ONLINE_OWNED_SCRIPT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
        }
        ffi::atomic_base_next(this.add(ONLINE_HITS_RESOLVED));
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
            ffi::online_send_to_owner_of(
                this,
                attacker_id,
                tmp_4.create(|dst| {
                    ffi::online_message_handler_template_create_6(
                        dst,
                        ffi::global_message_handler(),
                        *m.add(HIT_REQUEST_ATTACKER).cast::<i32>(),
                        *m.add(HIT_REQUEST_TARGET).cast::<i32>(),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, m.add(HIT_REQUEST_TYPE));
                        }),
                        result_2,
                        *m.add(HIT_REQUEST_SRC_MS).cast::<u32>(),
                    );
                }),
                peers_locked,
            );
        }
    }
}

// Online::ReceiveHitResult

// We run the attacker: act on the defender's answer (a block or dodge staggers us)
pub(crate) unsafe extern "C" fn online_receive_hit_result(
    this: Ptr,
    ref_value: Ptr,
    m: Ptr,
    from: u8,
) {
    unsafe {
        if !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            || !(ffi::anonymous_namespace_known_hit_type(m.add(HIT_RESULT_TYPE)))
        {
            return;
        }
        let attacker_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_RESULT_ATTACKER).cast::<i32>());
        let target_id: i32 =
            ffi::online_get_object_id(this, *m.add(HIT_RESULT_TARGET).cast::<i32>());
        let attacker: Ptr = ffi::anonymous_namespace_character_by_id(attacker_id);
        if (attacker == NULL)
            || (ffi::online_is_hosting(this)
                && (ffi::online_get_avatar_owner(this, target_id) != (from as u32)))
        {
            return;
        }
        if !ffi::online_is_local_avatar(this, attacker_id) {
            if ffi::online_is_hosting(this) {
                ffi::online_send_to_owner_of(this, attacker_id, ref_value, true);
            }
            return;
        }
        let key_value_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_tuple)));
        let key_value = key_value_storage.create(|dst| {
            ffi::std_make_tuple_2(
                dst,
                m.add(HIT_RESULT_ATTACKER),
                m.add(HIT_RESULT_TARGET),
                m.add(HIT_RESULT_TYPE),
            );
        });
        let pending_storage = std::pin::pin!(Storage::<8>::new(None));
        let pending = pending_storage.create(|dst| {
            ffi::map_find_9(dst, this.add(ONLINE_PENDING_HIT_REQUESTS), key_value);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_9(
                pending,
                tmp.create(|dst| {
                    ffi::map_end_14(dst, this.add(ONLINE_PENDING_HIT_REQUESTS));
                }),
            ) || !(ffi::anonymous_namespace_lich_hit_answer(
                *ffi::rb_tree_iterator_get_7(pending)
                    .add(PAIR_SECOND_20)
                    .cast::<u32>(),
                *m.add(HIT_RESULT_REQUEST_MS).cast::<u32>(),
                ffi::online_clock_ms() as u32,
            ))
        } {
            ffi::atomic_base_next(this.add(ONLINE_STALE_HIT_RESULTS));
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            tmp_3.create(|dst| {
                ffi::map_erase_5(
                    dst,
                    this.add(ONLINE_PENDING_HIT_REQUESTS),
                    tmp_2.create(|dst| {
                        copy_bytes(pending, dst, 8);
                    }),
                );
            });
        }
        ffi::atomic_base_next(this.add(ONLINE_HIT_RESULTS));
        let t_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let t = t_storage.create(|dst| {
            ffi::std_to_string(dst, target_id);
        });
        let r_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let r = r_storage.create(|dst| {
            ffi::std_to_string(dst, *m.add(HIT_RESULT_RESULT).cast::<i32>());
        });
        if {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_has_function(
                attacker,
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(
                        dst,
                        c_text(c"void OnHitResult(int target, const string &in type, int result)"),
                    );
                }),
            )
        } {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    attacker,
                    tmp_10.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_8.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_7.create(|dst| {
                                                ffi::std_add_4(
                                                    dst,
                                                    tmp_6.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            tmp_5.create(|dst| {
                                                                ffi::std_add_5(
                                                                    dst,
                                                                    c_text(c"OnHitResult("),
                                                                    t,
                                                                );
                                                            }),
                                                            c_text(c", \x22"),
                                                        );
                                                    }),
                                                    m.add(HIT_RESULT_TYPE),
                                                );
                                            }),
                                            c_text(c"\x22, "),
                                        );
                                    }),
                                    r,
                                );
                            }),
                            c_text(c");"),
                        );
                    }),
                );
            }
        } else {
            if ffi::std_equal(m.add(HIT_RESULT_TYPE), c_text(c"blockprepare")) {
                // aschar.as (1.4 and later): a block switches the attack to its
                // blocked animation while the impact is still ahead; a dodge staggers
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::movement_object_execute(
                        attacker,
                         tmp_18.create(|dst|{
                            ffi::std_add_2(
                                dst,
                                 tmp_17.create(|dst|{
                                    ffi::std_add_4(
                                        dst,
                                         tmp_16.create(|dst|{
                                            ffi::std_add_2(
                                                dst,
                                                 tmp_15.create(|dst|{
                                                    ffi::std_add_4(
                                                        dst,
                                                         tmp_14.create(|dst|{
                                                            ffi::std_add_2(
                                                                dst,
                                                                 tmp_13.create(|dst|{
                                                                    ffi::std_add_4(
                                                                        dst,
                                                                         tmp_12.create(|dst|{
                                                                            ffi::std_add_2(
                                                                                dst,
                                                                                 tmp_11.create(|dst|{
                                                                                    ffi::std_add_5(dst, c_text(c"if(state == _attack_state && target_id == "), t);
                                                                                }),
                                                                                 c_text(c") { if(")
                                                                            );
                                                                        }),
                                                                         r
                                                                    );
                                                                }),
                                                                 c_text(
                                                                    c" == _going_to_block && attack_getter.GetAsLayer() != 1 && knife_layer_id == -1 && this_mo.rigged_object().anim_client().GetTimeUntilEvent(\x22attackimpact\x22) > 0.0f) { HandleAIEvent(_attack_failed); SwitchToBlockedAnim(); } else if("
                                                                )
                                                            );
                                                        }),
                                                         r
                                                    );
                                                }),
                                                 c_text(
                                                    c" == _going_to_dodge) { HandleAIEvent(_attack_failed); block_stunned = 0.5f; block_stunned_by_id = "
                                                )
                                            );
                                        }),
                                         t
                                    );
                                }),
                                 c_text(c"; } }")
                            );
                        })
                    );
                }
            } else {
                // A delayed impact from a previous opponent cannot grant that opponent
                // a fresh counter-throw after this attack has ended or changed target.
                {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::movement_object_execute(
                        attacker,
                         tmp_28.create(|dst|{
                            ffi::std_add_2(
                                dst,
                                 tmp_27.create(|dst|{
                                    ffi::std_add_4(
                                        dst,
                                         tmp_26.create(|dst|{
                                            ffi::std_add_2(
                                                dst,
                                                 tmp_25.create(|dst|{
                                                    ffi::std_add_4(
                                                        dst,
                                                         tmp_24.create(|dst|{
                                                            ffi::std_add_2(
                                                                dst,
                                                                 tmp_23.create(|dst|{
                                                                    ffi::std_add_4(
                                                                        dst,
                                                                         tmp_22.create(|dst|{
                                                                            ffi::std_add_2(
                                                                                dst,
                                                                                 tmp_21.create(|dst|{
                                                                                    ffi::std_add_4(
                                                                                        dst,
                                                                                         tmp_20.create(|dst|{
                                                                                            ffi::std_add_2(
                                                                                                dst,
                                                                                                 tmp_19.create(|dst|{
                                                                                                    ffi::std_add_5(dst, c_text(c"if(state == _attack_state && target_id == "), t);
                                                                                                }),
                                                                                                 c_text(c") { if(")
                                                                                            );
                                                                                        }),
                                                                                         r
                                                                                    );
                                                                                }),
                                                                                 c_text(c" == _block_impact) { block_stunned = 0.5f; block_stunned_by_id = ")
                                                                            );
                                                                        }),
                                                                         t
                                                                    );
                                                                }),
                                                                 c_text(c"; } else if(")
                                                            );
                                                        }),
                                                         r
                                                    );
                                                }),
                                                 c_text(
                                                    c" == _going_to_dodge) { HandleAIEvent(_attack_failed); block_stunned = 0.5f; block_stunned_by_id = "
                                                )
                                            );
                                        }),
                                         t
                                    );
                                }),
                                 c_text(c"; } }")
                            );
                        })
                    );
                }
            }
        }
    }
}

// Online::BroadcastOwnerOverride
pub(crate) unsafe extern "C" fn online_broadcast_owner_override(
    this: Ptr,
    cid: i32,
    owner: u32,
    active: bool,
    max_seconds: f32,
    except: u8,
    peers_locked: bool,
    choke_actor: i32,
) {
    unsafe {
        let ref_value_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
        let ref_value = ref_value_storage.create(|dst| {
            ffi::online_message_handler_template_create_7(
                dst,
                ffi::global_message_handler(),
                cid,
                owner as i32,
                active,
                max_seconds,
            );
        });
        *ffi::online_message_ref_get_data(ref_value)
            .add(OWNER_OVERRIDE_CHOKE_ACTOR)
            .cast::<i32>() = choke_actor;
        if ffi::online_is_client(this) {
            ffi::online_send_13(this, ref_value);
            return;
        }
        let conns_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_16)));
        let conns = conns_storage.create(|dst| {
            ffi::init_vector_17(dst);
        });
        {
            let guard_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_unique_lock)));
            let guard = {
                guard_storage.create(|dst| {
                    ffi::init_unique_lock(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                    );
                })
            };
            if !peers_locked {
                ffi::unique_lock_lock(guard);
            }
            {
                let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<152>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let peer: Ptr = view::cursor(begin1);
                        {
                            if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32) != (except as i32) {
                                ffi::vector_push_back_15(conns, peer.add(PEER_CONN_ID));
                            }
                        }
                    }
                    view::advance_cursor(begin1, 152);
                }
            }
        }
        {
            let range1_2: Ptr = conns;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let conn: u8 = *view::cursor(begin1_2).cast::<u8>();
                    {
                        ffi::online_send_to_5(this, conn, ref_value);
                    }
                }
                view::advance_cursor(begin1_2, 1);
            }
        }
    }
}

// Online::TakeOver

// Take a character another machine runs, for a throw, choke or drag that
// starts now on ours. True if we run it now (or always did).
pub(crate) unsafe extern "C" fn online_take_over(
    this: Ptr,
    id: i32,
    max_seconds: f32,
    choke_actor: i32,
) -> bool {
    unsafe {
        if !ffi::online_is_active(this) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            return true;
        }
        if ffi::online_is_local_avatar(this, id) {
            return true;
        }
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        if (o == NULL) || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32)) {
            return false;
        }
        {
            // A copy gone non-finite here isn't taken over: run here, its NaN
            // would reach this machine's physics (a user's crash, 2026-10-19)
            let mo: Ptr = o;
            let mut finite: bool = ffi::finite3(mo.add(MOVEMENT_OBJECT_POSITION))
                && ffi::finite3(mo.add(MOVEMENT_OBJECT_VELOCITY));
            {
                let range1: Ptr = ffi::movement_object_rigged_object(mo)
                    .add(RIGGED_OBJECT_SKELETON)
                    .add(SKELETON_PHYSICS_BONES);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let b: Ptr = view::cursor(begin1);
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                finite = finite
                                    && ((*b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>() == NULL)
                                        || ffi::finite3(tmp.create(|dst| {
                                            ffi::mat4_get_translation_part(
                                                (*b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>())
                                                    .add(BULLET_OBJECT_TRANSFORM),
                                            )
                                            .store(dst);
                                        })));
                            }
                        }
                    }
                    view::advance_cursor(begin1, 112);
                }
            }
            if !finite {
                {
                    crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 3130)
                        .bytes(b"Overgrowth Online: character ")
                        .number((id) as i32)
                        .bytes(b" is non-finite here: not taken over")
                        .newline();
                }
                return false;
            }
        }
        // Just handed back (a revived teammate's body goes home to get up): a hand
        // still on the grab key doesn't take it again for a moment
        let mut cid: i32 = ffi::online_get_original_id(this, id);
        let back_storage = std::pin::pin!(Storage::<8>::new(None));
        let back = back_storage.create(|dst| {
            ffi::unordered_map_find_8(
                dst,
                this.add(ONLINE_HANDED_BACK_MS),
                (&raw mut cid).cast::<u8>(),
            );
        });
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_8(
                back,
                tmp_3.create(|dst| {
                    ffi::unordered_map_end_8(dst, this.add(ONLINE_HANDED_BACK_MS));
                }),
            ) && ((ffi::online_clock_ms()
                - *ffi::node_iterator_get_5(back)
                    .add(PAIR_SECOND_21)
                    .cast::<f64>())
                < 2000.0f64)
        } {
            return false;
        }
        let e: Ptr = ffi::unordered_map_at_9(
            this.add(ONLINE_OWNER_OVERRIDES),
            (&raw mut cid).cast::<u8>(),
        );
        *e.add(OWNER_OVERRIDE_ENTRY_OWNER).cast::<u32>() =
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>();
        *e.add(OWNER_OVERRIDE_ENTRY_SINCE_MS).cast::<f64>() = ffi::online_clock_ms();
        *e.add(OWNER_OVERRIDE_ENTRY_MAX_MS).cast::<f64>() = (max_seconds as f64) * 1000.0f64;
        ffi::movement_object_set_network_proxy(o, false);
        ffi::online_broadcast_owner_override(
            this,
            cid,
            *e.add(OWNER_OVERRIDE_ENTRY_OWNER).cast::<u32>(),
            true,
            max_seconds,
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>() as u8,
            false,
            if choke_actor == 1i32.wrapping_neg() {
                1i32.wrapping_neg()
            } else {
                ffi::online_get_original_id(this, choke_actor)
            },
        );
        ffi::atomic_base_next(this.add(ONLINE_TAKEOVERS));
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 3151)
                .bytes(b"Took over character ")
                .number((id) as i32)
                .bytes(b" for up to ")
                .float((max_seconds) as f32)
                .bytes(b" s")
                .newline();
        }
        true
    }
}

// Online::ReleaseTakeOver
pub(crate) unsafe extern "C" fn online_release_take_over(this: Ptr, id: i32) {
    unsafe {
        let mut cid: i32 = ffi::online_get_original_id(this, id);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find_9(
                dst,
                this.add(ONLINE_OWNER_OVERRIDES),
                (&raw mut cid).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (ffi::std_detail_equal_2(
                it,
                tmp.create(|dst| {
                    ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                }),
            ) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL))
                || (*ffi::node_iterator_get_6(it)
                    .add(PAIR_SECOND_11)
                    .add(OWNER_OVERRIDE_ENTRY_OWNER)
                    .cast::<u32>()
                    != *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                    .cast::<u32>())
        } {
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            tmp_3.create(|dst| {
                ffi::unordered_map_erase_5(
                    dst,
                    this.add(ONLINE_OWNER_OVERRIDES),
                    tmp_2.create(|dst| {
                        copy_bytes(it, dst, 8);
                    }),
                );
            });
        }
        *(ffi::unordered_map_at_10(this.add(ONLINE_HANDED_BACK_MS), (&raw mut cid).cast::<u8>()))
            .cast::<f64>() = ffi::online_clock_ms();
        ffi::online_broadcast_owner_override_2(
            this,
            cid,
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>(),
            false,
            0.0f32,
            *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>() as u8,
            false,
        );
        {
            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 3166)
                .bytes(b"Handed back character ")
                .number((id) as i32)
                .newline();
        }
    }
}

// CanStartRemoteGrab
pub(crate) unsafe extern "C" fn can_start_remote_grab(
    holder: Ptr,
    victim: Ptr,
    rear_choke: bool,
    seconds: f32,
) -> bool {
    unsafe {
        let position_storage = std::pin::pin!(Storage::<12>::new(None));
        let position = position_storage.create(|dst| {
            copy_bytes(holder.add(MOVEMENT_OBJECT_POSITION), dst, 12);
        });
        let mut oldest: u32 = 0u32;
        let mut latest: u32 = 0u32;
        if ffi::buffer_source_time_range(
            holder.add(MOVEMENT_OBJECT_NET_BUFFER),
            (&raw mut oldest).cast::<u8>(),
            (&raw mut latest).cast::<u8>(),
        ) {
            ffi::buffer_position_at(holder.add(MOVEMENT_OBJECT_NET_BUFFER), latest, position);
        }
        let delta_storage = std::pin::pin!(Storage::<12>::new(None));
        let delta = delta_storage.create(|dst| {
            view::Components::<3>::load(position)
                .sub(view::Components::<3>::load(
                    victim.add(MOVEMENT_OBJECT_POSITION),
                ))
                .store(dst);
        });
        if holder == victim {
            return false;
        }
        let standing: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::movement_object_network_vitals_supported(victim)
                && (ffi::movement_object_as_get_int_var(
                    victim,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"state"));
                    }),
                ) != 4i32))
                && (ffi::movement_object_as_get_int_var(
                    victim,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                    }),
                ) == 0i32)
        };
        let species: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if standing
                && ffi::movement_object_as_has_var(
                    victim,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"species"));
                    }),
                )
            {
                ffi::movement_object_as_get_int_var(
                    victim,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"species"));
                    }),
                )
            } else {
                1i32.wrapping_neg()
            }
        };
        let grab: i32 = ffi::anonymous_namespace_lich_remote_grab(
            delta, rear_choke, seconds, standing, species,
        );
        if grab != CHECK_SIGHT {
            return grab == ALLOWED;
        }
        if !(ffi::player_sight_unaware_of(ffi::object_get_id(victim), ffi::object_get_id(holder))) {
            return false;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            (ffi::movement_object_as_has_var(
                victim,
                tmp_5.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"asleep"));
                }),
            ) && ffi::movement_object_as_get_bool_var(
                victim,
                tmp_6.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"asleep"));
                }),
            )) || (view::Components::<3>::load(tmp_7.create(|dst| {
                ffi::movement_object_get_facing(victim).store(dst);
            }))
            .dot(view::Components::<3>::load(delta))
                < 0.0f32)
        }
    }
}

// Online::ReceiveOwnerOverride
pub(crate) unsafe extern "C" fn online_receive_owner_override(
    this: Ptr,
    mut cid: i32,
    mut owner: u32,
    active: bool,
    mut max_seconds: f32,
    from: u8,
    choke_actor: i32,
) {
    unsafe {
        if !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            return;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find_9(
                dst,
                this.add(ONLINE_OWNER_OVERRIDES),
                (&raw mut cid).cast::<u8>(),
            );
        });
        {
            max_seconds = if ffi::std_isfinite(max_seconds) {
                crate::math::scalar::maximum::<f32>(
                    0.0f32,
                    crate::math::scalar::minimum::<f32>(max_seconds, 60.0f32),
                )
            } else {
                0.0f32
            };
        }
        if (ffi::online_is_hosting(this) && active)
            && ((from as u32)
                != *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>())
        {
            let victim: Ptr =
                ffi::anonymous_namespace_character_by_id(ffi::online_get_object_id(this, cid));
            let mut nearby_owner: bool = false;
            if !victim.is_null() {
                {
                    let range3: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::unordered_map_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::unordered_map_end_3(dst, range3);
                    });
                    'cycle_1: while ffi::std_detail_different_3(begin3, end3) {
                        'body_1: {
                            let entry: Ptr = ffi::node_iterator_star(begin3);
                            {
                                let player: Ptr = entry.add(PAIR_SECOND_2);
                                if ((!(*player.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                    || *player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    || ((*player.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                        != (from as i32)))
                                    || ((choke_actor != 1i32.wrapping_neg())
                                        && (ffi::online_get_original_id(
                                            this,
                                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                        ) != choke_actor))
                                {
                                    break 'body_1;
                                }
                                let holder: Ptr = ffi::anonymous_namespace_character_by_id(
                                    *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                );
                                if !holder.is_null()
                                    && ffi::can_start_remote_grab(
                                        holder,
                                        victim,
                                        choke_actor != 1i32.wrapping_neg(),
                                        max_seconds,
                                    )
                                {
                                    nearby_owner = true;
                                    break 'cycle_1;
                                }
                            }
                        }
                        ffi::node_iterator_next(begin3);
                    }
                }
            }
            if !nearby_owner {
                // Roll back the requester's optimistic lease. Other peers did not take it.
                {
                    let peer: Ptr = ffi::online_get_peer_from_id(this, from);
                    if !peer.is_null() {
                        let held: bool = {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_different_9(
                                it,
                                tmp_3.create(|dst| {
                                    ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                                }),
                            )
                        };
                        let answer_storage =
                            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
                        let answer = answer_storage.create(|dst| {
                            ffi::online_message_handler_template_create_8(
                                dst,
                                ffi::global_message_handler(),
                                cid,
                                if held {
                                    *ffi::node_iterator_get_6(it)
                                        .add(PAIR_SECOND_11)
                                        .add(OWNER_OVERRIDE_ENTRY_OWNER)
                                        .cast::<u32>()
                                } else {
                                    0i32 as u32
                                },
                                held,
                                if held {
                                    (*ffi::node_iterator_get_6(it)
                                        .add(PAIR_SECOND_11)
                                        .add(OWNER_OVERRIDE_ENTRY_MAX_MS)
                                        .cast::<f64>()
                                        / 1000.0f64) as f32
                                } else {
                                    0.0f32
                                },
                            );
                        });
                        *ffi::online_message_ref_get_data(answer)
                            .add(OWNER_OVERRIDE_CHOKE_ACTOR)
                            .cast::<i32>() = choke_actor;
                        ffi::online_send_to_5(this, *peer.add(PEER_CONN_ID).cast::<u8>(), answer);
                    }
                }
                return;
            }
        }
        if ffi::online_is_hosting(this) {
            // The host keeps the table: the first taker holds it until it lets go
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                (active
                    && ffi::std_detail_different_9(
                        it,
                        tmp_4.create(|dst| {
                            ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                        }),
                    ))
                    && (*ffi::node_iterator_get_6(it)
                        .add(PAIR_SECOND_11)
                        .add(OWNER_OVERRIDE_ENTRY_OWNER)
                        .cast::<u32>()
                        != (from as u32))
            } {
                ffi::online_broadcast_owner_override(
                    this,
                    cid,
                    *ffi::node_iterator_get_6(it)
                        .add(PAIR_SECOND_11)
                        .add(OWNER_OVERRIDE_ENTRY_OWNER)
                        .cast::<u32>(),
                    true,
                    (*ffi::node_iterator_get_6(it)
                        .add(PAIR_SECOND_11)
                        .add(OWNER_OVERRIDE_ENTRY_MAX_MS)
                        .cast::<f64>()
                        / 1000.0f64) as f32,
                    0i32 as u8,
                    true,
                    choke_actor,
                );
                return;
            }
            if {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                !active
                    && (ffi::std_detail_equal_2(
                        it,
                        tmp_5.create(|dst| {
                            ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                        }),
                    ) || (*ffi::node_iterator_get_6(it)
                        .add(PAIR_SECOND_11)
                        .add(OWNER_OVERRIDE_ENTRY_OWNER)
                        .cast::<u32>()
                        != (from as u32)))
            } {
                return;
            }
            owner = from as u32;
        } else {
            if (choke_actor != 1i32.wrapping_neg())
                && (!active
                    || (owner
                        != *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                        .cast::<u32>()))
            {
                let holder_2: Ptr = ffi::anonymous_namespace_character_by_id(
                    ffi::online_get_object_id(this, choke_actor),
                );
                if {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    (((!holder_2.is_null()
                        && ffi::online_is_local_avatar(this, ffi::object_get_id(holder_2)))
                        && ffi::movement_object_network_vitals_supported(holder_2))
                        && (ffi::movement_object_as_get_int_var(
                            holder_2,
                            tmp_6.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"tethered"));
                            }),
                        ) == 1i32))
                        && (ffi::movement_object_as_get_int_var(
                            holder_2,
                            tmp_7.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"tether_id"));
                            }),
                        ) == ffi::online_get_object_id(this, cid))
                } {
                    {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_execute(
                            holder_2,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    c_text(c"SetTetherID(-1); UnTether();"),
                                );
                            }),
                        );
                    }
                    *(ffi::unordered_map_at_10(
                        this.add(ONLINE_HANDED_BACK_MS),
                        (&raw mut cid).cast::<u8>(),
                    ))
                    .cast::<f64>() = ffi::online_clock_ms();
                }
            }
        }
        if active {
            let e: Ptr = ffi::unordered_map_at_9(
                this.add(ONLINE_OWNER_OVERRIDES),
                (&raw mut cid).cast::<u8>(),
            );
            *e.add(OWNER_OVERRIDE_ENTRY_OWNER).cast::<u32>() = owner;
            *e.add(OWNER_OVERRIDE_ENTRY_SINCE_MS).cast::<f64>() = ffi::online_clock_ms();
            *e.add(OWNER_OVERRIDE_ENTRY_MAX_MS).cast::<f64>() = (max_seconds as f64) * 1000.0f64;
        } else {
            if {
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different_9(
                    it,
                    tmp_9.create(|dst| {
                        ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                    }),
                )
            } {
                {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_11.create(|dst| {
                        ffi::unordered_map_erase_5(
                            dst,
                            this.add(ONLINE_OWNER_OVERRIDES),
                            tmp_10.create(|dst| {
                                copy_bytes(it, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
        if ffi::online_is_hosting(this) {
            ffi::online_broadcast_owner_override_2(
                this,
                cid,
                owner,
                active,
                max_seconds,
                from,
                true,
            );
        }
    }
}

// Online::UpdateTakeOvers

// Ours to hand back: when the grabbed one is free and settled, or the time is up
pub(crate) unsafe extern "C" fn online_update_take_overs(this: Ptr, sg: Ptr) {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL) || (sg == NULL) {
            return;
        }
        let now: f64 = ffi::online_clock_ms();
        let release_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let release = release_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        {
            let range1: Ptr = this.add(ONLINE_OWNER_OVERRIDES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_9(dst, range1);
            });
            while ffi::std_detail_different_9(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star_3(begin1);
                    {
                        let owner: Ptr = entry.add(PAIR_SECOND_11);
                        if *owner.add(OWNER_OVERRIDE_ENTRY_OWNER).cast::<u32>()
                            != *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                            .cast::<u32>()
                        {
                            break 'body_1;
                        }
                        let mut id: i32 = ffi::online_get_object_id(
                            this,
                            *entry.add(PAIR_FIRST_14).cast::<i32>(),
                        );
                        let o: Ptr = ffi::scene_graph_get_object_from_id(sg, id);
                        let actor: Ptr = if !o.is_null()
                            && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            o
                        } else {
                            NULL
                        };
                        let held: f64 =
                            now - *owner.add(OWNER_OVERRIDE_ENTRY_SINCE_MS).cast::<f64>();
                        let free: bool = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (!actor.is_null()
                                && ffi::movement_object_network_vitals_supported(actor))
                                && (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"tethered"));
                                    }),
                                ) == 0i32)
                        };
                        let velocity_storage = std::pin::pin!(Storage::<12>::new(None));
                        let velocity = velocity_storage.create(|dst| {
                            (if !actor.is_null() {
                                copy_bytes(actor.add(MOVEMENT_OBJECT_VELOCITY), dst, 12)
                            } else {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                        });
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_lich_handoff_due(
                                owner.add(OWNER_OVERRIDE_ENTRY_SETTLED_MS),
                                now,
                                held,
                                *owner.add(OWNER_OVERRIDE_ENTRY_MAX_MS).cast::<f64>(),
                                actor != NULL,
                                free,
                                if free {
                                    ffi::movement_object_as_get_int_var(
                                        actor,
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"state"));
                                        }),
                                    )
                                } else {
                                    0i32
                                },
                                if free {
                                    ffi::movement_object_as_get_int_var(
                                        actor,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                                        }),
                                    )
                                } else {
                                    0i32
                                },
                                velocity,
                            )
                        } {
                            ffi::vector_push_back_10(release, (&raw mut id).cast::<u8>());
                        }
                    }
                }
                ffi::node_iterator_next_3(begin1);
            }
        }
        {
            let range1_2: Ptr = release;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let id_2: i32 = *view::cursor(begin1_2).cast::<i32>();
                    {
                        ffi::online_release_take_over(this, id_2);
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
    }
}

// Online::QueueItemLaunch
pub(crate) unsafe extern "C" fn online_queue_item_launch(this: Ptr, mut item: i32) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::online_is_client(this)
                && (view::cursor(tmp_3.create(|dst| {
                    ffi::std_find_2(
                        dst,
                        tmp.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(this.add(ONLINE_PENDING_ITEM_LAUNCHES)).first,
                            );
                        }),
                        tmp_2.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<4>(this.add(ONLINE_PENDING_ITEM_LAUNCHES)).last,
                            );
                        }),
                        (&raw mut item).cast::<u8>(),
                    );
                })) == view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<4>(this.add(ONLINE_PENDING_ITEM_LAUNCHES)).last,
                    );
                })))
        } {
            ffi::vector_push_back_10(
                this.add(ONLINE_PENDING_ITEM_LAUNCHES),
                (&raw mut item).cast::<u8>(),
            );
        }
    }
}

// Online::SendPendingItemLaunches

// Client, end of the step: the throw's velocity and spin are set by now
pub(crate) unsafe extern "C" fn online_send_pending_item_launches(this: Ptr, sg: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(ONLINE_PENDING_ITEM_LAUNCHES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        let o: Ptr = ffi::scene_graph_get_object_from_id(sg, id);
                        if (o == NULL) || ((ffi::object_get_type(o) as i32) != (ITEM_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let item: Ptr = o;
                        if ffi::item_object_is_held(item) {
                            break 'body_1;
                        }
                        let ref_value_storage =
                            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
                        let ref_value = ref_value_storage.create(|dst| {
                            ffi::online_message_handler_template_create_9(
                                dst,
                                ffi::global_message_handler(),
                            );
                        });
                        let m: Ptr = ffi::online_message_ref_get_data(ref_value);
                        let t_storage = std::pin::pin!(Storage::<64>::new(None));
                        let t = t_storage.create(|dst| {
                            ffi::item_object_get_physics_transform(dst, item);
                        });
                        *m.add(ITEM_LAUNCH_ITEM).cast::<i32>() =
                            ffi::online_get_original_id(this, id);
                        *m.add(ITEM_LAUNCH_THROWER).cast::<i32>() =
                            if *item.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>()
                                == 1i32.wrapping_neg()
                            {
                                1i32.wrapping_neg()
                            } else {
                                ffi::online_get_original_id(
                                    this,
                                    *item.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>(),
                                )
                            };
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp.create(|dst| {
                                ffi::mat4_get_translation_part(t).store(dst);
                            }))
                            .store(m.add(ITEM_LAUNCH_POSITION));
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_2.create(|dst| {
                                ffi::mat4_get_column_vec3(t, 0i32).store(dst);
                            }))
                            .store(m.add(ITEM_LAUNCH_ROTATION_X));
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::mat4_get_column_vec3(t, 1i32).store(dst);
                            }))
                            .store(m.add(ITEM_LAUNCH_ROTATION_Y));
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_4.create(|dst| {
                                ffi::item_object_get_linear_velocity(item).store(dst);
                            }))
                            .store(m.add(ITEM_LAUNCH_LINEAR_VELOCITY));
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_5.create(|dst| {
                                ffi::item_object_get_angular_velocity(item).store(dst);
                            }))
                            .store(m.add(ITEM_LAUNCH_ANGULAR_VELOCITY));
                        }
                        *m.add(ITEM_LAUNCH_STRAIGHT).cast::<bool>() =
                            ffi::item_object_is_thrown_straight(item);
                        ffi::online_send_13(this, ref_value);
                        ffi::atomic_base_next(this.add(ONLINE_ITEM_LAUNCHES));
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::vector_clear(this.add(ONLINE_PENDING_ITEM_LAUNCHES));
    }
}

// Online::ReceiveItemLaunch
pub(crate) unsafe extern "C" fn online_receive_item_launch(this: Ptr, m: Ptr, _from: u8) {
    unsafe {
        if !ffi::online_is_hosting(this) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()) {
            return;
        }
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(
                sg,
                ffi::online_get_object_id(this, *m.add(ITEM_LAUNCH_ITEM).cast::<i32>()),
            )
        } else {
            NULL
        };
        if (o == NULL) || ((ffi::object_get_type(o) as i32) != (ITEM_OBJECT as i32)) {
            return;
        }
        let item: Ptr = o;
        let thrower: i32 = if *m.add(ITEM_LAUNCH_THROWER).cast::<i32>() == 1i32.wrapping_neg() {
            1i32.wrapping_neg()
        } else {
            ffi::online_get_object_id(this, *m.add(ITEM_LAUNCH_THROWER).cast::<i32>())
        };
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ((((!(ffi::finite3(m.add(ITEM_LAUNCH_POSITION)))
                || !(ffi::finite3(m.add(ITEM_LAUNCH_ROTATION_X))))
                || !(ffi::finite3(m.add(ITEM_LAUNCH_ROTATION_Y))))
                || !(ffi::finite3(m.add(ITEM_LAUNCH_LINEAR_VELOCITY))))
                || !(ffi::finite3(m.add(ITEM_LAUNCH_ANGULAR_VELOCITY))))
                || (view::Components::<3>::load(tmp.create(|dst| {
                    view::Components::<3>::load(m.add(ITEM_LAUNCH_ROTATION_X))
                        .cross(view::Components::<3>::load(m.add(ITEM_LAUNCH_ROTATION_Y)))
                        .store(dst);
                }))
                .length_squared()
                    < 1E-6_f32)
        } {
            return;
        }
        if ffi::item_object_is_held(item) {
            let holder: Ptr =
                ffi::scene_graph_get_object_from_id(sg, ffi::item_object_held_by_whom(item));
            if ((holder == NULL) || (ffi::item_object_held_by_whom(item) != thrower))
                || ((ffi::object_get_type(holder) as i32) != (MOVEMENT_OBJECT as i32))
            {
                return;
            }
            ffi::movement_object_network_detach_item(holder, ffi::object_get_id(item));
        }
        *item.add(ITEM_OBJECT_NET_RELEASED_MS).cast::<f64>() = ffi::online_clock_ms();
        ffi::online_unstick_here(this, sg, item);
        let z_storage = std::pin::pin!(Storage::<12>::new(None));
        let z = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            z_storage.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_2.create(|dst| {
                        view::Components::<3>::load(m.add(ITEM_LAUNCH_ROTATION_X))
                            .cross(view::Components::<3>::load(m.add(ITEM_LAUNCH_ROTATION_Y)))
                            .store(dst);
                    }),
                );
            })
        };
        let t_storage = std::pin::pin!(Storage::<64>::new(None));
        let t = t_storage.create(|dst| {
            ffi::init_mat4_2(dst);
        });
        ffi::mat4_set_column(t, 0i32, m.add(ITEM_LAUNCH_ROTATION_X));
        ffi::mat4_set_column(t, 1i32, m.add(ITEM_LAUNCH_ROTATION_Y));
        ffi::mat4_set_column(t, 2i32, z);
        ffi::mat4_set_translation_part(t, m.add(ITEM_LAUNCH_POSITION));
        ffi::item_object_set_physics_transform(item, t);
        ffi::item_object_activate_physics(item);
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::item_object_set_linear_velocity(
                item,
                crate::view::Components::<3>::load(tmp_3.create(|dst| {
                    copy_bytes(m.add(ITEM_LAUNCH_LINEAR_VELOCITY), dst, 12);
                })),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::item_object_set_angular_velocity(
                item,
                crate::view::Components::<3>::load(tmp_4.create(|dst| {
                    copy_bytes(m.add(ITEM_LAUNCH_ANGULAR_VELOCITY), dst, 12);
                })),
            );
        }
        ffi::item_object_wake_up_physics(item);
        if *m.add(ITEM_LAUNCH_THROWER).cast::<i32>() != 1i32.wrapping_neg() {
            ffi::item_object_set_holder_id(
                item,
                ffi::online_get_object_id(this, *m.add(ITEM_LAUNCH_THROWER).cast::<i32>()),
            );
        }
        if *m.add(ITEM_LAUNCH_STRAIGHT).cast::<bool>() {
            ffi::item_object_set_thrown_straight(item);
        } else {
            ffi::item_object_set_thrown(item);
        }
        ffi::atomic_base_next(this.add(ONLINE_ITEM_LAUNCHES));
    }
}

// Online::SendItemHit

// Host: our thrown item hit a character. Everyone sticks it in; its owner takes the hit.
pub(crate) unsafe extern "C" fn online_send_item_hit(
    this: Ptr,
    character: i32,
    item: i32,
    point: Ptr,
    material: Ptr,
    type_value: i32,
    velocity: Ptr,
    stick_start: Ptr,
    stick_end: Ptr,
    stick_transform: Ptr,
) {
    unsafe {
        if !ffi::online_is_hosting(this) {
            return;
        }
        let ref_value_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
        let ref_value = ref_value_storage.create(|dst| {
            ffi::online_message_handler_template_create_10(dst, ffi::global_message_handler());
        });
        let m: Ptr = ffi::online_message_ref_get_data(ref_value);
        *m.add(ITEM_HIT_CHARACTER).cast::<i32>() = ffi::online_get_original_id(this, character);
        *m.add(ITEM_HIT_ITEM).cast::<i32>() = ffi::online_get_original_id(this, item);
        view::Components::<3>::load(point).store(m.add(ITEM_HIT_POINT));
        ffi::basic_string_assign_2(m.add(ITEM_HIT_MATERIAL), material);
        *m.add(ITEM_HIT_TYPE).cast::<i32>() = type_value;
        view::Components::<3>::load(velocity).store(m.add(ITEM_HIT_VELOCITY));
        view::Components::<3>::load(stick_start).store(m.add(ITEM_HIT_STICK_START));
        view::Components::<3>::load(stick_end).store(m.add(ITEM_HIT_STICK_END));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_get_translation_part(stick_transform).store(dst);
            }))
            .store(m.add(ITEM_HIT_STICK_POS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::mat4_get_column_vec3(stick_transform, 0i32).store(dst);
            }))
            .store(m.add(ITEM_HIT_STICK_X));
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::mat4_get_column_vec3(stick_transform, 1i32).store(dst);
            }))
            .store(m.add(ITEM_HIT_STICK_Y));
        }
        let co: Ptr = ffi::scene_graph_get_object_from_id(
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            character,
        );
        if ((type_value == 2i32) && (co != NULL))
            && ((ffi::object_get_type(co) as i32) == (MOVEMENT_OBJECT as i32))
        {
            {
                let range2: Ptr = ffi::movement_object_rigged_object(co)
                    .add(RIGGED_OBJECT_STUCK_ITEMS)
                    .add(ATTACHED_ITEMS_ITEMS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::list_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::list_end(dst, range2);
                });
                while ffi::std_different_16(begin2, end2) {
                    {
                        let a: Ptr = ffi::list_iterator_star(begin2);
                        {
                            if ffi::object_get_id(ffi::item_object_script_reader_get(
                                a.add(ATTACHED_ITEM_ITEM),
                            )) == item
                            {
                                *m.add(ITEM_HIT_BONE).cast::<i32>() =
                                    *a.add(ATTACHED_ITEM_BONE_ID).cast::<i32>();
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_4.create(|dst| {
                                        ffi::mat4_get_translation_part(
                                            a.add(ATTACHED_ITEM_REL_MAT),
                                        )
                                        .store(dst);
                                    }))
                                    .store(m.add(ITEM_HIT_REL_POS));
                                }
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_5.create(|dst| {
                                        ffi::mat4_get_column_vec3(
                                            a.add(ATTACHED_ITEM_REL_MAT),
                                            0i32,
                                        )
                                        .store(dst);
                                    }))
                                    .store(m.add(ITEM_HIT_REL_X));
                                }
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_6.create(|dst| {
                                        ffi::mat4_get_column_vec3(
                                            a.add(ATTACHED_ITEM_REL_MAT),
                                            1i32,
                                        )
                                        .store(dst);
                                    }))
                                    .store(m.add(ITEM_HIT_REL_Y));
                                }
                            }
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
        }
        ffi::online_send_13(this, ref_value);
        ffi::atomic_base_next(this.add(ONLINE_ITEM_HITS));
    }
}

// Online::ReceiveItemHit
pub(crate) unsafe extern "C" fn online_receive_item_hit(this: Ptr, m: Ptr) {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if (sg == NULL) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()) {
            return;
        }
        let char_id: i32 =
            ffi::online_get_object_id(this, *m.add(ITEM_HIT_CHARACTER).cast::<i32>());
        let item_id: i32 = ffi::online_get_object_id(this, *m.add(ITEM_HIT_ITEM).cast::<i32>());
        let co: Ptr = ffi::scene_graph_get_object_from_id(sg, char_id);
        let io: Ptr = ffi::scene_graph_get_object_from_id(sg, item_id);
        if (((co == NULL) || (io == NULL))
            || ((ffi::object_get_type(co) as i32) != (MOVEMENT_OBJECT as i32)))
            || ((ffi::object_get_type(io) as i32) != (ITEM_OBJECT as i32))
        {
            return;
        }
        let mo: Ptr = co;
        let item: Ptr = io;
        if ((((((!(ffi::finite3(m.add(ITEM_HIT_POINT)))
            || !(ffi::finite3(m.add(ITEM_HIT_VELOCITY))))
            || !(ffi::finite3(m.add(ITEM_HIT_STICK_POS))))
            || !(ffi::finite3(m.add(ITEM_HIT_STICK_X))))
            || !(ffi::finite3(m.add(ITEM_HIT_STICK_Y))))
            || !(ffi::finite3(m.add(ITEM_HIT_REL_POS))))
            || !(ffi::finite3(m.add(ITEM_HIT_REL_X))))
            || !(ffi::finite3(m.add(ITEM_HIT_REL_Y)))
        {
            return;
        }
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            (*m.add(ITEM_HIT_BONE).cast::<i32>() >= 0i32)
                && (view::Components::<3>::load(tmp.create(|dst| {
                    view::Components::<3>::load(m.add(ITEM_HIT_REL_X))
                        .cross(view::Components::<3>::load(m.add(ITEM_HIT_REL_Y)))
                        .store(dst);
                }))
                .length_squared()
                    < 1E-6_f32)
        } {
            *m.add(ITEM_HIT_BONE).cast::<i32>() = 1i32.wrapping_neg();
        }
        if (*m.add(ITEM_HIT_TYPE).cast::<i32>() == 2i32) && ffi::item_object_is_held(item) {
            // The thrower's record letting go is still on its way here: the host's flight decides
            let h: Ptr =
                ffi::scene_graph_get_object_from_id(sg, ffi::item_object_held_by_whom(item));
            if ((h != NULL) && ((ffi::object_get_type(h) as i32) == (MOVEMENT_OBJECT as i32)))
                && *h.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>()
            {
                ffi::movement_object_network_detach_item(h, item_id);
                *item.add(ITEM_OBJECT_NET_RELEASED_MS).cast::<f64>() = ffi::online_clock_ms();
            }
        }
        if ((*m.add(ITEM_HIT_TYPE).cast::<i32>() == 2i32)
            && (ffi::item_object_stuck_in_whom(item) != 1i32.wrapping_neg()))
            && (ffi::item_object_stuck_in_whom(item) != char_id)
        {
            ffi::online_unstick_here(this, sg, item);
        }
        if ((*m.add(ITEM_HIT_TYPE).cast::<i32>() == 2i32) && !ffi::item_object_is_held(item))
            && (ffi::item_object_stuck_in_whom(item) == 1i32.wrapping_neg())
        {
            let mut on_bone: bool = false;
            if *m.add(ITEM_HIT_BONE).cast::<i32>() >= 0i32 {
                let rel_storage = std::pin::pin!(Storage::<64>::new(None));
                let rel = rel_storage.create(|dst| {
                    ffi::init_mat4_2(dst);
                });
                ffi::mat4_set_column(rel, 0i32, m.add(ITEM_HIT_REL_X));
                ffi::mat4_set_column(rel, 1i32, m.add(ITEM_HIT_REL_Y));
                {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::mat4_set_column(
                        rel,
                        2i32,
                        tmp_3.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_2.create(|dst| {
                                    view::Components::<3>::load(m.add(ITEM_HIT_REL_X))
                                        .cross(view::Components::<3>::load(m.add(ITEM_HIT_REL_Y)))
                                        .store(dst);
                                }),
                            );
                        }),
                    );
                }
                ffi::mat4_set_translation_part(rel, m.add(ITEM_HIT_REL_POS));
                on_bone = ffi::rigged_object_stick_item_on_bone(
                    ffi::movement_object_rigged_object(mo),
                    item_id,
                    *m.add(ITEM_HIT_BONE).cast::<i32>(),
                    rel,
                );
            }
            if !on_bone {
                let z_storage = std::pin::pin!(Storage::<12>::new(None));
                let z = {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    z_storage.create(|dst| {
                        ffi::normalize(
                            dst,
                            tmp_4.create(|dst| {
                                view::Components::<3>::load(m.add(ITEM_HIT_STICK_X))
                                    .cross(view::Components::<3>::load(m.add(ITEM_HIT_STICK_Y)))
                                    .store(dst);
                            }),
                        );
                    })
                };
                let t_storage = std::pin::pin!(Storage::<64>::new(None));
                let t = t_storage.create(|dst| {
                    ffi::init_mat4_2(dst);
                });
                ffi::mat4_set_column(t, 0i32, m.add(ITEM_HIT_STICK_X));
                ffi::mat4_set_column(t, 1i32, m.add(ITEM_HIT_STICK_Y));
                ffi::mat4_set_column(t, 2i32, z);
                ffi::mat4_set_translation_part(t, m.add(ITEM_HIT_STICK_POS));
                ffi::rigged_object_stick_item(
                    ffi::movement_object_rigged_object(mo),
                    item_id,
                    m.add(ITEM_HIT_STICK_START),
                    m.add(ITEM_HIT_STICK_END),
                    t,
                );
            }
        }
        if ffi::online_is_local_avatar(this, char_id) {
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                ffi::item_object_set_linear_velocity(
                    item,
                    crate::view::Components::<3>::load(tmp_5.create(|dst| {
                        copy_bytes(m.add(ITEM_HIT_VELOCITY), dst, 12);
                    })),
                );
            }
            {
                let place = this.add(ONLINE_OWNED_SCRIPT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            ffi::movement_object_hit_by_item(
                mo,
                item_id,
                m.add(ITEM_HIT_POINT),
                m.add(ITEM_HIT_MATERIAL),
                *m.add(ITEM_HIT_TYPE).cast::<i32>(),
            );
            {
                let place = this.add(ONLINE_OWNED_SCRIPT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
            ffi::atomic_base_next(this.add(ONLINE_ITEM_HITS));
        }
    }
}

// Online::SendItemDrop

// Host: the character's machine lets go of an item someone else got first
pub(crate) unsafe extern "C" fn online_send_item_drop(
    this: Ptr,
    mut character: i32,
    mut item: i32,
) {
    unsafe {
        if ffi::online_is_hosting(this) {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back_16(
                    this.add(ONLINE_PENDING_DROP_ORDERS),
                    tmp.create(|dst| {
                        ffi::std_make_pair_2(
                            dst,
                            (&raw mut character).cast::<u8>(),
                            (&raw mut item).cast::<u8>(),
                        );
                    }),
                );
            }
        }
    }
}

// Online::ReceiveItemDrop
pub(crate) unsafe extern "C" fn online_receive_item_drop(this: Ptr, character: i32, item: i32) {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let char_id: i32 = ffi::online_get_object_id(this, character);
        let item_id: i32 = ffi::online_get_object_id(this, item);
        let co: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, char_id)
        } else {
            NULL
        };
        let io: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, item_id)
        } else {
            NULL
        };
        if ((((co == NULL) || (io == NULL))
            || ((ffi::object_get_type(co) as i32) != (MOVEMENT_OBJECT as i32)))
            || ((ffi::object_get_type(io) as i32) != (ITEM_OBJECT as i32)))
            || !ffi::online_is_local_avatar(this, char_id)
        {
            return;
        }
        let mo: Ptr = co;
        if ffi::item_object_held_by_whom(io) == char_id {
            ffi::movement_object_network_detach_item(mo, item_id);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    mo,
                    tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"NotifyItemDetach("),
                                    tmp.create(|dst| {
                                        ffi::std_to_string(dst, item_id);
                                    }),
                                );
                            }),
                            c_text(c");"),
                        );
                    }),
                );
            }
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 3492)
                    .bytes(b"Dropped item ")
                    .number((item_id) as i32)
                    .bytes(b": someone else got it first")
                    .newline();
            }
        }
    }
}

// Online::SendItemUnstick

// A weapon came out of a character here (a script's UnStickItem)
pub(crate) unsafe extern "C" fn online_send_item_unstick(this: Ptr, character: i32, item: i32) {
    unsafe {
        if (!ffi::online_is_active(this) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || *this.add(ONLINE_APPLYING_UNSTICK).cast::<bool>()
        {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_push_back_16(
                this.add(ONLINE_PENDING_UNSTICKS),
                tmp_3.create(|dst| {
                    ffi::std_make_pair_3(
                        dst,
                        tmp.put(ffi::online_get_original_id(this, character)),
                        tmp_2.put(ffi::online_get_original_id(this, item)),
                    );
                }),
            );
        }
    }
}

// Online::ReceiveItemUnstick
pub(crate) unsafe extern "C" fn online_receive_item_unstick(
    this: Ptr,
    ref_value: Ptr,
    character: i32,
    item: i32,
    from: u8,
) {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if (sg == NULL) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()) {
            return;
        }
        if ffi::online_is_hosting(this) {
            ffi::online_relay_from_peer(this, ref_value, from);
        }
        let char_id: i32 = ffi::online_get_object_id(this, character);
        let item_id: i32 = ffi::online_get_object_id(this, item);
        let co: Ptr = ffi::scene_graph_get_object_from_id(sg, char_id);
        let io: Ptr = ffi::scene_graph_get_object_from_id(sg, item_id);
        if ((((co == NULL) || (io == NULL))
            || ((ffi::object_get_type(co) as i32) != (MOVEMENT_OBJECT as i32)))
            || ((ffi::object_get_type(io) as i32) != (ITEM_OBJECT as i32)))
            || (ffi::item_object_stuck_in_whom(io) != char_id)
        {
            return;
        }
        let mo: Ptr = co;
        *this.add(ONLINE_APPLYING_UNSTICK).cast::<bool>() = true;
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_is_local_avatar(this, char_id)
                && ffi::movement_object_has_function(
                    mo,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(
                            dst,
                            c_text(c"void WeaponRemovedFromBody(int weapon_id, int remover_id)"),
                        );
                    }),
                )
        } {
            let remover: i32 = ffi::item_object_held_by_whom(io);
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    mo,
                    tmp_7.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_4.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    c_text(c"WeaponRemovedFromBody("),
                                                    tmp_2.create(|dst| {
                                                        ffi::std_to_string(dst, item_id);
                                                    }),
                                                );
                                            }),
                                            c_text(c", "),
                                        );
                                    }),
                                    tmp_5.create(|dst| {
                                        ffi::std_to_string(dst, remover);
                                    }),
                                );
                            }),
                            c_text(c");"),
                        );
                    }),
                );
            }
        }
        ffi::rigged_object_un_stick_item(ffi::movement_object_rigged_object(mo), item_id);
        *this.add(ONLINE_APPLYING_UNSTICK).cast::<bool>() = false;
    }
}

// Online::UnstickHere

// An item another machine has in a hand or the air, still stuck in a body here
// (its unstick message is on the way): out, quietly
pub(crate) unsafe extern "C" fn online_unstick_here(this: Ptr, sg: Ptr, item: Ptr) {
    unsafe {
        let in_value: i32 = ffi::item_object_stuck_in_whom(item);
        let o: Ptr = if in_value == 1i32.wrapping_neg() {
            NULL
        } else {
            ffi::scene_graph_get_object_from_id(sg, in_value)
        };
        if (o != NULL) && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)) {
            *this.add(ONLINE_APPLYING_UNSTICK).cast::<bool>() = true;
            ffi::rigged_object_un_stick_item(
                ffi::movement_object_rigged_object(o),
                ffi::object_get_id(item),
            );
            *this.add(ONLINE_APPLYING_UNSTICK).cast::<bool>() = false;
        }
    }
}

// Online::GetLocalAvatarIDs
pub(crate) unsafe extern "C" fn online_get_local_avatar_i_ds(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if sg == NULL {
            ffi::init_vector_22(output, result_2);
            return output;
        }
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let range2: Ptr = tmp.create(|dst| {
                    ffi::online_get_local_player_states(dst, this);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let player: Ptr = view::cursor(begin2);
                        {
                            if (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                != 1i32.wrapping_neg())
                                && !(ffi::scene_graph_get_object_from_id(
                                    sg,
                                    *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                ))
                                .is_null()
                            {
                                ffi::vector_push_back_10(
                                    result_2,
                                    player.add(PLAYER_STATE_OBJECT_ID),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_19)));
                let range2_2: Ptr = tmp_2.create(|dst| {
                    ffi::scene_graph_get_controllable_movement_objects(dst, sg);
                });
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let character: Ptr = view::cursor(begin2_2);
                        {
                            if ffi::online_is_local_avatar(
                                this,
                                ffi::object_get_id(*character.cast::<Ptr>()),
                            ) {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_3(
                                        result_2,
                                        tmp_3.put(ffi::object_get_id(*character.cast::<Ptr>())),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
        }
        ffi::init_vector_22(output, result_2);
        output
    }
}

// Online::AddLocalChatMessage
pub(crate) unsafe extern "C" fn online_add_local_chat_message(this: Ptr, chat_message: Ptr) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CHAT_MESSAGES_LOCK),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_chat_message)));
            ffi::vector_push_back_17(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_CHAT_MESSAGES),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 40);
                        *dst.add(CHAT_MESSAGE_TIME).cast::<f32>() =
                            crate::internal::timer::GAME.time.get();
                        ffi::init_basic_string(dst.add(CHAT_MESSAGE_MESSAGE), chat_message);
                    };
                }),
            );
        }
        ffi::vector_push_back_18(this.add(ONLINE_CHAT_LOG), chat_message);
        if view::elements::<32>(this.add(ONLINE_CHAT_LOG)).len() > (64i32 as u64) {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::vector_erase_6(
                        dst,
                        this.add(ONLINE_CHAT_LOG),
                        tmp_3.create(|dst| {
                            ffi::init_normal_iterator_6(
                                dst,
                                tmp_2.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(this.add(ONLINE_CHAT_LOG)).first,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        }
    }
}

// Online::RemoveOldChatMessages
pub(crate) unsafe extern "C" fn online_remove_old_chat_messages(this: Ptr, threshold: f32) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CHAT_MESSAGES_LOCK),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            tmp_8.create(|dst| {
                ffi::vector_erase_7(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CHAT_MESSAGES),
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator_7(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove_if_2(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<40>(
                                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                                    .add(ONLINE_SESSION_CHAT_MESSAGES),
                                            )
                                            .first,
                                        );
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<40>(
                                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                                    .add(ONLINE_SESSION_CHAT_MESSAGES),
                                            )
                                            .last,
                                        );
                                    }),
                                    tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 4);
                                            *dst.add(0).cast::<f32>() = threshold;
                                        };
                                    }),
                                );
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator_7(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<40>(
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_CHAT_MESSAGES),
                                    )
                                    .last,
                                );
                            }),
                        );
                    }),
                );
            });
        }
    }
}
pub(crate) unsafe extern "C" fn online_remove_old_chat_messages_callback(
    environment: Ptr,
    i: Ptr,
) -> bool {
    unsafe {
        let threshold = environment.add(0);
        {
            (crate::internal::timer::GAME.time.get() - *i.add(CHAT_MESSAGE_TIME).cast::<f32>())
                > *threshold.cast::<f32>()
        }
    }
}

// Online::GetChatMessages
pub(crate) unsafe extern "C" fn online_get_chat_messages(this: Ptr) -> Ptr {
    unsafe { (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_CHAT_MESSAGES) }
}

unsafe fn online_add_peer(this: Ptr, connection: u8, greeted: bool) {
    unsafe {
        let host = ffi::online_is_hosting(this);
        if host && ffi::online_is_lobby_full(this) {
            ffi::online_close_connection(this, connection, LOBBY_FULL);
            super::host_values::with_string(
                b"Somebody tried connecting but we don't have any slots free",
                |msg| ffi::online_add_local_chat_message(this, msg),
            );
            return;
        }
        let session = this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        let storage = std::pin::pin!(Storage::<{ super::peer::SIZE }>::new(Some(
            super::peer::destroy
        )));
        let peer = storage.create(|dst| super::peer::init(dst));
        let _guard = view::sync::lock(session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK));
        let id = if host {
            let next = this.add(ONLINE_NEXT_FREE_PEER_ID);
            let id = next.read();
            next.write(id.wrapping_add(1));
            id
        } else {
            0
        };
        peer.add(PEER_CONN_ID).write(connection);
        peer.add(PEER_PEER_ID).write(id);
        peer.add(PEER_M_INFO)
            .cast::<[i32; 2]>()
            .write([0, CONNECTED]);
        ffi::vector_push_back_19(session.add(ONLINE_SESSION_CONNECTED_PEERS), peer);
        if host {
            ffi::client_connection_manager_add_connection(
                session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                id,
                connection,
                greeted,
            );
        }
    }
}

// Online::CloseConnection
pub(crate) unsafe extern "C" fn online_close_connection(this: Ptr, conn_id: u8, reason: i32) {
    unsafe {
        if screening::showing() && this == lifetime::lobby() {
            screening::closing(conn_id);
        }
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            let temp_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let temp_2 = temp_2_storage.create(|dst| {
                zero_bytes(dst, 8);
            });
            *temp_2.add(CONNECTION_TO_BE_CLOSED_CONN_ID).cast::<u8>() = conn_id;
            *temp_2.add(CONNECTION_TO_BE_CLOSED_REASON).cast::<i32>() = reason;
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(dst, this.add(ONLINE_CLOSE_QUEUE_LOCK));
            });
            ffi::queue_push(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED),
                temp_2,
            );
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 3632)
                    .bytes(b"Attempted to close a connection without a valid online session")
                    .newline();
            }
            {};
        }
    }
}

// Online::CloseConnectionImmediate
pub(crate) unsafe extern "C" fn online_close_connection_immediate(
    this: Ptr,
    conn_id: u8,
    reason: i32,
) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        ffi::transport_close_connection(this.add(ONLINE_NET), conn_id, reason);
        let peer_storage = std::pin::pin!(Storage::<8>::new(None));
        let peer = peer_storage.put(ffi::online_get_peer_it(this, conn_id));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(peer)
                != view::cursor(tmp.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<152>(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_CONNECTED_PEERS),
                        )
                        .last,
                    );
                }))
        } {
            let departed: u8 = *view::cursor(peer).add(PEER_PEER_ID).cast::<u8>();
            // CloseConnectionImmediate runs on the simulation thread. Clear
            // the peer's send history before the byte-sized id can be reused.
            super::stream_values::DeliveryHistory::new(this.add(ONLINE_STREAM_SENT))
                .disconnect(departed);
            ffi::online_sync_lobby_slot_definitions(this);
            let removed_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_20)));
            let removed = removed_storage.create(|dst| {
                ffi::init_vector_25(dst);
            });
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if (*entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>() as i32)
                                == (departed as i32)
                            {
                                ffi::vector_push_back_20(removed, entry.add(PAIR_FIRST_2));
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
            let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            {
                let range2_2: Ptr = removed;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let mut id: u32 = *view::cursor(begin2_2).cast::<u32>();
                        {
                            let state_storage =
                                std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                            let state = state_storage.create(|dst| {
                                ffi::init_player_state_3(
                                    dst,
                                    ffi::unordered_map_at_2(
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_PLAYER_STATES),
                                        (&raw mut id).cast::<u8>(),
                                    ),
                                );
                            });
                            if graph != NULL {
                                let object: Ptr = ffi::scene_graph_get_object_from_id(
                                    graph,
                                    *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                );
                                if object != NULL {
                                    if *object.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() {
                                        ffi::map_editor_remove_object_2(
                                            *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                            object,
                                            graph,
                                        );
                                    } else {
                                        ffi::vector_push_back_10(
                                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                                .add(ONLINE_SESSION_FREE_AVATARS),
                                            state.add(PLAYER_STATE_OBJECT_ID),
                                        );
                                        *object.add(MOVEMENT_OBJECT_REMOTE).cast::<bool>() = false;
                                        *object.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() =
                                            false;
                                    }
                                }
                            }
                            {
                                let input: Ptr = ffi::input_get_controller(
                                    ffi::input_instance(),
                                    *state.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>(),
                                );
                                if !input.is_null() {
                                    *input.add(PLAYER_INPUT_ENABLED).cast::<bool>() = false;
                                    ffi::map_clear_10(input.add(PLAYER_INPUT_KEY_DOWN));
                                }
                            }
                            ffi::active_cameras_free_virtual_camera_instance(
                                ffi::active_cameras_instance(),
                                *state.add(PLAYER_STATE_CAMERA_ID).cast::<i32>(),
                            );
                            ffi::unordered_map_erase_6(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_INPUTS),
                                (&raw mut id).cast::<u8>(),
                            );
                            ffi::online_release_menu_pause(this, id);
                            // Keep the slot and its upgrades available for a replacement human.
                            ffi::unordered_map_erase_7(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                (&raw mut id).cast::<u8>(),
                            );
                            ffi::online_send_20(this, id);
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
            {
                let ov_storage = std::pin::pin!(Storage::<8>::new(None));
                let ov = ov_storage.create(|dst| {
                    ffi::unordered_map_begin_3(dst, this.add(ONLINE_OWNER_OVERRIDES));
                });
                while {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_detail_different_9(
                        ov,
                        tmp_2.create(|dst| {
                            ffi::unordered_map_end_9(dst, this.add(ONLINE_OWNER_OVERRIDES));
                        }),
                    )
                } {
                    if *ffi::node_iterator_get_6(ov)
                        .add(PAIR_SECOND_11)
                        .add(OWNER_OVERRIDE_ENTRY_OWNER)
                        .cast::<u32>()
                        == (departed as u32)
                    {
                        ffi::online_broadcast_owner_override_2(
                            this,
                            *ffi::node_iterator_get_6(ov)
                                .add(PAIR_FIRST_14)
                                .cast::<i32>(),
                            0i32 as u32,
                            false,
                            0.0f32,
                            departed,
                            true,
                        );
                        {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::node_iterator_assign(
                                ov,
                                tmp_4.create(|dst| {
                                    ffi::unordered_map_erase_5(
                                        dst,
                                        this.add(ONLINE_OWNER_OVERRIDES),
                                        tmp_3.create(|dst| {
                                            copy_bytes(ov, dst, 8);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        ffi::node_iterator_next_3(ov);
                    }
                }
            }
            ffi::online_refresh_lobby_authorities(this);
            ffi::online_broadcast_lobby(this);
            ffi::client_connection_manager_remove_connection(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                *view::cursor(peer).add(PEER_PEER_ID).cast::<u8>(),
            );
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                tmp_6.create(|dst| {
                    ffi::vector_erase_8(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS),
                        tmp_5.create(|dst| {
                            ffi::init_normal_iterator_8(dst, peer);
                        }),
                    );
                });
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 3686)
                    .bytes(b"Tried closing a connection, but there is no peer assigned to NetConnectionID: ")
                    .bytes(&[(conn_id) as u8])
                    .newline();
            }
        }
    }
}

// Online::CheckPendingMessages
pub(crate) unsafe extern "C" fn online_check_pending_messages(this: Ptr) {
    unsafe {
        // Locking online_session->connected_peers_lock here because it's used in some arrays here, and if done more specifically
        // theres a risk for overlapping locks with CheckNewMessages(), causing a full lockup.
        // TODO: Reduce number of locks in multiplayer.
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let guard_2_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard_2 = guard_2_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_INCOMING_MESSAGES_LOCK),
                );
            });
            {
                let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_INCOMING_MESSAGES);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    'body_1: {
                        let it: Ptr = view::cursor(begin1);
                        {
                            let category: i32 = *((ffi::online_message_ref_get_data(
                                it.add(INCOMING_MESSAGE_MESSAGE),
                            ))
                            .add(ONLINE_MESSAGE_BASE_CAT))
                            .cast::<i32>();
                            if *this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
                                && (category != TRANSIENT)
                            {
                                break 'body_1;
                            }
                            // Overgrowth Online: a guest sending what only the host sends: refused
                            if ffi::online_is_hosting(this)
                                && ffi::online_host_only_message(
                                    this,
                                    ffi::online_message_handler_template_get_message_type(
                                        ffi::global_message_handler(),
                                        it.add(INCOMING_MESSAGE_MESSAGE),
                                    ),
                                )
                            {
                                if ({
                                    let place = this.add(ONLINE_NET_REFUSED);
                                    let previous = *place.cast::<u64>();
                                    *place.cast::<u64>() =
                                        (*place.cast::<u64>()).wrapping_add(1u64);
                                    previous
                                })
                                .wrapping_rem(50i32 as u64)
                                    == (0i32 as u64)
                                {
                                    {
                                        crate::logging::Line::new(
                                            WARNING,
                                            b"__",
                                            b"regroup.cpp",
                                            3705,
                                        )
                                        .bytes(b"Overgrowth Online: peer ")
                                        .number(
                                            (*it.add(INCOMING_MESSAGE_FROM).cast::<u8>() as i32)
                                                as i32,
                                        )
                                        .bytes(b" sent a host's message (type ")
                                        .number(
                                            (ffi::online_message_handler_template_get_message_type(
                                                ffi::global_message_handler(),
                                                it.add(INCOMING_MESSAGE_MESSAGE),
                                            ) as i32)
                                                as i32,
                                        )
                                        .bytes(b"): refused")
                                        .newline();
                                    }
                                }
                                break 'body_1;
                            }
                            ffi::online_message_handler_template_execute(
                                ffi::global_message_handler(),
                                it.add(INCOMING_MESSAGE_MESSAGE),
                                *it.add(INCOMING_MESSAGE_FROM).cast::<u8>(),
                            );
                            // Overgrowth Online: a client's character sounds go to the other clients too
                            if ffi::online_is_hosting(this) {
                                let type_value: u16 =
                                    ffi::online_message_handler_template_get_message_type(
                                        ffi::global_message_handler(),
                                        it.add(INCOMING_MESSAGE_MESSAGE),
                                    );
                                if ((((((type_value as i32)
                                    == (ffi::online_message_handler_template_get_message_type_2(
                                        ffi::global_message_handler(),
                                    ) as i32))
                                    || ((type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_3(
                                            ffi::global_message_handler(),
                                        ) as i32)))
                                    || ((type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_4(
                                            ffi::global_message_handler(),
                                        ) as i32)))
                                    || ((type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_5(
                                            ffi::global_message_handler(),
                                        ) as i32)))
                                    || ((type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_6(
                                            ffi::global_message_handler(),
                                        ) as i32)))
                                    || ((type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_7(
                                            ffi::global_message_handler(),
                                        ) as i32))
                                {
                                    ffi::online_relay_from_peer(
                                        this,
                                        it.add(INCOMING_MESSAGE_MESSAGE),
                                        *it.add(INCOMING_MESSAGE_FROM).cast::<u8>(),
                                    );
                                    ffi::atomic_base_next(this.add(ONLINE_SOUNDS_FROM_CLIENTS));
                                } else {
                                    if (type_value as i32)
                                        == (ffi::online_message_handler_template_get_message_type_8(
                                            ffi::global_message_handler(),
                                        ) as i32)
                                    {
                                        ffi::online_send_13(this, it.add(INCOMING_MESSAGE_MESSAGE));
                                    } else {
                                        if (type_value as i32) == (ffi::online_message_handler_template_get_message_type_9(ffi::global_message_handler()) as i32) {
                                            ffi::online_relay_script_message(
                                                this,
                                                 it.add(INCOMING_MESSAGE_MESSAGE),
                                                 *it.add(INCOMING_MESSAGE_FROM).cast::<u8>()
                                            );
                                        } else {
                                            if ((((type_value as i32) == (ffi::online_message_handler_template_get_message_type_10(ffi::global_message_handler()) as i32)) && *this.add(ONLINE_BUILD_SESSION).cast::<bool>()) && ffi::online_is_builder(
                                                this,
                                                 ffi::online_api_player_id(this, *it.add(INCOMING_MESSAGE_FROM).cast::<u8>())
                                            )) && !(ffi::online_claimed_by_other(
                                                this,
                                                 ffi::editor_transform_change_target(
                                                    ffi::online_message_ref_get_data(it.add(INCOMING_MESSAGE_MESSAGE))
                                                ),
                                                 ffi::online_api_player_id(this, *it.add(INCOMING_MESSAGE_FROM).cast::<u8>())
                                            )) {
                                                ffi::online_relay_from_peer(
                                                    this,
                                                     it.add(INCOMING_MESSAGE_MESSAGE),
                                                     *it.add(INCOMING_MESSAGE_FROM).cast::<u8>()
                                                );
                                            } else {
                                                if ((type_value as i32) == (ffi::online_message_handler_template_get_message_type_11(ffi::global_message_handler()) as i32)) && ffi::online_is_builder(
                                                    this,
                                                     ffi::online_api_player_id(this, *it.add(INCOMING_MESSAGE_FROM).cast::<u8>())
                                                ) {
                                                    ffi::online_relay_from_peer(
                                                        this,
                                                         it.add(INCOMING_MESSAGE_MESSAGE),
                                                         *it.add(INCOMING_MESSAGE_FROM).cast::<u8>()
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1, 8);
                }
            }
            ffi::vector_clear_12(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_INCOMING_MESSAGES),
            );
        }
        if *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() {
            ffi::online_apply_player_input(this);
        }
    }
}

// Online::ApplyPlayerInput
pub(crate) unsafe extern "C" fn online_apply_player_input(this: Ptr) {
    unsafe {
        remote_input::apply(this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read());
    }
}

// Online::GetOwnPlayerState
pub(crate) unsafe extern "C" fn online_get_own_player_state(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let fallback_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let fallback = fallback_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        *fallback.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            ffi::init_player_state_2(output, fallback);
            return output;
        }
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        let own_peer: u8 = ffi::online_local_peer_id(this);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            it_storage.create(|dst| {
                ffi::unordered_map_find_3(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    tmp.put(ffi::online_local_lobby_leader_player_id(this)),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_3(
                it,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_3(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) && ((*ffi::node_iterator_get_2(it)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_PEER_ID)
                .cast::<u8>() as i32)
                == (own_peer as i32))
        } {
            *this.add(ONLINE_OWN_STATE_MISSING_LOGGED).cast::<bool>() = false;
            ffi::init_player_state_3(output, ffi::node_iterator_get_2(it).add(PAIR_SECOND_2));
            return output;
        }
        // A couch's original primary may have left. Transport peer IDs remain
        // stable; they are not logical player IDs after removal or host migration.
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if !(*entry
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                            && ((*entry
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>() as i32)
                                == (own_peer as i32))
                        {
                            *this.add(ONLINE_OWN_STATE_MISSING_LOGGED).cast::<bool>() = false;
                            ffi::init_player_state_3(output, entry.add(PAIR_SECOND_2));
                            return output;
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        // Overgrowth Online: a joining client has none until the host assigns it,
        // and the per-frame callers ask meanwhile: said once, not every frame. No
        // character (a default PlayerState's object_id is 1, a real object)
        if !(*this.add(ONLINE_OWN_STATE_MISSING_LOGGED).cast::<bool>()) {
            *this.add(ONLINE_OWN_STATE_MISSING_LOGGED).cast::<bool>() = true;
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 3792)
                    .bytes(b"Tried to get own players state, but there is no state registered for player id: ")
                    .text(tmp_4.create(|dst|{
                        ffi::std_to_string_2(
                            dst,
                             *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID)).cast::<u32>()
                        );
                    }))
                    .newline();
            }
        }
        ffi::init_player_state_2(output, fallback);
        output
    }
}

// Online::TryGetPlayerState
pub(crate) unsafe extern "C" fn online_try_get_player_state(
    this: Ptr,
    player_state: Ptr,
    object_id: i32,
) -> bool {
    unsafe {
        if ffi::online_is_active(this) {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let it: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if *it
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == object_id
                            {
                                ffi::player_state_assign(player_state, it.add(PAIR_SECOND_2));
                                return true;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        false
    }
}

// Online::AssignNewControllerForPlayer
pub(crate) unsafe extern "C" fn online_assign_new_controller_for_player(
    this: Ptr,
    mut player_id: u32,
) {
    unsafe {
        *((ffi::unordered_map_at_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut player_id).cast::<u8>(),
        ))
        .add(PLAYER_STATE_CONTROLLER_ID))
        .cast::<i32>() = ffi::input_allocate_remote_player_input(ffi::input_instance());
        *((ffi::unordered_map_at_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut player_id).cast::<u8>(),
        ))
        .add(PLAYER_STATE_CAMERA_ID))
        .cast::<i32>() =
            ffi::active_cameras_create_virtual_camera_instance(ffi::active_cameras_instance());
    }
}

// Online::CompressData
pub(crate) unsafe fn online_compress_data(this: Ptr, out_value: Ptr, input: &[u8]) -> u64 {
    unsafe {
        if input.is_empty() {
            return 0;
        }
        let level = this.add(ONLINE_COMPRESSION_LEVEL).cast::<i32>().read();
        let capacity = zstd_native::compress_bound(input.len());
        ffi::vector_resize(out_value, capacity as u64);
        let bytes = compression::encode(input, view::elements::<1>(out_value).write_slice(), level)
            .unwrap_or(0) as u64;
        ffi::vector_resize(out_value, bytes);
        bytes
    }
}

// Online::GetPlayerCount
pub(crate) unsafe extern "C" fn online_get_player_count(this: Ptr) -> u32 {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        ffi::unordered_map_size_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
        ) as u32
    }
}

// Online::BroadcastChatMessage
pub(crate) unsafe extern "C" fn online_broadcast_chat_message(this: Ptr, chat_message: Ptr) {
    unsafe {
        if ffi::online_is_active(this) {
            if ffi::online_is_hosting(this) {
                if ffi::online_utility_is_command(chat_message) {
                    ffi::online_utility_handle_command(
                        *((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                        .cast::<u32>(),
                        chat_message,
                    );
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_add_local_chat_message(
                            this,
                            tmp_3.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_2.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp.create(|dst| {
                                                ffi::online_utility_get_player_name(dst);
                                            }),
                                            c_text(c": "),
                                        );
                                    }),
                                    chat_message,
                                );
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_send_raw_chat_message(
                            this,
                            tmp_6.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::online_utility_get_player_name(dst);
                                            }),
                                            c_text(c": "),
                                        );
                                    }),
                                    chat_message,
                                );
                            }),
                        );
                    }
                }
            } else {
                ffi::online_send_raw_chat_message(this, chat_message);
            }
        }
    }
}

// Online::SendRawChatMessage
pub(crate) unsafe extern "C" fn online_send_raw_chat_message(this: Ptr, raw_chat_entry: Ptr) {
    unsafe {
        if ffi::online_is_active(this) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_21(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, raw_chat_entry);
                    }),
                );
            }
            if ffi::online_is_hosting(this) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_add_local_chat_message(
                        this,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, raw_chat_entry);
                        }),
                    );
                }
            }
        }
    }
}

// Online::GetPlayerStates
pub(crate) unsafe extern "C" fn online_get_player_states(output: Ptr, this: Ptr) -> Ptr {
    unsafe { super::roster::copy_into(output, this) }
    output
}

pub(crate) unsafe extern "C" fn online_send(this: Ptr, message_ref: Ptr) {
    unsafe { batch::enqueue(this, None, message_ref) }
}

pub(crate) unsafe extern "C" fn online_send_to(this: Ptr, target: u8, message_ref: Ptr) {
    unsafe { batch::enqueue(this, Some(target), message_ref) }
}

// Online::SendIntFloatScriptParam
pub(crate) unsafe extern "C" fn online_send_int_float_script_param(
    this: Ptr,
    id: u32,
    key_value: Ptr,
    param: Ptr,
) {
    unsafe {
        if ffi::script_param_is_float(param) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_22(
                    this,
                    id,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, key_value);
                    }),
                    ffi::script_param_get_float(param),
                    FLOAT,
                    ffi::editor_type(ffi::script_param_editor(param)),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            ffi::editor_get_details(ffi::script_param_editor(param)),
                        );
                    }),
                );
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_23(
                    this,
                    id,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, key_value);
                    }),
                    ffi::script_param_get_int(param),
                    INT,
                    ffi::editor_type(ffi::script_param_editor(param)),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            ffi::editor_get_details(ffi::script_param_editor(param)),
                        );
                    }),
                );
            }
        }
    }
}

// Online::SendStringScriptParam
pub(crate) unsafe extern "C" fn online_send_string_script_param(
    this: Ptr,
    id: u32,
    key_value: Ptr,
    param: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_24(
                this,
                id,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::script_param_get_string_for_socket(dst, param);
                }),
                ffi::editor_type(ffi::script_param_editor(param)),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        ffi::editor_get_details(ffi::script_param_editor(param)),
                    );
                }),
            );
        }
    }
}

// Online::SetDefaultHotJoinCharacter
pub(crate) unsafe extern "C" fn online_set_default_hot_join_character(this: Ptr, path: Ptr) {
    unsafe {
        ffi::basic_string_assign_2(this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH), path);
    }
}

// Online::GetDefaultHotJoinCharacter
pub(crate) unsafe extern "C" fn online_get_default_hot_join_character(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH));
        output
    }
}

// Online::SessionStarted
pub(crate) unsafe extern "C" fn online_session_started(this: Ptr, host_started_the_level: bool) {
    unsafe {
        *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = host_started_the_level;
    }
}

// Online::ForceMapStartOnLoad
pub(crate) unsafe extern "C" fn online_force_map_start_on_load(this: Ptr) -> bool {
    unsafe { *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() }
}

// Online::AllClientsReady
pub(crate) unsafe extern "C" fn online_all_clients_ready(this: Ptr) -> bool {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        ffi::client_connection_manager_is_every_client_loaded(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
        )
    }
}

// Online::GetScriptParamsFromID
pub(crate) unsafe extern "C" fn online_get_script_params_from_id(_this: Ptr, id: i32) -> Ptr {
    unsafe {
        if ffi::engine_get_scene_graph(ffi::engine_instance()) != NULL {
            if (id as u32) == u32::MAX {
                return ffi::level_script_params(
                    *((ffi::engine_get_scene_graph(ffi::engine_instance())).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                );
            }
            let o: Ptr = ffi::scene_graph_get_object_from_id(
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                id,
            );
            if o != NULL {
                return ffi::object_get_script_params(o);
            }
        }
        NULL
    }
}

// Online::UpdateMovementObjectFromID
pub(crate) unsafe extern "C" fn online_update_movement_object_from_id(_this: Ptr, id: u32) {
    unsafe {
        if id != u32::MAX {
            let o: Ptr = ffi::scene_graph_get_object_from_id(
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                id as i32,
            );
            if (o != NULL) && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)) {
                ffi::movement_object_update_script_params(o);
            }
        }
    }
}

// Online::SetAvatarCameraAttachedMode
pub(crate) unsafe extern "C" fn online_set_avatar_camera_attached_mode(
    this: Ptr,
    mode: bool,
) -> bool {
    unsafe {
        {
            let place = this.add(ONLINE_ATTACH_AVATAR_CAMERA);
            *place.cast::<bool>() = mode;
            *place.cast::<bool>()
        }
    }
}

// Online::IsAvatarCameraAttached
pub(crate) unsafe extern "C" fn online_is_avatar_camera_attached(this: Ptr) -> bool {
    unsafe {
        *this.add(ONLINE_ATTACH_AVATAR_CAMERA).cast::<bool>()
            && ((*((*((ffi::engine_get_scene_graph(ffi::engine_instance()))
                .add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                == (K_IN_GAME as i32))
    }
}

// Online::SendLevelMessage
pub(crate) unsafe extern "C" fn online_send_level_message(this: Ptr, msg: Ptr) {
    unsafe {
        use super::coop::Checkpoint;
        let message = super::coop::checkpoint(crate::text::bytes(msg));
        match message {
            Checkpoint::Restart { peer, avatar } => {
                // The receiver inserts the authenticated sender ID and
                // translates the #avatar token before local dispatch.
                if ffi::online_is_hosting(this)
                    && *this
                        .add(ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE)
                        .cast::<bool>()
                    && ffi::online_can_coop_checkpoint_restart(this, peer, avatar)
                {
                    *this.add(ONLINE_COOP_RESTART_PEER) = peer;
                    *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = avatar;
                }
                return;
            }
            Checkpoint::Regroup(anchor) => {
                // Only the host's authored CheckReset may publish a roster.
                if !ffi::online_is_hosting(this)
                    || *this
                        .add(ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE)
                        .cast::<bool>()
                    || !ffi::lich_regroup_pending(ffi::checkpoint_party())
                    || !ffi::online_coop_campaign(this)
                    || !ffi::online_campaign_character_on_main_team(this, anchor)
                {
                    return;
                }
                let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let players = players_storage.create(|dst| {
                    ffi::checkpoint_players(
                        dst,
                        this,
                        ffi::engine_get_scene_graph(ffi::engine_instance()),
                    );
                });
                ffi::lich_regroup_begin(
                    ffi::checkpoint_party(),
                    anchor,
                    view::elements::<36>(players).first,
                    view::elements::<36>(players).len(),
                );
                return;
            }
            Checkpoint::Invalid => return,
            Checkpoint::Other => {}
        }
        if (ffi::std_equal(msg, c_text(c"reset")) && ffi::online_is_hosting(this))
            && !(*this
                .add(ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE)
                .cast::<bool>())
        {
            *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = 1i32.wrapping_neg();
            ffi::lich_regroup_reset(
                ffi::checkpoint_party(),
                (*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()
                    && ffi::online_coop_campaign(this))
                    && (ffi::online_campaign_party_size(this) > 1i32),
            );
            ffi::vector_clear_3(this.add(ONLINE_PENDING_REVIVES));
        }
        // Overgrowth Online: level scripts' own channel to the clients ("ohl ...")
        if ffi::basic_string_compare(msg, 0i32 as u64, 4i32 as u64, c_text(c"ohl ")) == 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_9(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, msg);
                    }),
                );
            }
            return;
        }
        // we currently only want start_dialogue
        if ffi::basic_string_find(msg, c_text(c"reset")) == u64::MAX {
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_9(
                this,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, msg);
                }),
            );
        }
    }
}

// Online::TranslateIDs

// "#<id>" tokens: our ids to the host's (to_common) or the host's to ours
pub(crate) unsafe extern "C" fn online_translate_i_ds(
    output: Ptr,
    this: Ptr,
    msg: Ptr,
    to_common: bool,
) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let mut i: u64 = 0i32 as u64;
        while i < view::characters(msg).len() {
            if (((*view::characters(msg).get(i).cast::<i8>() as i32) == (35i8 as i32))
                && (i.wrapping_add(1i32 as u64) < view::characters(msg).len()))
                && ((crate::text::digit(
                    (*(view::characters(msg).get(i.wrapping_add(1i32 as u64))).cast::<i8>() as u8)
                        as i32,
                ) != 0i32)
                    || ((*(view::characters(msg).get(i.wrapping_add(1i32 as u64))).cast::<i8>()
                        as i32)
                        == (45i8 as i32)))
            {
                let mut j: u64 = i.wrapping_add(1i32 as u64);
                if (*view::characters(msg).get(j).cast::<i8>() as i32) == (45i8 as i32) {
                    j = j.wrapping_add(1u64);
                }
                while (j < view::characters(msg).len())
                    && (crate::text::digit(
                        (*view::characters(msg).get(j).cast::<i8>() as u8) as i32,
                    ) != 0i32)
                {
                    j = j.wrapping_add(1u64);
                }
                let mut id: i32 = {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::atoi(
                        view::characters(tmp.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                msg,
                                i.wrapping_add(1i32 as u64),
                                j.wrapping_sub(i).wrapping_sub(1i32 as u64),
                            );
                        }))
                        .first,
                    )
                };
                if id >= 0i32 {
                    id = if to_common {
                        ffi::online_get_original_id(this, id)
                    } else {
                        ffi::online_get_object_id(this, id)
                    };
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign(
                        out_value,
                        tmp_3.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"#"),
                                tmp_2.create(|dst| {
                                    ffi::std_to_string(dst, id);
                                }),
                            );
                        }),
                    );
                }
                i = j;
            } else {
                ffi::basic_string_add_assign_3(
                    out_value,
                    *(view::characters(msg).get({
                        let previous = i;
                        i = i.wrapping_add(1u64);
                        previous
                    }))
                    .cast::<i8>(),
                );
            }
        }
        ffi::init_basic_string_4(output, out_value);
        output
    }
}

// HotspotLocal
pub(crate) unsafe fn hotspot_local(h: Ptr, p: Ptr) -> crate::view::Components<3> {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_star(
                tmp.create(|dst| {
                    ffi::invert(dst, ffi::object_get_transform(h));
                }),
                p,
            )
        }
    }
}

// InBox
pub(crate) unsafe extern "C" fn in_box(l: Ptr) -> bool {
    unsafe {
        ((ffi::std_fabs(*l.wrapping_add(0).cast::<f32>()) <= 2.0f32)
            && (ffi::std_fabs(*l.wrapping_add(4).cast::<f32>()) <= 2.0f32))
            && (ffi::std_fabs(*l.wrapping_add(8).cast::<f32>()) <= 2.0f32)
    }
}

// FallDeathActive

// A fall death checkpoint kills only once the level's progress has reached it (its
// level script acts on the message only then). Before, its box is air over the climb:
// Sky Ark's checkpoint 7 box holds checkpoints 0-4, and every spot there was refused
pub(crate) unsafe extern "C" fn fall_death_active(sg: Ptr, h: Ptr, context: i32) -> bool {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(h);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"checkpoint_id"));
                }),
            )) || !(ffi::script_params_has_param(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"level_hotspot_id"));
                }),
            ))
        } {
            return true;
        }
        let o: Ptr = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::scene_graph_get_object_from_id(
                sg,
                ffi::script_params_as_get_int(
                    params,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"level_hotspot_id"));
                    }),
                ),
            )
        };
        if (o == NULL) || ((ffi::object_get_type(o) as i32) != (HOTSPOT_OBJECT as i32)) {
            return true;
        }
        let level: Ptr = o;
        if {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !ffi::hotspot_has_script(level)
                || !(ffi::hotspot_as_has_var(
                    level,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"progress"));
                    }),
                ))
        } {
            return true;
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (context >= 0i32)
                && ffi::hotspot_has_function(
                    level,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_2(
                            dst,
                            c_text(c"int CoopCourseProgressForCharacter(int)"),
                        );
                    }),
                )
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::hotspot_query_int_function(
                    level,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_2(
                            dst,
                            c_text(c"int CoopCourseProgressForCharacter(int)"),
                        );
                    }),
                    context,
                ) >= ffi::script_params_as_get_int(
                    params,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"checkpoint_id"));
                    }),
                );
            }
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::hotspot_as_get_int_var(
                level,
                tmp_8.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"progress"));
                }),
            ) >= ffi::script_params_as_get_int(
                params,
                tmp_9.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"checkpoint_id"));
                }),
            )
        }
    }
}

// Online::GroundHazard
pub(crate) unsafe extern "C" fn online_ground_hazard(
    _this: Ptr,
    ground: Ptr,
    context: i32,
) -> bool {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if sg == NULL {
            return false;
        }
        {
            let range1: Ptr = sg.add(SCENE_GRAPH_HOTSPOTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let o: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if ((o == NULL)
                            || ((ffi::object_get_type(o) as i32) != (HOTSPOT_OBJECT as i32)))
                            || !(*o.add(OBJECT_ENABLED).cast::<bool>())
                        {
                            break 'body_1;
                        }
                        let h: Ptr = o;
                        let file: Ptr = ffi::hotspot_get_script_file(h);
                        let water: bool = (ffi::basic_string_find(file, c_text(c"wet_cube"))
                            != u64::MAX)
                            || (ffi::basic_string_find(file, c_text(c"wet_cylinder")) != u64::MAX);
                        let lethal: bool = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ffi::basic_string_find(file, c_text(c"kill")) != u64::MAX)
                                || (ffi::basic_string_find(file, c_text(c"spike")) != u64::MAX))
                                || (((ffi::basic_string_find(file, c_text(c"checkpoint"))
                                    != u64::MAX)
                                    && ffi::script_params_has_param(
                                        ffi::object_get_script_params(h),
                                        tmp.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"fall_death"));
                                        }),
                                    ))
                                    && ffi::fall_death_active(sg, h, context))
                        };
                        if water {
                            // Deeper than a wade (the surface is the top of the box), or lethal water
                            let l_storage = std::pin::pin!(Storage::<12>::new(None));
                            let l = l_storage.create(|dst| {
                                ffi::hotspot_local(h, ground).store(dst);
                            });
                            let inside: bool = if ffi::basic_string_find(
                                file,
                                c_text(c"wet_cylinder"),
                            ) != u64::MAX
                            {
                                ((*l.wrapping_add(0).cast::<f32>()
                                    * *l.wrapping_add(0).cast::<f32>())
                                    + (*l.wrapping_add(8).cast::<f32>()
                                        * *l.wrapping_add(8).cast::<f32>()))
                                    <= 4.0f32
                            } else {
                                (ffi::std_fabs(*l.wrapping_add(0).cast::<f32>()) <= 2.0f32)
                                    && (ffi::std_fabs(*l.wrapping_add(8).cast::<f32>()) <= 2.0f32)
                            };
                            if (inside && (*l.wrapping_add(4).cast::<f32>() <= 2.0f32))
                                && (*l.wrapping_add(4).cast::<f32>() >= -2.5f32)
                            {
                                let surface: f32 = {
                                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                    *((tmp_3.create(|dst| {
                                        ffi::mat4_star(
                                            ffi::object_get_transform(h),
                                            tmp_2.create(|dst| {
                                                (view::Components::<3>([
                                                    *l.wrapping_add(0).cast::<f32>(),
                                                    2.0f32,
                                                    *l.wrapping_add(8).cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            }),
                                        )
                                        .store(dst);
                                    }))
                                    .wrapping_add(4))
                                    .cast::<f32>()
                                };
                                if {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ((surface - *ground.wrapping_add(4).cast::<f32>()) > 0.5f32)
                                        || ffi::script_params_has_param(
                                            ffi::object_get_script_params(h),
                                            tmp_4.create(|dst| {
                                                ffi::init_basic_string_2(dst, c_text(c"Lethal"));
                                            }),
                                        )
                                } {
                                    return true;
                                }
                            }
                        } else {
                            if lethal {
                                // The feet or the body in it
                                if {
                                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::in_box(tmp_5.create(|dst| {
                                        ffi::hotspot_local(h, ground).store(dst);
                                    })) || ffi::in_box(tmp_8.create(|dst| {
                                        ffi::hotspot_local(
                                            h,
                                            tmp_7.create(|dst| {
                                                view::Components::<3>::load(ground)
                                                    .add(view::Components::<3>::load(tmp_6.create(
                                                        |dst| {
                                                            (view::Components::<3>([
                                                                0.0f32, 1.0f32, 0.0f32,
                                                            ]))
                                                            .store(dst);
                                                        },
                                                    )))
                                                    .store(dst);
                                            }),
                                        )
                                        .store(dst);
                                    }))
                                } {
                                    return true;
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        false
    }
}

static ONCE_DIRECTIONS: OnceValue<96> = OnceValue::new(None); // SpawnFooting

// A center hit can be the lip of a cliff, a sloping bevel or even a rail.
// Check the leg collider's footprint, including the diagonals. PvP also needs
// room for the first step in any direction after control returns to the player.
pub(crate) unsafe extern "C" fn spawn_footing(world: Ptr, floor: Ptr, competitive: bool) -> bool {
    unsafe {
        let d: f32 = 0.707_106_77_f32;
        let _directions = ONCE_DIRECTIONS.get(|dst| {
            {
                zero_bytes(dst, 96);
                (view::Components::<3>([1_f32, (0i32 as f32), (0i32 as f32)])).store(dst.add(0));
                (view::Components::<3>([
                    (1i32.wrapping_neg() as f32),
                    (0i32 as f32),
                    (0i32 as f32),
                ]))
                .store(dst.add(12));
                (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32])).store(dst.add(24));
                (view::Components::<3>([
                    (0i32 as f32),
                    (0i32 as f32),
                    (1i32.wrapping_neg() as f32),
                ]))
                .store(dst.add(36));
                (view::Components::<3>([d, (0i32 as f32), d])).store(dst.add(48));
                (view::Components::<3>([d, (0i32 as f32), -d])).store(dst.add(60));
                (view::Components::<3>([-d, (0i32 as f32), d])).store(dst.add(72));
                (view::Components::<3>([-d, (0i32 as f32), -d])).store(dst.add(84));
            };
        });
        let supported_storage = std::pin::pin!(Storage::<16>::new(None));
        let supported = supported_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = floor;
                *dst.add(8).cast::<Ptr>() = world;
            };
        });
        if !spawn_footing_supported(supported, 0.45_f32, 0.3_f32) {
            return false;
        }
        if !competitive {
            return true;
        }
        if !spawn_footing_supported(supported, 1.1_f32, 0.55_f32) {
            return false;
        }
        // A search anchored partway up a stack can hit the joint between two
        // blocks. From inside the solid an upward ray exits through the *top*.
        // An ordinary ceiling presents its underside and is safe above headroom.
        let ceiling_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_tri_result_callback
        )));
        let ceiling = ceiling_storage.create(|dst| {
            ffi::init_simple_ray_tri_result_callback(dst);
        });
        *ceiling.add(RAY_RESULT_CALLBACK_M_FLAGS).cast::<u32>() = K_F_KEEP_UNFLIPPED_NORMAL;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_check_ray_tri_collision_info(
                world,
                tmp_2.create(|dst| {
                    view::Components::<3>::load(floor)
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), STAND_HEIGHT, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                tmp_4.create(|dst| {
                    view::Components::<3>::load(floor)
                        .add(view::Components::<3>::load(tmp_3.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 64_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                ceiling,
            );
        }
        if ffi::ray_result_callback_has_hit(ceiling)
            && (*ceiling
                .add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL)
                .wrapping_add(4)
                .cast::<f32>()
                > (0i32 as f32))
        {
            return false;
        }
        // A clear vertical ray alone doesn't prevent a nearby wall from pushing
        // the avatar sideways on the first physics tick.
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_6.create(|dst| {
                {
                    let items = tmp_5.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<f32>() = STAND_HEIGHT;
                            *dst.add(4).cast::<f32>() = 1.35_f32;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin1: Ptr = ffi::initializer_list_begin(range1);
            let end1: Ptr = ffi::initializer_list_end(range1);
            while begin1 != end1 {
                {
                    let height: f32 = *begin1.cast::<f32>();
                    {
                        let center_storage = std::pin::pin!(Storage::<12>::new(None));
                        let center = {
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            center_storage.create(|dst| {
                                view::Components::<3>::load(floor)
                                    .add(view::Components::<3>::load(tmp_7.create(|dst| {
                                        (view::Components::<3>([
                                            (0i32 as f32),
                                            height,
                                            (0i32 as f32),
                                        ]))
                                        .store(dst);
                                    })))
                                    .store(dst);
                            })
                        };
                        if {
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_8.create(|dst| {
                                ffi::bullet_world_check_sphere_collision_slide(
                                    world, center, 0.45_f32,
                                )
                                .store(dst);
                            }))
                            .sub(view::Components::<3>::load(center))
                            .length_squared()
                                > 0.001_f32
                        } {
                            return false;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        true
    }
}
pub(crate) unsafe extern "C" fn spawn_footing_supported(
    environment: Ptr,
    radius: f32,
    step: f32,
) -> bool {
    unsafe {
        let floor = *environment.add(0).cast::<Ptr>();
        let world = *environment.add(8).cast::<Ptr>();
        {
            {
                let range2: Ptr = ONCE_DIRECTIONS.get(|_| unreachable!());
                let mut begin2: Ptr = range2;
                let end2: Ptr = range2.wrapping_offset((8i64 as isize) * 12);
                while begin2 != end2 {
                    {
                        let direction: Ptr = begin2;
                        {
                            let p_storage = std::pin::pin!(Storage::<12>::new(None));
                            let p = {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                p_storage.create(|dst| {
                                    view::Components::<3>::load(floor)
                                        .add(view::Components::<3>::load(tmp.create(|dst| {
                                            ffi::star(dst, direction, radius);
                                        })))
                                        .store(dst);
                                })
                            };
                            let hit_storage = std::pin::pin!(Storage::<12>::new(None));
                            let hit = hit_storage.create(|dst| {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                            let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                            let normal = normal_storage.create(|dst| {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                ((ffi::bullet_world_check_ray_collision_2(
                                    world,
                                    tmp_3.create(|dst| {
                                        view::Components::<3>::load(p)
                                            .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                                (view::Components::<3>([
                                                    (0i32 as f32),
                                                    0.7_f32,
                                                    (0i32 as f32),
                                                ]))
                                                .store(dst);
                                            })))
                                            .store(dst);
                                    }),
                                    tmp_5.create(|dst| {
                                        view::Components::<3>::load(p)
                                            .sub(view::Components::<3>::load(tmp_4.create(|dst| {
                                                (view::Components::<3>([
                                                    (0i32 as f32),
                                                    step,
                                                    (0i32 as f32),
                                                ]))
                                                .store(dst);
                                            })))
                                            .store(dst);
                                    }),
                                    hit,
                                    normal,
                                ))
                                .is_null()
                                    || (ffi::std_abs(
                                        *hit.wrapping_add(4).cast::<f32>()
                                            - *floor.wrapping_add(4).cast::<f32>(),
                                    ) > step))
                                    || (*normal.wrapping_add(4).cast::<f32>() < 0.7_f32)
                            } {
                                return false;
                            }
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 12);
                }
            }
            true
        }
    }
}

// Online::FindSafeSpot
pub(crate) unsafe extern "C" fn online_find_safe_spot(
    this: Ptr,
    base: Ptr,
    facing: Ptr,
    index: i32,
    spot: Ptr,
    context: i32,
) -> bool {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if (sg == NULL) || (*sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() == NULL) {
            return false;
        }
        let world: Ptr = *sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>();
        let up_storage = std::pin::pin!(Storage::<12>::new(None));
        let up = up_storage.create(|dst| {
            (view::Components::<3>([0.0f32, 1.0f32, 0.0f32])).store(dst);
        });
        // The ground under the base point (a jump or a step off a ledge: further down)
        let hit_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit = hit_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_check_ray_collision_3(
                world,
                tmp_2.create(|dst| {
                    view::Components::<3>::load(base)
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            ffi::star(dst, up, 0.5f32);
                        })))
                        .store(dst);
                }),
                tmp_4.create(|dst| {
                    view::Components::<3>::load(base)
                        .sub(view::Components::<3>::load(tmp_3.create(|dst| {
                            ffi::star(dst, up, 6.0f32);
                        })))
                        .store(dst);
                }),
                hit,
            ) == NULL
        } {
            return false;
        }
        let ground: f32 = *hit.wrapping_add(4).cast::<f32>();
        let mut above: f32 = *base.wrapping_add(4).cast::<f32>() - ground;
        let competitive: bool = ffi::online_is_competitive(this);
        if (competitive || (above < 0.3_f32)) || (above > 1.3_f32) {
            above = STAND_HEIGHT;
        }
        let f_storage = std::pin::pin!(Storage::<12>::new(None));
        let f = f_storage.create(|dst| {
            copy_bytes(facing, dst, 12);
        });
        *f.wrapping_add(4).cast::<f32>() = 0.0f32;
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(
                if view::Components::<3>::load(f).length_squared() > 1E-6_f32 {
                    tmp_5.create(|dst| {
                        ffi::normalize(dst, f);
                    })
                } else {
                    tmp_6.create(|dst| {
                        (view::Components::<3>([0.0f32, 0.0f32, 1.0f32])).store(dst);
                    })
                },
            )
            .store(f);
        }
        let right_storage = std::pin::pin!(Storage::<12>::new(None));
        let right = right_storage.create(|dst| {
            (view::Components::<3>([
                -(*f.wrapping_add(8).cast::<f32>()),
                0.0f32,
                *f.wrapping_add(0).cast::<f32>(),
            ]))
            .store(dst);
        });
        // Index 0: the base itself first. Then beside, behind, in front, in three
        // rings; each player starts at its own place in the first
        let k_side_storage = std::pin::pin!(Storage::<32>::new(None));
        let k_side = k_side_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<f32>() = 1.0f32;
                *dst.add(4).cast::<f32>() = -1.0f32;
                *dst.add(8).cast::<f32>() = 0.0f32;
                *dst.add(12).cast::<f32>() = 1.0f32;
                *dst.add(16).cast::<f32>() = -1.0f32;
                *dst.add(20).cast::<f32>() = 0.0f32;
                *dst.add(24).cast::<f32>() = 1.0f32;
                *dst.add(28).cast::<f32>() = -1.0f32;
            };
        });
        let k_back_storage = std::pin::pin!(Storage::<32>::new(None));
        let k_back = k_back_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<f32>() = 0.0f32;
                *dst.add(4).cast::<f32>() = 0.0f32;
                *dst.add(8).cast::<f32>() = -1.0f32;
                *dst.add(12).cast::<f32>() = -1.0f32;
                *dst.add(16).cast::<f32>() = -1.0f32;
                *dst.add(20).cast::<f32>() = 1.0f32;
                *dst.add(24).cast::<f32>() = 1.0f32;
                *dst.add(28).cast::<f32>() = 1.0f32;
            };
        });
        let k_ring_storage = std::pin::pin!(Storage::<12>::new(None));
        let k_ring = k_ring_storage.create(|dst| {
            {
                zero_bytes(dst, 12);
                *dst.add(0).cast::<f32>() = 1.2_f32;
                *dst.add(4).cast::<f32>() = 2.4_f32;
                *dst.add(8).cast::<f32>() = 3.6_f32;
            };
        });
        let candidates_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_21)));
        let candidates = candidates_storage.create(|dst| {
            ffi::init_vector_28(dst);
        });
        if index <= 0i32 {
            {
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_23(
                    candidates,
                    tmp_7.create(|dst| {
                        (view::Components::<3>([
                            *base.wrapping_add(0).cast::<f32>(),
                            ground,
                            *base.wrapping_add(8).cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
            }
        }
        {
            let range1: Ptr = k_ring;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((3i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let r: f32 = *begin1.cast::<f32>();
                    {
                        {
                            let mut t: i32 = 0i32;
                            while t < 8i32 {
                                {
                                    let k: i32 = {
                                        ((crate::math::scalar::maximum::<i32>(
                                            0i32,
                                            index.wrapping_sub(1i32),
                                        ))
                                        .wrapping_add(t))
                                        .wrapping_rem(8i32)
                                    };
                                    let d_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let d = {
                                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                        d_storage.create(|dst| {
                                            view::Components::<3>::load(tmp_10.create(|dst| {
                                                ffi::star(
                                                    dst,
                                                    right,
                                                    *(array_element::<4>(k_side, k as isize))
                                                        .cast::<f32>(),
                                                );
                                            }))
                                            .add(view::Components::<3>::load(tmp_11.create(
                                                |dst| {
                                                    ffi::star(
                                                        dst,
                                                        f,
                                                        *(array_element::<4>(k_back, k as isize))
                                                            .cast::<f32>(),
                                                    );
                                                },
                                            )))
                                            .store(dst);
                                        })
                                    };
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::vector_push_back_23(
                                            candidates,
                                            tmp_15.create(|dst| {
                                                view::Components::<3>::load(tmp_12.create(|dst| {
                                                    (view::Components::<3>([
                                                        *base.wrapping_add(0).cast::<f32>(),
                                                        ground,
                                                        *base.wrapping_add(8).cast::<f32>(),
                                                    ]))
                                                    .store(dst);
                                                }))
                                                .add(view::Components::<3>::load(tmp_14.create(
                                                    |dst| {
                                                        ffi::star(
                                                            dst,
                                                            tmp_13.create(|dst| {
                                                                ffi::normalize(dst, d);
                                                            }),
                                                            r,
                                                        );
                                                    },
                                                )))
                                                .store(dst);
                                            }),
                                        );
                                    }
                                }
                                t = t.wrapping_add(1i32);
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        let from_storage = std::pin::pin!(Storage::<12>::new(None));
        let from = from_storage.create(|dst| {
            (view::Components::<3>([
                *base.wrapping_add(0).cast::<f32>(),
                ground,
                *base.wrapping_add(8).cast::<f32>(),
            ]))
            .store(dst);
        });
        {
            let range1_2: Ptr = candidates;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_3: {
                    let c: Ptr = view::cursor(begin1_2);
                    {
                        let is_base: bool = {
                            let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_16.create(|dst| {
                                view::Components::<3>::load(c)
                                    .sub(view::Components::<3>::load(from))
                                    .store(dst);
                            }))
                            .length_squared()
                                < 1E-4_f32
                        };
                        // Nothing in between (a wall, a rock)
                        if {
                            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                            !is_base
                                && ((ffi::bullet_world_check_ray_collision(
                                    world,
                                    tmp_18.create(|dst| {
                                        view::Components::<3>::load(from)
                                            .add(view::Components::<3>::load(tmp_17.create(
                                                |dst| {
                                                    ffi::star(dst, up, 0.6_f32);
                                                },
                                            )))
                                            .store(dst);
                                    }),
                                    tmp_20.create(|dst| {
                                        view::Components::<3>::load(c)
                                            .add(view::Components::<3>::load(tmp_19.create(
                                                |dst| {
                                                    ffi::star(dst, up, 0.6_f32);
                                                },
                                            )))
                                            .store(dst);
                                    }),
                                ) != NULL)
                                    || (ffi::bullet_world_check_ray_collision(
                                        world,
                                        tmp_22.create(|dst| {
                                            view::Components::<3>::load(from)
                                                .add(view::Components::<3>::load(tmp_21.create(
                                                    |dst| {
                                                        ffi::star(dst, up, 1.3_f32);
                                                    },
                                                )))
                                                .store(dst);
                                        }),
                                        tmp_24.create(|dst| {
                                            view::Components::<3>::load(c)
                                                .add(view::Components::<3>::load(tmp_23.create(
                                                    |dst| {
                                                        ffi::star(dst, up, 1.3_f32);
                                                    },
                                                )))
                                                .store(dst);
                                        }),
                                    ) != NULL))
                        } {
                            break 'body_3;
                        }
                        // Solid ground at about the same height (no drop, no sea floor)
                        let g_storage = std::pin::pin!(Storage::<12>::new(None));
                        let g = g_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                        let normal = normal_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if {
                            let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_28 = std::pin::pin!(Storage::<12>::new(None));
                            (ffi::bullet_world_check_ray_collision_2(
                                world,
                                tmp_26.create(|dst| {
                                    view::Components::<3>::load(c)
                                        .add(view::Components::<3>::load(tmp_25.create(|dst| {
                                            ffi::star(dst, up, 1.5f32);
                                        })))
                                        .store(dst);
                                }),
                                tmp_28.create(|dst| {
                                    view::Components::<3>::load(c)
                                        .sub(view::Components::<3>::load(tmp_27.create(|dst| {
                                            ffi::star(dst, up, 2.5f32);
                                        })))
                                        .store(dst);
                                }),
                                g,
                                normal,
                            ))
                            .is_null()
                                || (*normal.wrapping_add(4).cast::<f32>() < 0.82_f32)
                        } {
                            break 'body_3;
                        }
                        if !is_base
                            && (ffi::std_fabs(*g.wrapping_add(4).cast::<f32>() - ground) > 0.6_f32)
                        {
                            break 'body_3;
                        }
                        // Room to stand
                        if {
                            let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_30 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_32 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::bullet_world_check_ray_collision(
                                world,
                                tmp_30.create(|dst| {
                                    view::Components::<3>::load(g)
                                        .add(view::Components::<3>::load(tmp_29.create(|dst| {
                                            ffi::star(dst, up, 0.1_f32);
                                        })))
                                        .store(dst);
                                }),
                                tmp_32.create(|dst| {
                                    view::Components::<3>::load(g)
                                        .add(view::Components::<3>::load(tmp_31.create(|dst| {
                                            ffi::star(dst, up, 1.8_f32);
                                        })))
                                        .store(dst);
                                }),
                            ) != NULL
                        } {
                            break 'body_3;
                        }
                        if !ffi::spawn_footing(world, g, competitive)
                            || ffi::online_ground_hazard(this, g, context)
                        {
                            break 'body_3;
                        }
                        {
                            let tmp_33 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_33.create(|dst| {
                                (view::Components::<3>([
                                    *g.wrapping_add(0).cast::<f32>(),
                                    (*g.wrapping_add(4).cast::<f32>() + above),
                                    *g.wrapping_add(8).cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(spot);
                        }
                        return true;
                    }
                }
                view::advance_cursor(begin1_2, 12);
            }
        }
        false
    }
}

// Online::SafeSpotNear
pub(crate) unsafe extern "C" fn online_safe_spot_near(
    this: Ptr,
    base: Ptr,
    facing: Ptr,
    index: i32,
) -> crate::view::Components<3> {
    unsafe {
        let spot_storage = std::pin::pin!(Storage::<12>::new(None));
        let spot = spot_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        crate::view::Components::<3>::load(
            if ffi::online_find_safe_spot_2(this, base, facing, index, spot) {
                spot
            } else {
                base
            },
        )
    }
}

// Online::TrackSafeGround

// Every quarter second: where each player's character stands safely
pub(crate) unsafe extern "C" fn online_track_safe_ground(this: Ptr, sg: Ptr) {
    unsafe {
        if ((sg == NULL) || (*sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() == NULL))
            || ((ffi::online_clock_ms() - *this.add(ONLINE_LAST_SAFE_GROUND_MS).cast::<f64>())
                < 250.0f64)
        {
            return;
        }
        *this.add(ONLINE_LAST_SAFE_GROUND_MS).cast::<f64>() = ffi::online_clock_ms();
        if ffi::std_different_13(
            this.add(ONLINE_LAST_SAFE_LEVEL),
            this.add(ONLINE_LEVEL_NAME),
        ) {
            ffi::basic_string_assign_2(
                this.add(ONLINE_LAST_SAFE_LEVEL),
                this.add(ONLINE_LEVEL_NAME),
            );
            ffi::unordered_map_clear_6(this.add(ONLINE_LAST_SAFE_GROUND));
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_player_avatar_i_ds(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let mut id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        let o: Ptr = ffi::scene_graph_get_object_from_id(sg, id);
                        if (o == NULL)
                            || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let mo: Ptr = o;
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ffi::movement_object_as_get_int_var(
                                mo,
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                                }),
                            ) != 0i32)
                                || !(ffi::movement_object_as_get_bool_var(
                                    mo,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"on_ground"));
                                    }),
                                )))
                                || ffi::movement_object_as_get_bool_var(
                                    mo,
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"dialogue_control"));
                                    }),
                                )
                        } {
                            break 'body_1;
                        }
                        let g_storage = std::pin::pin!(Storage::<12>::new(None));
                        let g = g_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            (ffi::bullet_world_check_ray_collision_3(
                                *sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                                mo.add(MOVEMENT_OBJECT_POSITION),
                                tmp_6.create(|dst| {
                                    view::Components::<3>::load(mo.add(MOVEMENT_OBJECT_POSITION))
                                        .sub(view::Components::<3>::load(tmp_5.create(|dst| {
                                            (view::Components::<3>([0.0f32, 1.5f32, 0.0f32]))
                                                .store(dst);
                                        })))
                                        .store(dst);
                                }),
                                g,
                            ) != NULL)
                                && !(ffi::online_ground_hazard(this, g, ffi::object_get_id(mo)))
                        } {
                            view::Components::<3>::load(mo.add(MOVEMENT_OBJECT_POSITION)).store(
                                ffi::unordered_map_at_11(
                                    this.add(ONLINE_LAST_SAFE_GROUND),
                                    (&raw mut id).cast::<u8>(),
                                ),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
    }
}

// SpotBeside

// A spot for player number `index` beside the character `anchor_id` (where it
// is, else where it last stood safely), and the way it faces
pub(crate) unsafe extern "C" fn spot_beside(
    online: Ptr,
    sg: Ptr,
    mut anchor_id: i32,
    index: i32,
    spot: Ptr,
    facing: Ptr,
) -> bool {
    unsafe {
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, anchor_id)
        } else {
            NULL
        };
        if (o == NULL) || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32)) {
            return false;
        }
        let anchor: Ptr = o;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::movement_object_get_facing(anchor).store(dst);
            }))
            .store(facing);
        }
        if ffi::online_find_safe_spot(
            online,
            anchor.add(MOVEMENT_OBJECT_POSITION),
            facing,
            index,
            spot,
            anchor_id,
        ) {
            return true;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find_10(
                dst,
                online.add(ONLINE_LAST_SAFE_GROUND),
                (&raw mut anchor_id).cast::<u8>(),
            );
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_11(
                it,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_11(dst, online.add(ONLINE_LAST_SAFE_GROUND));
                }),
            ) && ffi::online_find_safe_spot(
                online,
                ffi::node_iterator_get_7(it).add(PAIR_SECOND_25),
                facing,
                index,
                spot,
                anchor_id,
            )
        }
    }
}

// Online::HostAvatarID
pub(crate) unsafe extern "C" fn online_host_avatar_id(this: Ptr) -> i32 {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            return 1i32.wrapping_neg();
        }
        // Logical IDs survive host migration; the server's transport peer remains
        // 255. Prefer its decision host, then any surviving seat on that couch.
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            it_storage.create(|dst| {
                ffi::unordered_map_find_3(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    tmp.put(ffi::online_lobby_host_player_id(this)),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            (ffi::std_detail_different_3(
                it,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_3(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) && ((*ffi::node_iterator_get_2(it)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_PEER_ID)
                .cast::<u8>() as i32)
                == 255i32))
                && (*ffi::node_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .add(PLAYER_STATE_OBJECT_ID)
                    .cast::<i32>()
                    >= 0i32)
        } {
            return *ffi::node_iterator_get_2(it)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_OBJECT_ID)
                .cast::<i32>();
        }
        let mut first: Ptr = NULL;
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let state: Ptr = entry.add(PAIR_SECOND_2);
                        if ((!(*state.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && ((*state.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32) == 255i32))
                            && (*state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() >= 0i32))
                            && ((first == NULL)
                                || (*state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                                    < *first.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()))
                        {
                            first = state;
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        if first != NULL {
            *first.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
        } else {
            1i32.wrapping_neg()
        }
    }
}

// Online::GuestIndex
pub(crate) unsafe extern "C" fn online_guest_index(this: Ptr, id: i32) -> i32 {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            return 0i32;
        }
        let host: i32 = ffi::online_host_avatar_id(this);
        let guests_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_20)));
        let guests = guests_storage.create(|dst| {
            ffi::init_vector_25(dst);
        });
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if (*it
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>()
                            >= 0i32)
                            && (*it
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                != host)
                        {
                            ffi::vector_push_back_20(guests, it.add(PAIR_FIRST_2));
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_4(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(guests).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(guests).last);
                }),
            );
        }
        {
            let mut k: u64 = 0i32 as u64;
            while k < view::elements::<4>(guests).len() {
                {
                    if *((ffi::unordered_map_at_12(
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                        view::elements::<4>(guests).get(k),
                    ))
                    .add(PLAYER_STATE_OBJECT_ID))
                    .cast::<i32>()
                        == id
                    {
                        return (k as i32).wrapping_add(1i32);
                    }
                }
                k = k.wrapping_add(1u64);
            }
        }
        0i32
    }
}

// Online::SendAvatarCharacter
pub(crate) unsafe extern "C" fn online_send_avatar_character(this: Ptr, character: i32, path: Ptr) {
    unsafe {
        if ffi::online_is_active(this) && *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_10(
                    this,
                    ffi::online_get_original_id(this, character),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                );
            }
        }
    }
}

// Online::ReceiveAvatarCharacter
pub(crate) unsafe extern "C" fn online_receive_avatar_character(
    this: Ptr,
    mut character: i32,
    path: Ptr,
    from: u8,
) {
    unsafe {
        // At once, before the colours sent after it (they are the new character's channels)
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let id: i32 = ffi::online_get_object_id(this, character);
        if !ffi::online_utility_is_safe_character_path(path)
            || !ffi::online_peer_may_change(this, from, id)
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 4323)
                    .bytes(b"Overgrowth Online: a character change from peer ")
                    .number((from as i32) as i32)
                    .bytes(b" refused")
                    .newline();
            }
            return;
        }
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        if ((o != NULL) && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)))
            && !ffi::online_is_local_avatar(this, id)
        {
            ffi::movement_object_apply_network_character(o, path);
        }
        if ffi::online_is_hosting(this) {
            {
                let tmp_3 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
                ffi::vector_push_back_24(
                    this.add(ONLINE_PENDING_AVATAR_CHARACTERS),
                    tmp_3.create(|dst| {
                        ffi::std_make_pair_4(dst, (&raw mut character).cast::<u8>(), path);
                    }),
                );
            }
        }
    }
}

// Online::ApplyOwnCharacter
pub(crate) unsafe extern "C" fn online_apply_own_character(this: Ptr, sg: Ptr) {
    unsafe {
        ffi::online_apply_lobby_appearances(this, sg);
    }
}

// Online::PlayerAvatarIDs
pub(crate) unsafe extern "C" fn online_player_avatar_i_ds(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ids = ids_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() >= 0i32 {
                            ffi::vector_push_back_10(ids, player.add(PLAYER_STATE_OBJECT_ID));
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::init_vector_22(output, ids);
        output
    }
}

// AvatarUp
pub(crate) unsafe extern "C" fn avatar_up(sg: Ptr, id: i32) -> bool {
    unsafe {
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((o != NULL) && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)))
                && (ffi::movement_object_as_get_int_var(
                    o,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                    }),
                ) == 0i32)
        }
    }
}

// Online::CoopRosterSize
pub(crate) unsafe extern "C" fn online_coop_roster_size(this: Ptr) -> i32 {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let mut count: i32 = 0i32;
        if !sg.is_null() && !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2);
                });
                while ffi::std_detail_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            let object: Ptr = ffi::scene_graph_get_object_from_id(
                                sg,
                                *entry
                                    .add(PAIR_SECOND_2)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            );
                            if !object.is_null()
                                && ((ffi::object_get_type(object) as i32)
                                    == (MOVEMENT_OBJECT as i32))
                            {
                                count = count.wrapping_add(1i32);
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        count
    }
}

// Online::CanCoopCheckpointRestart
pub(crate) unsafe extern "C" fn online_can_coop_checkpoint_restart(
    this: Ptr,
    peer: u8,
    avatar: i32,
) -> bool {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if ((((!ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null())
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || sg.is_null())
            || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
            || !ffi::online_coop_campaign(this)
        {
            return false;
        }
        let mut requester: bool = false;
        let mut main_human: bool = false;
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let player: Ptr = entry.add(PAIR_SECOND_2);
                        if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            break 'body_1;
                        }
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            sg,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let up: bool =
                            ffi::avatar_up(sg, *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>());
                        if ((!up && *player.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                            && ((*player.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                == (peer as i32)))
                            && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() == avatar)
                        {
                            requester = true;
                        }
                        if ffi::online_campaign_player_on_main_team(
                            this,
                            *entry.add(PAIR_FIRST_2).cast::<u32>(),
                        ) {
                            main_human = true;
                            if up {
                                return false;
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        requester && main_human
    }
}

// Online::RequestCoopCheckpointRestart
pub(crate) unsafe extern "C" fn online_request_coop_checkpoint_restart(
    this: Ptr,
    mut avatar: i32,
) -> bool {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if ((!ffi::online_is_active(this)
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || sg.is_null())
            || !ffi::online_coop_campaign(this)
        {
            return false;
        }
        let mut mine: bool = false;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if (*player.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            || !(*player.add(PLAYER_STATE_CONNECTED).cast::<bool>()))
                            || ((avatar >= 0i32)
                                && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() != avatar))
                        {
                            break 'body_1;
                        }
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            sg,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if (!object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32)))
                            && !(ffi::avatar_up(
                                sg,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            ))
                        {
                            avatar = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                            mine = true;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        if !mine {
            return false;
        }
        if ffi::online_is_client(this) {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::online_send_level_request(
                    this,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"ohr coop_checkpoint_restart #"),
                            tmp_2.create(|dst| {
                                ffi::std_to_string(dst, avatar);
                            }),
                        );
                    }),
                );
            }
        }
        if !(ffi::online_can_coop_checkpoint_restart(this, ffi::online_local_peer_id(this), avatar))
        {
            return false;
        }
        *this.add(ONLINE_COOP_RESTART_PEER).cast::<u8>() = ffi::online_local_peer_id(this);
        *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = avatar;
        true
    }
}

// Online::AllowScriptReset
pub(crate) unsafe extern "C" fn online_allow_script_reset(this: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_active(this) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()) {
            return true;
        }
        if !ffi::online_is_hosting(this) {
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4410)
                    .bytes(b"Overgrowth Online: a client does not reset the level, the host does")
                    .newline();
            }
            return false;
        }
        // The host's death prompt: not while someone else is still fighting
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let mine_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let mine = mine_storage.create(|dst| {
            ffi::online_get_local_avatar_i_ds(dst, this);
        });
        if !(view::elements::<4>(mine).is_empty())
            && ffi::avatar_up(
                sg,
                *(view::elements::<4>(mine).get(0i32 as u64)).cast::<i32>(),
            )
        {
            return true;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp_2.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if ((!(*player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && ffi::online_campaign_character_on_main_team(
                                this,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            ))
                            && (view::elements::<4>(mine).is_empty()
                                || (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                    != *(view::elements::<4>(mine).get(0i32 as u64))
                                        .cast::<i32>())))
                            && ffi::avatar_up(sg, *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>())
                        {
                            {
                                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4422)
                                    .bytes(b"Overgrowth Online: reset held, player character ")
                                    .number(
                                        (player.add(PLAYER_STATE_OBJECT_ID)).cast::<i32>().read(),
                                    )
                                    .bytes(b" is still up")
                                    .newline();
                            }
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        true
    }
}

// Online::CoopCampaign
pub(crate) unsafe extern "C" fn online_coop_campaign(this: Ptr) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_different_13(
                this.add(ONLINE_COOP_CAMPAIGN_FOR),
                tmp_2.create(|dst| {
                    ffi::std_add_4(
                        dst,
                        tmp.create(|dst| {
                            ffi::std_add_6(dst, this.add(ONLINE_LEVEL_NAME), c_text(c"|"));
                        }),
                        this.add(ONLINE_CAMPAIGN_ID),
                    );
                }),
            )
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_COOP_CAMPAIGN_FOR),
                    tmp_4.create(|dst| {
                        ffi::std_add_4(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add_6(dst, this.add(ONLINE_LEVEL_NAME), c_text(c"|"));
                            }),
                            this.add(ONLINE_CAMPAIGN_ID),
                        );
                    }),
                );
            }
            *this.add(ONLINE_COOP_CAMPAIGN).cast::<bool>() = false;
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_22)));
                let range2: Ptr = tmp_5.create(|dst| {
                    ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let mod_value: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            if !ffi::mod_instance_is_active(mod_value) {
                                break 'body_1;
                            }
                            {
                                let range3: Ptr = mod_value.add(MOD_INSTANCE_CAMPAIGNS);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<1168>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<1168>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let c: Ptr = view::cursor(begin3);
                                        {
                                            if {
                                                let tmp_6 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !(view::characters(this.add(ONLINE_CAMPAIGN_ID))
                                                    .is_empty())
                                                    && ffi::std_equal_4(
                                                        this.add(ONLINE_CAMPAIGN_ID),
                                                        tmp_6.create(|dst| {
                                                            ffi::fixed_string_str(
                                                                dst,
                                                                c.add(CAMPAIGN_ID),
                                                            );
                                                        }),
                                                    )
                                            } {
                                                // (and Drika's Story and Therium-2: therium_campaign.as)
                                                {
                                                    let tmp_7 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    *this
                                                        .add(ONLINE_COOP_CAMPAIGN)
                                                        .cast::<bool>() = ((ffi::basic_string_find(
                                                        tmp_7.create(|dst| {
                                                            ffi::fixed_string_str_2(
                                                                dst,
                                                                c.add(CAMPAIGN_MAIN_SCRIPT),
                                                            );
                                                        }),
                                                        c_text(c"linear_campaign"),
                                                    )
                                                        != u64::MAX)
                                                        || ffi::std_equal(
                                                            this.add(ONLINE_CAMPAIGN_ID),
                                                            c_text(c"com-wolfire-drika"),
                                                        ))
                                                        || ffi::std_equal(
                                                            this.add(ONLINE_CAMPAIGN_ID),
                                                            c_text(c"com-wolfire-timbles-therium"),
                                                        );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 1168);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4445)
                    .bytes(b"Overgrowth Online: ")
                    .text(this.add(ONLINE_LEVEL_NAME))
                    .bytes(b" (campaign \x22")
                    .text(this.add(ONLINE_CAMPAIGN_ID))
                    .bytes(b"\x22): co-op story rules ")
                    .c_string(if *this.add(ONLINE_COOP_CAMPAIGN).cast::<bool>() {
                        c_text(c"on")
                    } else {
                        c_text(c"off")
                    })
                    .newline();
            }
        }
        *this.add(ONLINE_COOP_CAMPAIGN).cast::<bool>()
    }
}

// Online::CoopUpdate
pub(crate) unsafe extern "C" fn online_coop_update(this: Ptr, sg: Ptr) {
    unsafe {
        if *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() {
            ffi::online_coop_campaign(this);
        }
        ffi::online_track_safe_ground(this, sg);
        ffi::online_coop_cutscene_update(this, sg);
        ffi::online_coop_reset_regroup(this, sg);
        // Revives: a client's own character, as the host asked
        // (one a teammate still drags comes back first: wait for it, a while)
        let now_ms: f64 = ffi::online_clock_ms();
        let waiting_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_23)));
        let waiting = waiting_storage.create(|dst| {
            ffi::init_vector_29(dst);
        });
        {
            let range1: Ptr = this.add(ONLINE_PENDING_REVIVES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let r: Ptr = view::cursor(begin1);
                    {
                        let o: Ptr = if sg != NULL {
                            ffi::scene_graph_get_object_from_id(
                                sg,
                                *r.add(PENDING_REVIVE_ID).cast::<i32>(),
                            )
                        } else {
                            NULL
                        };
                        if (o == NULL)
                            || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        if *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>()
                            && ffi::online_own_player_character(
                                this,
                                *r.add(PENDING_REVIVE_ID).cast::<i32>(),
                            )
                        {
                            ffi::vector_push_back_25(waiting, r);
                        } else {
                            if ffi::online_is_local_avatar(
                                this,
                                *r.add(PENDING_REVIVE_ID).cast::<i32>(),
                            ) {
                                let mo: Ptr = o;
                                ffi::movement_object_set_network_proxy(mo, false);
                                if ((now_ms
                                    - *mo.add(MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS).cast::<f64>())
                                    < 350.0f64)
                                    && ((now_ms - *r.add(PENDING_REVIVE_QUEUED_MS).cast::<f64>())
                                        < 5000.0f64)
                                {
                                    // Just home from a teammate's drag: its own script lays the body
                                    // down first (its ragdoll was the stream's). Stood up at once, its
                                    // ragdoll stayed where the body lay and pulled it back there (out
                                    // of the world: dead again)
                                    ffi::vector_push_back_25(waiting, r);
                                    break 'body_1;
                                }
                                if (*r.add(PENDING_REVIVE_COURSE_ANCHOR).cast::<i32>() >= 0i32)
                                    && !(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
                                {
                                    {
                                        let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::level_message(
                                            *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                            tmp_5.create(|dst| {
                                                ffi::std_add_3(
                                                    dst,
                                                    tmp_3.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            tmp_2.create(|dst| {
                                                                ffi::std_add(
                                                                    dst,
                                                                    c_text(c"coop_course_rebase "),
                                                                    tmp.create(|dst| {
                                                                        ffi::std_to_string(
                                                                            dst,
                                                                            *r.add(
                                                                                PENDING_REVIVE_ID,
                                                                            )
                                                                            .cast::<i32>(),
                                                                        );
                                                                    }),
                                                                );
                                                            }),
                                                            c_text(c" "),
                                                        );
                                                    }),
                                                    tmp_4.create(|dst| {
                                                        ffi::std_to_string(
                                                            dst,
                                                            *r.add(PENDING_REVIVE_COURSE_ANCHOR)
                                                                .cast::<i32>(),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                }
                                ffi::online_revive_avatar(
                                    this,
                                    mo,
                                    r.add(PENDING_REVIVE_POS),
                                    r.add(PENDING_REVIVE_FACING),
                                );
                                if {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    (*r.add(PENDING_REVIVE_VITALS)
                                        .add(SAVED_VITALS_KNOCKED_OUT)
                                        .cast::<i32>()
                                        >= 0i32)
                                        && ffi::movement_object_as_has_var(
                                            mo,
                                            tmp_6.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"knocked_out"),
                                                );
                                            }),
                                        )
                                } {
                                    if {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        (*r.add(PENDING_REVIVE_VITALS)
                                            .add(SAVED_VITALS_KNOCKED_OUT)
                                            .cast::<i32>()
                                            != 0i32)
                                            && ffi::movement_object_has_function(
                                                mo,
                                                tmp_7.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        c_text(c"void Ragdoll(RagdollType)"),
                                                    );
                                                }),
                                            )
                                    } {
                                        {
                                            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::movement_object_execute(
                                                mo,
                                                tmp_8.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        c_text(c"Ragdoll(_RGDL_LIMP);"),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                    {
                                        let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_int_var(
                                            mo,
                                            tmp_9.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"knocked_out"),
                                                );
                                            }),
                                            *r.add(PENDING_REVIVE_VITALS)
                                                .add(SAVED_VITALS_KNOCKED_OUT)
                                                .cast::<i32>(),
                                        );
                                    }
                                    {
                                        let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_float_var(
                                            mo,
                                            tmp_10.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"temp_health"),
                                                );
                                            }),
                                            *r.add(PENDING_REVIVE_VITALS)
                                                .add(SAVED_VITALS_TEMP_HEALTH)
                                                .cast::<f32>(),
                                        );
                                    }
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_float_var(
                                            mo,
                                            tmp_11.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"blood_health"),
                                                );
                                            }),
                                            *r.add(PENDING_REVIVE_VITALS)
                                                .add(SAVED_VITALS_BLOOD_HEALTH)
                                                .cast::<f32>(),
                                        );
                                    }
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_as_set_float_var(
                                            mo,
                                            tmp_12.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"permanent_health"),
                                                );
                                            }),
                                            *r.add(PENDING_REVIVE_VITALS)
                                                .add(SAVED_VITALS_PERMANENT_HEALTH)
                                                .cast::<f32>(),
                                        );
                                    }
                                }
                            } else {
                                if ffi::online_own_player_character(
                                    this,
                                    *r.add(PENDING_REVIVE_ID).cast::<i32>(),
                                ) && ((now_ms - *r.add(PENDING_REVIVE_QUEUED_MS).cast::<f64>())
                                    < 5000.0f64)
                                {
                                    ffi::vector_push_back_25(waiting, r);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
        ffi::vector_swap_3(this.add(ONLINE_PENDING_REVIVES), waiting);
        ffi::online_coop_zone_respawn(this, sg);
        if ((!ffi::online_is_hosting(this)
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || (sg == NULL))
            || (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL)
        {
            *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0f64;
            return;
        }
        if *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() >= 0i32 {
            let avatar: i32 = *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>();
            *this.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>() = 1i32.wrapping_neg();
            if ffi::online_can_coop_checkpoint_restart(
                this,
                *this.add(ONLINE_COOP_RESTART_PEER).cast::<u8>(),
                avatar,
            ) {
                *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0f64;
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4507)
                        .bytes(b"Overgrowth Online: down human ")
                        .number((avatar) as i32)
                        .bytes(b" requested a checkpoint restart")
                        .newline();
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_14.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"reset"));
                        }),
                    );
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_15.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"skip_dialogue"));
                        }),
                    );
                }
                return;
            }
        }
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let players = players_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1_2: Ptr = tmp_16.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let player: Ptr = view::cursor(begin1_2);
                    {
                        if (!(*player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() >= 0i32))
                            && ffi::online_campaign_character_on_main_team(
                                this,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            )
                        {
                            ffi::vector_push_back_10(players, player.add(PLAYER_STATE_OBJECT_ID));
                        }
                    }
                }
                view::advance_cursor(begin1_2, 72);
            }
        }
        // Every human down for 5 s in a story level: restart the checkpoint. AI cannot
        // revive humans and must not trap them watching a surviving escort bot.
        if ((ffi::online_coop_roster_size(this) < 2i32) || view::elements::<4>(players).is_empty())
            || !ffi::online_coop_campaign(this)
        {
            *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0f64;
            return;
        }
        {
            let range1_3: Ptr = players;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let id: i32 = *view::cursor(begin1_3).cast::<i32>();
                    {
                        if ffi::avatar_up(sg, id) {
                            *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0f64;
                            return;
                        }
                    }
                }
                view::advance_cursor(begin1_3, 4);
            }
        }
        if *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() < 0.0f64 {
            *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = ffi::online_clock_ms();
        } else {
            if (ffi::online_clock_ms() - *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>())
                > 5000.0f64
            {
                *this.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>() = -1.0f64;
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4534)
                        .bytes(b"Overgrowth Online: all human teammates are down; restarting the checkpoint")
                        .newline();
                }
                {
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_18.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"reset"));
                        }),
                    );
                }
                {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_19.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"skip_dialogue"));
                        }),
                    );
                }
            }
        }
    }
}

// Online::CoopCheckpoint

// Host, from the level's "coop_checkpoint" message (Level::Message): everyone
// who is down gets up beside the one who reached the checkpoint (else the
// host, else another human up), on safe ground. Surviving AI cannot rescue a
// human-team wipe; downed bots are revived beside the same human anchors.
pub(crate) unsafe extern "C" fn online_coop_checkpoint(this: Ptr, mut by: i32) {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if (!ffi::online_is_hosting(this) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || (sg == NULL)
        {
            return;
        }
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let players = players_storage.create(|dst| {
            ffi::online_player_avatar_i_ds(dst, this);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            tmp_8.create(|dst| {
                ffi::vector_erase(
                    dst,
                    players,
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove_if_3(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(players).first);
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(players).last);
                                    }),
                                    tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<Ptr>() = this;
                                        };
                                    }),
                                );
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(players).last);
                            }),
                        );
                    }),
                );
            });
        }
        let humans_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_3)));
        let humans = humans_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp_9.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if !(*player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && ffi::online_campaign_character_on_main_team(
                                this,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            )
                        {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_10.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        humans,
                                        player.add(PLAYER_STATE_OBJECT_ID),
                                    );
                                });
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        let anchors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let anchors = anchors_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        if (ffi::set_count_2(humans, (&raw mut by).cast::<u8>()) != 0u64) && ffi::avatar_up(sg, by)
        {
            ffi::vector_push_back_10(anchors, (&raw mut by).cast::<u8>());
        }
        let mine_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let mine = mine_storage.create(|dst| {
            ffi::online_get_local_avatar_i_ds(dst, this);
        });
        if (!(view::elements::<4>(mine).is_empty())
            && ffi::online_campaign_character_on_main_team(
                this,
                *(view::elements::<4>(mine).get(0i32 as u64)).cast::<i32>(),
            ))
            && ffi::avatar_up(
                sg,
                *(view::elements::<4>(mine).get(0i32 as u64)).cast::<i32>(),
            )
        {
            ffi::vector_push_back_10(anchors, view::elements::<4>(mine).get(0i32 as u64));
        }
        {
            let range1_2: Ptr = players;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let mut id: i32 = *view::cursor(begin1_2).cast::<i32>();
                    {
                        if (ffi::set_count_2(humans, (&raw mut id).cast::<u8>()) != 0u64)
                            && ffi::avatar_up(sg, id)
                        {
                            ffi::vector_push_back_10(anchors, (&raw mut id).cast::<u8>());
                        }
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
        let mut k: i32 = 0i32;
        {
            let range1_3: Ptr = players;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                'body_3: {
                    let id_2: i32 = *view::cursor(begin1_3).cast::<i32>();
                    {
                        let o: Ptr = ffi::scene_graph_get_object_from_id(sg, id_2);
                        if ((view::elements::<4>(anchors).is_empty() || (o == NULL))
                            || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32)))
                            || ffi::avatar_up(sg, id_2)
                        {
                            break 'body_3;
                        }
                        k = k.wrapping_add(1i32);
                        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let pos = pos_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let facing_storage = std::pin::pin!(Storage::<12>::new(None));
                        let facing = facing_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let mut beside: i32 = 1i32.wrapping_neg();
                        {
                            let range2: Ptr = anchors;
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2).last);
                            });
                            'cycle_4: while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let a: i32 = *view::cursor(begin2).cast::<i32>();
                                    {
                                        if ffi::spot_beside(this, sg, a, k, pos, facing) {
                                            beside = a;
                                            break 'cycle_4;
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 4);
                            }
                        }
                        if beside < 0i32 {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 4582)
                                    .bytes(b"Overgrowth Online: checkpoint, no safe ground for player character ")
                                    .number((id_2) as i32)
                                    .bytes(b" (stays down)")
                                    .newline();
                            }
                            break 'body_3;
                        }
                        {
                            crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4585)
                                .bytes(b"Overgrowth Online: checkpoint, player character ")
                                .number((id_2) as i32)
                                .bytes(b" back up beside ")
                                .number((beside) as i32)
                                .newline();
                        }
                        if !(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null() {
                            {
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::level_message(
                                    *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    tmp_17.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_15.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_14.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            c_text(c"coop_course_rebase "),
                                                            tmp_13.create(|dst| {
                                                                ffi::std_to_string(dst, id_2);
                                                            }),
                                                        );
                                                    }),
                                                    c_text(c" "),
                                                );
                                            }),
                                            tmp_16.create(|dst| {
                                                ffi::std_to_string(dst, beside);
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                        if ffi::online_is_local_avatar(this, id_2) {
                            ffi::online_revive_avatar(this, o, pos, facing);
                        } else {
                            {
                                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_send_9(
                                    this,
                                     tmp_37.create(|dst|{
                                        ffi::std_add_3(
                                            dst,
                                             tmp_35.create(|dst|{
                                                ffi::std_add_2(
                                                    dst,
                                                     tmp_34.create(|dst|{
                                                        ffi::std_add_3(
                                                            dst,
                                                             tmp_32.create(|dst|{
                                                                ffi::std_add_2(
                                                                    dst,
                                                                     tmp_31.create(|dst|{
                                                                        ffi::std_add_3(
                                                                            dst,
                                                                             tmp_29.create(|dst|{
                                                                                ffi::std_add_2(
                                                                                    dst,
                                                                                     tmp_28.create(|dst|{
                                                                                        ffi::std_add_3(
                                                                                            dst,
                                                                                             tmp_26.create(|dst|{
                                                                                                ffi::std_add_2(
                                                                                                    dst,
                                                                                                     tmp_25.create(|dst|{
                                                                                                        ffi::std_add_3(
                                                                                                            dst,
                                                                                                             tmp_23.create(|dst|{
                                                                                                                ffi::std_add_2(
                                                                                                                    dst,
                                                                                                                     tmp_22.create(|dst|{
                                                                                                                        ffi::std_add_3(
                                                                                                                            dst,
                                                                                                                             tmp_20.create(|dst|{
                                                                                                                                ffi::std_add_2(
                                                                                                                                    dst,
                                                                                                                                     tmp_19.create(|dst|{
                                                                                                                                        ffi::std_add(
                                                                                                                                            dst,
                                                                                                                                             c_text(c"ohg revive "),
                                                                                                                                             tmp_18.create(|dst|{
                                                                                                                                                ffi::std_to_string(dst, ffi::online_get_original_id(this, id_2));
                                                                                                                                            })
                                                                                                                                        );
                                                                                                                                    }),
                                                                                                                                     c_text(c" ")
                                                                                                                                );
                                                                                                                            }),
                                                                                                                             tmp_21.create(|dst|{
                                                                                                                                ffi::std_to_string_3(dst, *pos.wrapping_add(0).cast::<f32>());
                                                                                                                            })
                                                                                                                        );
                                                                                                                    }),
                                                                                                                     c_text(c" ")
                                                                                                                );
                                                                                                            }),
                                                                                                             tmp_24.create(|dst|{
                                                                                                                ffi::std_to_string_3(dst, *pos.wrapping_add(4).cast::<f32>());
                                                                                                            })
                                                                                                        );
                                                                                                    }),
                                                                                                     c_text(c" ")
                                                                                                );
                                                                                            }),
                                                                                             tmp_27.create(|dst|{
                                                                                                ffi::std_to_string_3(dst, *pos.wrapping_add(8).cast::<f32>());
                                                                                            })
                                                                                        );
                                                                                    }),
                                                                                     c_text(c" ")
                                                                                );
                                                                            }),
                                                                             tmp_30.create(|dst|{
                                                                                ffi::std_to_string_3(dst, *facing.wrapping_add(0).cast::<f32>());
                                                                            })
                                                                        );
                                                                    }),
                                                                     c_text(c" ")
                                                                );
                                                            }),
                                                             tmp_33.create(|dst|{
                                                                ffi::std_to_string_3(dst, *facing.wrapping_add(8).cast::<f32>());
                                                            })
                                                        );
                                                    }),
                                                     c_text(c" ")
                                                );
                                            }),
                                             tmp_36.create(|dst|{
                                                ffi::std_to_string(dst, ffi::online_get_original_id(this, beside));
                                            })
                                        );
                                    })
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_3, 4);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn online_coop_checkpoint_callback(environment: Ptr, id: i32) -> bool {
    unsafe {
        let this = *environment.add(0).cast::<Ptr>();
        !ffi::online_campaign_character_on_main_team(this, id)
    }
}

// Online::CoopZoneRespawn
pub(crate) unsafe extern "C" fn online_coop_zone_respawn(this: Ptr, sg: Ptr) {
    unsafe {
        let k_respawn_ms: f64 = 4000.0f64;
        static ONCE_LOST_SINCE: OnceValue<48> = OnceValue::new(Some(ffi::drop_map_4));
        let lost_since = ONCE_LOST_SINCE.get(|dst| {
            ffi::init_map_4(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            ((((sg == NULL) || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
                || *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
                || (view::elements::<4>(tmp.create(|dst| {
                    ffi::online_player_avatar_i_ds(dst, this);
                }))
                .len()
                    < (2i32 as u64)))
                || !ffi::online_coop_campaign(this)
        } {
            ffi::map_clear_11(lost_since);
            return;
        }
        let mut now: f64 = ffi::online_clock_ms();
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp_2.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let mut me: i32 = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        if !ffi::online_campaign_character_on_main_team(this, me) {
                            ffi::map_erase_6(lost_since, (&raw mut me).cast::<u8>());
                            break 'body_1;
                        }
                        let object: Ptr = if ffi::online_is_local_avatar(this, me) {
                            ffi::scene_graph_get_object_from_id(sg, me)
                        } else {
                            NULL
                        };
                        let mo: Ptr = if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            object
                        } else {
                            NULL
                        };
                        let lost: bool = {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((((!mo.is_null()
                                && ffi::movement_object_network_vitals_supported(mo))
                                && ffi::movement_object_as_has_var(
                                    mo,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"zone_killed"));
                                    }),
                                ))
                                && ffi::movement_object_as_has_var(
                                    mo,
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"fall_death"));
                                    }),
                                ))
                                && (ffi::movement_object_as_get_int_var(
                                    mo,
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                                    }),
                                ) != 0i32))
                                && (((ffi::movement_object_as_get_int_var(
                                    mo,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"zone_killed"));
                                    }),
                                ) != 0i32)
                                    || ffi::movement_object_as_get_bool_var(
                                        mo,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"fall_death"));
                                        }),
                                    ))
                                    || (*(mo
                                        .add(MOVEMENT_OBJECT_POSITION)
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        < -90.0f32))
                        };
                        if !lost {
                            ffi::map_erase_6(lost_since, (&raw mut me).cast::<u8>());
                            break 'body_1;
                        }
                        let timer_storage = std::pin::pin!(Storage::<8>::new(None));
                        let timer = {
                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                            timer_storage.create(|dst| {
                                copy_bytes(
                                    (tmp_8.create(|dst| {
                                        ffi::map_emplace(
                                            dst,
                                            lost_since,
                                            (&raw mut me).cast::<u8>(),
                                            (&raw mut now).cast::<u8>(),
                                        );
                                    }))
                                    .add(PAIR_FIRST_17),
                                    dst,
                                    8,
                                );
                            })
                        };
                        if (now
                            - *ffi::rb_tree_iterator_get_9(timer)
                                .add(PAIR_SECOND_21)
                                .cast::<f64>())
                            < k_respawn_ms
                        {
                            break 'body_1;
                        }
                        let anchors_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_24)));
                        let anchors = anchors_storage.create(|dst| {
                            ffi::init_vector_30(dst);
                        });
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                            let range2: Ptr = tmp_9.create(|dst| {
                                ffi::online_get_player_states(dst, this);
                            });
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<72>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let teammate: Ptr = view::cursor(begin2);
                                    {
                                        let mut id: i32 =
                                            *teammate.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                                        if ((!(*teammate.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                            && (id != me))
                                            && ffi::online_campaign_player_on_main_team(
                                                this,
                                                *teammate.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                            ))
                                            && ffi::avatar_up(sg, id)
                                        {
                                            {
                                                let tmp_10 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                let tmp_11 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::vector_push_back_26(
                                                    anchors,
                                                     tmp_11.create(|dst|{
                                                        ffi::init_pair_2(
                                                            dst,
                                                             tmp_10.put(view::Components::<3>::load(
                                                                ffi::scene_graph_get_object_from_id(sg, id).add(MOVEMENT_OBJECT_POSITION)
                                                            ).sub(view::Components::<3>::load(mo.add(MOVEMENT_OBJECT_POSITION))).length_squared()),
                                                             (&raw mut id).cast::<u8>()
                                                        );
                                                    })
                                                );
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 72);
                            }
                        }
                        {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_sort_5(
                                tmp_12.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(anchors).first);
                                }),
                                tmp_13.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(anchors).last);
                                }),
                            );
                        }
                        let mut revived: bool = false;
                        {
                            let range2_2: Ptr = anchors;
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).last);
                            });
                            'cycle_3: while view::cursor(begin2_2) != view::cursor(end2_2) {
                                {
                                    let anchor: Ptr = view::cursor(begin2_2);
                                    {
                                        let position_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let position = position_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        let facing_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let facing = facing_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        if {
                                            ffi::spot_beside(
                                                this,
                                                sg,
                                                *anchor.add(PAIR_SECOND_26).cast::<i32>(),
                                                crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    ffi::online_guest_index(this, me),
                                                ),
                                                position,
                                                facing,
                                            )
                                        } {
                                            if !(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
                                            {
                                                {
                                                    let tmp_16 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_17 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_18 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_19 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_20 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::level_message(
                                                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                                         tmp_20.create(|dst|{
                                                            ffi::std_add_3(
                                                                dst,
                                                                 tmp_18.create(|dst|{
                                                                    ffi::std_add_2(
                                                                        dst,
                                                                         tmp_17.create(|dst|{
                                                                            ffi::std_add(
                                                                                dst,
                                                                                 c_text(c"coop_course_rebase "),
                                                                                 tmp_16.create(|dst|{ffi::std_to_string(dst, me);})
                                                                            );
                                                                        }),
                                                                         c_text(c" ")
                                                                    );
                                                                }),
                                                                 tmp_19.create(|dst|{
                                                                    ffi::std_to_string(dst, *anchor.add(PAIR_SECOND_26).cast::<i32>());
                                                                })
                                                            );
                                                        })
                                                    );
                                                }
                                            }
                                            ffi::online_revive_avatar(this, mo, position, facing);
                                            ffi::map_erase_6(
                                                lost_since,
                                                (&raw mut me).cast::<u8>(),
                                            );
                                            revived = true;
                                            break 'cycle_3;
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_2, 8);
                            }
                        }
                        if !revived {
                            *ffi::rb_tree_iterator_get_9(timer)
                                .add(PAIR_SECOND_21)
                                .cast::<f64>() = (now - k_respawn_ms) + 1000.0f64;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
    }
}

// Online::CoopCutsceneUpdate

// Every machine, every frame. The authored story actor keeps its scripted
// choreography. Extra humans, including later joins, wait outside that scene.
pub(crate) unsafe extern "C" fn online_coop_cutscene_update(this: Ptr, sg: Ptr) {
    unsafe {
        let cutscene: bool = ((sg != NULL) && (*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL))
            && (ffi::level_dialogue_camera_control(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                || (ffi::online_is_client(this) && ffi::online_remote_cutscene_active(this)));
        let main: i32 = ffi::online_campaign_main_avatar_id(this);
        // ChangeLevel clears the old objects/hidden IDs before the new scene can
        // reuse their IDs. Its saved state must never be applied to those objects.
        if !(*this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
            && view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).is_empty()
        {
            ffi::map_clear(this.add(ONLINE_COOP_CUTSCENE_PLAYERS));
        }
        if cutscene && (main >= 0i32) {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                let range2: Ptr = tmp.create(|dst| {
                    ffi::online_player_avatar_i_ds(dst, this);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let mut id: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            let o: Ptr = if id != main {
                                ffi::scene_graph_get_object_from_id(sg, id)
                            } else {
                                NULL
                            };
                            if (o == NULL)
                                || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32))
                            {
                                break 'body_1;
                            }
                            let actor: Ptr = o;
                            let saved_storage = std::pin::pin!(Storage::<8>::new(None));
                            let saved = saved_storage.create(|dst| {
                                ffi::map_find_11(
                                    dst,
                                    this.add(ONLINE_COOP_CUTSCENE_PLAYERS),
                                    (&raw mut id).cast::<u8>(),
                                );
                            });
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_11(
                                    saved,
                                    tmp_2.create(|dst| {
                                        ffi::map_end_17(
                                            dst,
                                            this.add(ONLINE_COOP_CUTSCENE_PLAYERS),
                                        );
                                    }),
                                )
                            } {
                                let state_storage = std::pin::pin!(Storage::<56>::new(Some(
                                    ffi::drop_cutscene_player_state
                                )));
                                let state = state_storage.create(|dst| {
                                    ffi::init_cutscene_player_state(dst);
                                });
                                *state.add(CUTSCENE_PLAYER_STATE_VISIBLE).cast::<bool>() =
                                    *actor.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>();
                                view::Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION))
                                    .store(state.add(CUTSCENE_PLAYER_STATE_POSITION));
                                if {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        actor,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"dialogue_control"),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        *state
                                            .add(CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL)
                                            .cast::<bool>() = ffi::movement_object_as_get_bool_var(
                                            actor,
                                            tmp_4.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"dialogue_control"),
                                                );
                                            }),
                                        );
                                    }
                                }
                                if {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        actor,
                                        tmp_5.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"coop_cutscene_hold"),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        *state.add(CUTSCENE_PLAYER_STATE_HOLD).cast::<bool>() =
                                            ffi::movement_object_as_get_bool_var(
                                                actor,
                                                tmp_6.create(|dst| {
                                                    ffi::init_basic_string_2(
                                                        dst,
                                                        c_text(c"coop_cutscene_hold"),
                                                    );
                                                }),
                                            );
                                    }
                                }
                                {
                                    let position: Ptr = ffi::as_context_get_var_ptr(
                                        ffi::unique_ptr_get_2(
                                            actor.add(MOVEMENT_OBJECT_AS_CONTEXT),
                                        ),
                                        c_text(c"dialogue_position"),
                                    );
                                    if !position.is_null() {
                                        view::Components::<3>::load(position).store(
                                            state.add(CUTSCENE_PLAYER_STATE_DIALOGUE_POSITION),
                                        );
                                    }
                                }
                                if {
                                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        actor,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"dialogue_rotation"),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        *state
                                            .add(CUTSCENE_PLAYER_STATE_DIALOGUE_ROTATION)
                                            .cast::<f32>() = ffi::movement_object_as_get_float_var(
                                            actor,
                                            tmp_8.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"dialogue_rotation"),
                                                );
                                            }),
                                        );
                                    }
                                }
                                if !ffi::movement_object_rigged_object(actor).is_null() {
                                    let bones: Ptr = ffi::movement_object_rigged_object(actor)
                                        .add(RIGGED_OBJECT_SKELETON)
                                        .add(SKELETON_PHYSICS_BONES);
                                    ffi::vector_resize_4(
                                        state.add(CUTSCENE_PLAYER_STATE_BONES),
                                        view::elements::<112>(bones).len(),
                                    );
                                    {
                                        let mut bone: u64 = 0i32 as u64;
                                        while bone < view::elements::<112>(bones).len() {
                                            {
                                                if !(*((view::elements::<112>(bones).get(bone))
                                                    .add(PHYSICS_BONE_BULLET_OBJECT))
                                                .cast::<Ptr>())
                                                .is_null()
                                                {
                                                    {
                                                        let tmp_9 = std::pin::pin!(
                                                            Storage::<64>::new(None)
                                                        );
                                                        ffi::mat4_assign(
                                                            view::elements::<64>(
                                                                state.add(
                                                                    CUTSCENE_PLAYER_STATE_BONES,
                                                                ),
                                                            )
                                                            .get(bone),
                                                            tmp_9.create(|dst| {
                                                                ffi::bullet_object_get_transform(
                                                                    dst,
                                                                    *((view::elements::<112>(
                                                                        bones,
                                                                    )
                                                                    .get(bone))
                                                                    .add(
                                                                        PHYSICS_BONE_BULLET_OBJECT,
                                                                    ))
                                                                    .cast::<Ptr>(),
                                                                );
                                                            }),
                                                        );
                                                    }
                                                }
                                            }
                                            bone = bone.wrapping_add(1u64);
                                        }
                                    }
                                }
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::rb_tree_iterator_assign_4(
                                        saved,
                                        (tmp_10.create(|dst| {
                                            ffi::map_emplace_2(
                                                dst,
                                                this.add(ONLINE_COOP_CUTSCENE_PLAYERS),
                                                (&raw mut id).cast::<u8>(),
                                                state,
                                            );
                                        }))
                                        .add(PAIR_FIRST_18),
                                    );
                                }
                                ffi::vector_push_back_10(
                                    this.add(ONLINE_COOP_HIDDEN),
                                    (&raw mut id).cast::<u8>(),
                                );
                                {
                                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4671)
                                        .bytes(b"Overgrowth Online: cutscene, player character ")
                                        .number((id) as i32)
                                        .bytes(b" hidden")
                                        .newline();
                                }
                            }
                            // Do not depend on an enter event: resets and joins can happen in
                            // the middle of a dialogue, and received snapshots can show a proxy.
                            *actor.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>() = false;
                            view::Components::<3>::load(
                                ffi::rb_tree_iterator_get_10(saved)
                                    .add(PAIR_SECOND_27)
                                    .add(CUTSCENE_PLAYER_STATE_POSITION),
                            )
                            .store(actor.add(MOVEMENT_OBJECT_POSITION));
                            {
                                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_12.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                }))
                                .store(actor.add(MOVEMENT_OBJECT_VELOCITY));
                            }
                            if {
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_13.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"coop_cutscene_hold"),
                                        );
                                    }),
                                )
                            } {
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_bool_var(
                                        actor,
                                        tmp_14.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                c_text(c"coop_cutscene_hold"),
                                            );
                                        }),
                                        true,
                                    );
                                }
                            }
                            if !ffi::movement_object_rigged_object(actor).is_null()
                                && !(*ffi::movement_object_rigged_object(actor)
                                    .add(RIGGED_OBJECT_ANIMATED)
                                    .cast::<bool>())
                            {
                                let bones_2: Ptr = ffi::movement_object_rigged_object(actor)
                                    .add(RIGGED_OBJECT_SKELETON)
                                    .add(SKELETON_PHYSICS_BONES);
                                {
                                    let mut bone_2: u64 = 0i32 as u64;
                                    while {
                                        bone_2
                                            < crate::math::scalar::minimum::<u64>(
                                                view::elements::<112>(bones_2).len(),
                                                view::elements::<64>(
                                                    ffi::rb_tree_iterator_get_10(saved)
                                                        .add(PAIR_SECOND_27)
                                                        .add(CUTSCENE_PLAYER_STATE_BONES),
                                                )
                                                .len(),
                                            )
                                    } {
                                        {
                                            {
                                                let body: Ptr = *((view::elements::<112>(bones_2)
                                                    .get(bone_2))
                                                .add(PHYSICS_BONE_BULLET_OBJECT))
                                                .cast::<Ptr>();
                                                if !body.is_null() {
                                                    ffi::bullet_object_set_transform(
                                                        body,
                                                        view::elements::<64>(
                                                            ffi::rb_tree_iterator_get_10(saved)
                                                                .add(PAIR_SECOND_27)
                                                                .add(CUTSCENE_PLAYER_STATE_BONES),
                                                        )
                                                        .get(bone_2),
                                                    );
                                                    {
                                                        let tmp_17 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        ffi::bullet_object_set_linear_velocity(
                                                            body,
                                                            tmp_17.create(|dst| {
                                                                (view::Components::<3>::splat(
                                                                    0.0f32,
                                                                ))
                                                                .store(dst);
                                                            }),
                                                        );
                                                    }
                                                    {
                                                        let tmp_18 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        ffi::bullet_object_set_angular_velocity(
                                                            body,
                                                            tmp_18.create(|dst| {
                                                                (view::Components::<3>::splat(
                                                                    0.0f32,
                                                                ))
                                                                .store(dst);
                                                            }),
                                                        );
                                                    }
                                                    ffi::bullet_object_update_transform(body);
                                                }
                                            }
                                        }
                                        bone_2 = bone_2.wrapping_add(1u64);
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        let changed: bool =
            (*this.add(ONLINE_COOP_CUTSCENE).cast::<bool>() as i32) != (cutscene as i32);
        *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>() = cutscene;
        if changed && ffi::online_is_hosting(this) {
            ffi::online_broadcast_lobby(this);
        }
        if cutscene {
            return;
        }
        if ffi::map_empty(this.add(ONLINE_COOP_CUTSCENE_PLAYERS)) {
            return;
        }
        let ordered_players_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_5)));
        let ordered_players = ordered_players_storage.create(|dst| {
            ffi::init_map_5(dst);
        });
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp_19.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() != main)
                            && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                != 1i32.wrapping_neg())
                        {
                            *(ffi::map_at_15(
                                ordered_players,
                                player.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .cast::<i32>() = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        let placement_slots_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_6)));
        let placement_slots = placement_slots_storage.create(|dst| {
            ffi::init_map_6(dst);
        });
        let mut placement_index: i32 = 1i32;
        {
            let range1_2: Ptr = ordered_players;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_10(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_18(dst, range1_2);
            });
            while ffi::std_different_19(begin1_2, end1_2) {
                {
                    let player_2: Ptr = ffi::rb_tree_iterator_star_6(begin1_2);
                    {
                        *(ffi::map_at_9(placement_slots, player_2.add(PAIR_SECOND_28)))
                            .cast::<i32>() = {
                            let previous = placement_index;
                            placement_index = placement_index.wrapping_add(1i32);
                            previous
                        };
                    }
                }
                ffi::rb_tree_iterator_next_8(begin1_2);
            }
        }
        {
            let range1_3: Ptr = this.add(ONLINE_COOP_CUTSCENE_PLAYERS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_11(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_17(dst, range1_3);
            });
            while ffi::std_different_20(begin1_3, end1_3) {
                'body_6: {
                    let entry: Ptr = ffi::rb_tree_iterator_star_7(begin1_3);
                    {
                        let mut id_2: i32 = *entry.add(PAIR_FIRST_19).cast::<i32>();
                        let o_2: Ptr = if sg != NULL {
                            ffi::scene_graph_get_object_from_id(sg, id_2)
                        } else {
                            NULL
                        };
                        if (o_2 == NULL)
                            || ((ffi::object_get_type(o_2) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_6;
                        }
                        let actor_2: Ptr = o_2;
                        let saved_2: Ptr = entry.add(PAIR_SECOND_27);
                        if {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor_2,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"coop_cutscene_hold"));
                                }),
                            )
                        } {
                            {
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_bool_var(
                                    actor_2,
                                    tmp_21.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"coop_cutscene_hold"),
                                        );
                                    }),
                                    *saved_2.add(CUTSCENE_PLAYER_STATE_HOLD).cast::<bool>(),
                                );
                            }
                        }
                        if {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor_2,
                                tmp_22.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"dialogue_control"));
                                }),
                            )
                        } {
                            {
                                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_bool_var(
                                    actor_2,
                                    tmp_23.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"dialogue_control"));
                                    }),
                                    *saved_2
                                        .add(CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL)
                                        .cast::<bool>(),
                                );
                            }
                        }
                        {
                            let position_2: Ptr = ffi::as_context_get_var_ptr(
                                ffi::unique_ptr_get_2(actor_2.add(MOVEMENT_OBJECT_AS_CONTEXT)),
                                c_text(c"dialogue_position"),
                            );
                            if !position_2.is_null() {
                                view::Components::<3>::load(
                                    saved_2.add(CUTSCENE_PLAYER_STATE_DIALOGUE_POSITION),
                                )
                                .store(position_2);
                            }
                        }
                        if {
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor_2,
                                tmp_24.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"dialogue_rotation"));
                                }),
                            )
                        } {
                            {
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_float_var(
                                    actor_2,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"dialogue_rotation"));
                                    }),
                                    *saved_2
                                        .add(CUTSCENE_PLAYER_STATE_DIALOGUE_ROTATION)
                                        .cast::<f32>(),
                                );
                            }
                        }
                        *actor_2.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>() =
                            *saved_2.add(CUTSCENE_PLAYER_STATE_VISIBLE).cast::<bool>();
                        if (((!ffi::online_is_local_avatar(this, id_2) || (id_2 == main))
                            || *saved_2
                                .add(CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL)
                                .cast::<bool>())
                            || *saved_2.add(CUTSCENE_PLAYER_STATE_HOLD).cast::<bool>())
                            || !ffi::online_campaign_character_on_main_team(this, id_2)
                        {
                            break 'body_6;
                        }
                        // Every local extra is placed, not just the client's first player.
                        // Keep its combat/health state; this is a teleport, not a revive.
                        let position_3_storage = std::pin::pin!(Storage::<12>::new(None));
                        let position_3 = position_3_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let facing_storage = std::pin::pin!(Storage::<12>::new(None));
                        let facing = facing_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let slot_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let slot_2 = slot_2_storage.create(|dst| {
                            ffi::map_find_4(dst, placement_slots, (&raw mut id_2).cast::<u8>());
                        });
                        if {
                            let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::spot_beside(
                                this,
                                sg,
                                main,
                                if ffi::std_different_9(
                                    slot_2,
                                    tmp_26.create(|dst| {
                                        ffi::map_end_7(dst, placement_slots);
                                    }),
                                ) {
                                    *ffi::rb_tree_iterator_get_5(slot_2)
                                        .add(PAIR_SECOND)
                                        .cast::<i32>()
                                } else {
                                    {
                                        let previous = placement_index;
                                        placement_index = placement_index.wrapping_add(1i32);
                                        previous
                                    }
                                },
                                position_3,
                                facing,
                            )
                        } {
                            if !(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null() {
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::level_message(
                                        *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        tmp_31.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_29.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        tmp_28.create(|dst| {
                                                            ffi::std_add(
                                                                dst,
                                                                c_text(c"coop_course_rebase "),
                                                                tmp_27.create(|dst| {
                                                                    ffi::std_to_string(dst, id_2);
                                                                }),
                                                            );
                                                        }),
                                                        c_text(c" "),
                                                    );
                                                }),
                                                tmp_30.create(|dst| {
                                                    ffi::std_to_string(dst, main);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                            let offset_storage = std::pin::pin!(Storage::<12>::new(None));
                            let offset = offset_storage.create(|dst| {
                                view::Components::<3>::load(position_3)
                                    .sub(view::Components::<3>::load(
                                        actor_2.add(MOVEMENT_OBJECT_POSITION),
                                    ))
                                    .store(dst);
                            });
                            if !ffi::movement_object_rigged_object(actor_2).is_null()
                                && !(*ffi::movement_object_rigged_object(actor_2)
                                    .add(RIGGED_OBJECT_ANIMATED)
                                    .cast::<bool>())
                            {
                                {
                                    let range4: Ptr = ffi::movement_object_rigged_object(actor_2)
                                        .add(RIGGED_OBJECT_SKELETON)
                                        .add(SKELETON_PHYSICS_BONES);
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<112>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<112>(range4).last);
                                    });
                                    while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let bone_3: Ptr = view::cursor(begin4);
                                            {
                                                {
                                                    let body_2: Ptr = *bone_3
                                                        .add(PHYSICS_BONE_BULLET_OBJECT)
                                                        .cast::<Ptr>();
                                                    if !body_2.is_null() {
                                                        let transform_storage = std::pin::pin!(
                                                            Storage::<64>::new(None)
                                                        );
                                                        let transform =
                                                            transform_storage.create(|dst| {
                                                                ffi::bullet_object_get_transform(
                                                                    dst, body_2,
                                                                );
                                                            });
                                                        {
                                                            let tmp_32 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            let tmp_33 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            ffi::mat4_set_translation_part(
                                                                transform,
                                                                 tmp_33.create(|dst|{
                                                                    view::Components::<3>::load(
                                                                        tmp_32.create(|dst|{ffi::mat4_get_translation_part(transform).store(dst);})
                                                                    ).add(view::Components::<3>::load(offset)).store(dst);
                                                                })
                                                            );
                                                        }
                                                        ffi::bullet_object_set_transform(
                                                            body_2, transform,
                                                        );
                                                        {
                                                            let tmp_34 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            ffi::bullet_object_set_linear_velocity(
                                                                body_2,
                                                                tmp_34.create(|dst| {
                                                                    (view::Components::<3>::splat(
                                                                        0.0f32,
                                                                    ))
                                                                    .store(dst);
                                                                }),
                                                            );
                                                        }
                                                        {
                                                            let tmp_35 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            ffi::bullet_object_set_angular_velocity(
                                                                body_2,
                                                                tmp_35.create(|dst| {
                                                                    (view::Components::<3>::splat(
                                                                        0.0f32,
                                                                    ))
                                                                    .store(dst);
                                                                }),
                                                            );
                                                        }
                                                        ffi::bullet_object_update_transform(body_2);
                                                    }
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4, 112);
                                    }
                                }
                            }
                            view::Components::<3>::load(position_3)
                                .store(actor_2.add(MOVEMENT_OBJECT_POSITION));
                            {
                                let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_36.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                }))
                                .store(actor_2.add(MOVEMENT_OBJECT_VELOCITY));
                            }
                            {
                                let tmp_37 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::movement_object_set_rotation_from_facing(
                                    actor_2,
                                    crate::view::Components::<3>::load(tmp_37.create(|dst| {
                                        copy_bytes(facing, dst, 12);
                                    })),
                                );
                            }
                            {
                                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_execute(
                                    actor_2,
                                    tmp_38.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            c_text(c"SetCameraFromFacing(); FixDiscontinuity();"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_40 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_43 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_44 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_46.create(|dst| {
                                ffi::vector_erase_9(
                                    dst,
                                    this.add(ONLINE_PENDING_REVIVES),
                                    tmp_43.create(|dst| {
                                        ffi::init_normal_iterator_9(
                                            dst,
                                            tmp_42.create(|dst| {
                                                ffi::std_remove_if_4(
                                                    dst,
                                                    tmp_39.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<64>(
                                                                this.add(ONLINE_PENDING_REVIVES),
                                                            )
                                                            .first,
                                                        );
                                                    }),
                                                    tmp_40.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<64>(
                                                                this.add(ONLINE_PENDING_REVIVES),
                                                            )
                                                            .last,
                                                        );
                                                    }),
                                                    tmp_41.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 4);
                                                            *dst.add(0).cast::<i32>() = id_2;
                                                        };
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_45.create(|dst| {
                                        ffi::init_normal_iterator_9(
                                            dst,
                                            tmp_44.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<64>(
                                                        this.add(ONLINE_PENDING_REVIVES),
                                                    )
                                                    .last,
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::rb_tree_iterator_next_9(begin1_3);
            }
        }
        ffi::vector_clear(this.add(ONLINE_COOP_HIDDEN));
        ffi::map_clear(this.add(ONLINE_COOP_CUTSCENE_PLAYERS));
    }
}
pub(crate) unsafe extern "C" fn online_coop_cutscene_update_callback(
    environment: Ptr,
    revive: Ptr,
) -> bool {
    unsafe {
        let id = environment.add(0);
        *revive.add(PENDING_REVIVE_ID).cast::<i32>() == *id.cast::<i32>()
    }
}

// Online::CoopSpectateUpdate

// twice so the smoothing goes from our last centre to this one
pub(crate) unsafe extern "C" fn online_coop_spectate_update(this: Ptr, sg: Ptr) {
    unsafe {
        let me: i32 = {
            let tmp = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            if ffi::online_is_hosting(this) {
                ffi::online_host_avatar_id(this)
            } else {
                *((tmp.create(|dst| {
                    ffi::online_get_own_player_state(dst, this);
                }))
                .add(PLAYER_STATE_OBJECT_ID))
                .cast::<i32>()
            }
        };
        let mine: Ptr = if (sg != NULL) && (me >= 0i32) {
            ffi::scene_graph_get_object_from_id(sg, me)
        } else {
            NULL
        };
        let down: bool = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((mine != NULL) && ((ffi::object_get_type(mine) as i32) == (MOVEMENT_OBJECT as i32)))
                && (ffi::movement_object_as_get_int_var(
                    mine,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"knocked_out"));
                    }),
                ) != 0i32)
        };
        let up_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let up = up_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        if (down && *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
            && !(*this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                let range2: Ptr = tmp_3.create(|dst| {
                    ffi::online_player_avatar_i_ds(dst, this);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let mut id: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            if (id != me) && ffi::avatar_up(sg, id) {
                                ffi::vector_push_back_10(up, (&raw mut id).cast::<u8>());
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        if view::elements::<4>(up).is_empty() {
            if *this.add(ONLINE_SPECTATE_TARGET).cast::<i32>() != 1i32.wrapping_neg() {
                {
                    crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4770)
                        .bytes(b"Overgrowth Online: spectating stopped")
                        .newline();
                }
            }
            *this.add(ONLINE_SPECTATE_TARGET).cast::<i32>() = 1i32.wrapping_neg();
            ffi::basic_string_clear(this.add(ONLINE_SPECTATE_NAME));
            *this.add(ONLINE_SPECTATE_NEXT).cast::<bool>() = {
                let place = this.add(ONLINE_SPECTATE_PREVIOUS);
                *place.cast::<bool>() = false;
                *place.cast::<bool>()
            };
            return;
        }
        // Keep the same target while it stays up; previous/next wrap the roster.
        let at_storage = std::pin::pin!(Storage::<8>::new(None));
        let at = {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            at_storage.create(|dst| {
                ffi::std_find_2(
                    dst,
                    tmp_5.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(up).first);
                    }),
                    tmp_6.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(up).last);
                    }),
                    this.add(ONLINE_SPECTATE_TARGET),
                );
            })
        };
        let mut target: i32 = *this.add(ONLINE_SPECTATE_TARGET).cast::<i32>();
        if {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(at)
                == view::cursor(tmp_7.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(up).last);
                }))
        } {
            let mut best: f32 = 1E30_f32;
            {
                let range2_2: Ptr = up;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let id_2: i32 = *view::cursor(begin2_2).cast::<i32>();
                        {
                            let d: f32 = view::Components::<3>::load(
                                ffi::scene_graph_get_object_from_id(sg, id_2)
                                    .add(MOVEMENT_OBJECT_POSITION),
                            )
                            .sub(view::Components::<3>::load(
                                mine.add(MOVEMENT_OBJECT_POSITION),
                            ))
                            .length_squared();
                            if d < best {
                                best = d;
                                target = id_2;
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
        } else {
            if *this.add(ONLINE_SPECTATE_NEXT).cast::<bool>() {
                {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    target = *(view::cursor(
                        if view::cursor(view::advance_cursor(at, 4))
                            == view::cursor(tmp_8.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(up).last);
                            }))
                        {
                            tmp_9.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(up).first);
                            })
                        } else {
                            tmp_10.create(|dst| {
                                copy_bytes(at, dst, 8);
                            })
                        },
                    ))
                    .cast::<i32>();
                }
            } else {
                if *this.add(ONLINE_SPECTATE_PREVIOUS).cast::<bool>() {
                    {
                        let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                        target = *(view::cursor(
                            if view::cursor(at)
                                == view::cursor(tmp_11.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(up).first);
                                }))
                            {
                                tmp_13.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::cursor(tmp_12.create(|dst| {
                                            view::set_pointer(dst, view::elements::<4>(up).last);
                                        }))
                                        .wrapping_offset(((1i32 as i64) as isize).wrapping_mul(-4)),
                                    );
                                })
                            } else {
                                tmp_14.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::cursor(at).wrapping_offset(
                                            ((1i32 as i64) as isize).wrapping_mul(-4),
                                        ),
                                    );
                                })
                            },
                        ))
                        .cast::<i32>();
                    }
                }
            }
        }
        *this.add(ONLINE_SPECTATE_NEXT).cast::<bool>() = {
            let place = this.add(ONLINE_SPECTATE_PREVIOUS);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        let mo: Ptr = ffi::scene_graph_get_object_from_id(sg, target);
        let cam: Ptr = ffi::active_cameras_get_camera(0i32);
        if (cam == NULL) || (mo == NULL) {
            return;
        }
        let center_storage = std::pin::pin!(Storage::<12>::new(None));
        let center = {
            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
            center_storage.create(|dst| {
                view::Components::<3>::load(mo.add(MOVEMENT_OBJECT_POSITION))
                    .add(view::Components::<3>::load(tmp_15.create(|dst| {
                        (view::Components::<3>([0.0f32, 0.6_f32, 0.0f32])).store(dst);
                    })))
                    .store(dst);
            })
        };
        let facing_storage = std::pin::pin!(Storage::<12>::new(None));
        let facing = facing_storage.create(|dst| {
            copy_bytes(ffi::camera_get_facing(cam), dst, 12);
        });
        let mut dist: f32 = {
            crate::math::scalar::maximum::<f32>(
                1.5f32,
                crate::math::scalar::minimum::<f32>(6.0f32, ffi::camera_get_chase_distance(cam)),
            )
        };
        let hit_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit = hit_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if {
            let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
            (*sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() != NULL)
                && (ffi::bullet_world_check_ray_collision_3(
                    *sg.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                    center,
                    tmp_20.create(|dst| {
                        view::Components::<3>::load(center)
                            .sub(view::Components::<3>::load(tmp_19.create(|dst| {
                                ffi::star(dst, facing, dist);
                            })))
                            .store(dst);
                    }),
                    hit,
                ) != NULL)
        } {
            {
                dist = crate::math::scalar::maximum::<f32>(
                    0.4_f32,
                    ffi::distance(center, hit) - 0.25f32,
                );
            }
        }
        if target != *this.add(ONLINE_SPECTATE_TARGET).cast::<i32>() {
            *this.add(ONLINE_SPECTATE_TARGET).cast::<i32>() = target;
            ffi::basic_string_clear(this.add(ONLINE_SPECTATE_NAME));
            {
                let range2_3: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::unordered_map_end_3(dst, range2_3);
                });
                while ffi::std_detail_different_3(begin2_3, end2_3) {
                    {
                        let it: Ptr = ffi::node_iterator_star(begin2_3);
                        {
                            if *it
                                .add(PAIR_SECOND_2)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == target
                            {
                                ffi::basic_string_assign_2(
                                    this.add(ONLINE_SPECTATE_NAME),
                                    it.add(PAIR_SECOND_2).add(PLAYER_STATE_PLAYERNAME),
                                );
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_3);
                }
            }
            {
                crate::logging::Line::new(INFO, b"__", b"regroup.cpp", 4819)
                    .bytes(b"Overgrowth Online: spectating ")
                    .text(this.add(ONLINE_SPECTATE_NAME))
                    .bytes(b" (character ")
                    .number((target) as i32)
                    .bytes(b")")
                    .newline();
            }
            view::Components::<3>::load(center).store(this.add(ONLINE_SPECTATE_CENTER));
            *this.add(ONLINE_SPECTATE_DISTANCE).cast::<f32>() = dist;
        }
        ffi::camera_set_pos(cam, this.add(ONLINE_SPECTATE_CENTER));
        ffi::camera_set_pos(cam, center);
        ffi::camera_set_distance(cam, *this.add(ONLINE_SPECTATE_DISTANCE).cast::<f32>());
        ffi::camera_set_distance(cam, dist);
        view::Components::<3>::load(center).store(this.add(ONLINE_SPECTATE_CENTER));
        *this.add(ONLINE_SPECTATE_DISTANCE).cast::<f32>() = dist;
    }
}

// Online::CoopReviveRequest

// Client: "ohg revive <common id> x y z"; runs in LateUpdate
pub(crate) unsafe extern "C" fn online_coop_revive_request(this: Ptr, msg: Ptr) {
    unsafe {
        let Some(revive) = super::coop::revive(crate::text::bytes(msg)) else {
            return;
        };
        let record = std::pin::pin!(Storage::<64>::new(None));
        let pending = record.create(|dst| {
            zero_bytes(dst, 64);
            *dst.add(PENDING_REVIVE_ID).cast::<i32>() =
                ffi::online_get_object_id(this, revive.actor);
            view::Components(revive.position).store(dst.add(PENDING_REVIVE_POS));
            view::Components(revive.facing).store(dst.add(PENDING_REVIVE_FACING));
            *dst.add(PENDING_REVIVE_QUEUED_MS).cast::<f64>() = ffi::online_clock_ms();
            *dst.add(PENDING_REVIVE_COURSE_ANCHOR).cast::<i32>() = revive
                .anchor
                .map_or(-1, |id| ffi::online_get_object_id(this, id));
            let saved = dst.add(PENDING_REVIVE_VITALS);
            if let Some(vitals) = revive.vitals {
                *saved.add(SAVED_VITALS_KNOCKED_OUT).cast::<i32>() = vitals.knockout;
                *saved.add(SAVED_VITALS_TEMP_HEALTH).cast::<f32>() = vitals.temporary;
                *saved.add(SAVED_VITALS_BLOOD_HEALTH).cast::<f32>() = vitals.blood;
                *saved.add(SAVED_VITALS_PERMANENT_HEALTH).cast::<f32>() = vitals.permanent;
            } else {
                ffi::init_saved_vitals(saved);
            }
        });
        ffi::vector_push_back_27(this.add(ONLINE_PENDING_REVIVES), pending);
    }
}

// RestoreCharacter
pub(crate) unsafe extern "C" fn restore_character(id: i32) -> Ptr {
    unsafe {
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let object: Ptr = if !graph.is_null() && (id >= 0i32) {
            ffi::scene_graph_get_object_from_id(graph, id)
        } else {
            NULL
        };
        if !object.is_null() && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
        {
            object
        } else {
            NULL
        }
    }
}

// Online::CanProgressionRestoreHealth
pub(crate) unsafe extern "C" fn online_can_progression_restore_health(
    this: Ptr,
    mut player: u32,
) -> bool {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return false;
        }
        let seat_storage = std::pin::pin!(Storage::<8>::new(None));
        let seat = seat_storage.create(|dst| {
            ffi::unordered_map_find_3(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut player).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal(
                seat,
                tmp.create(|dst| {
                    ffi::unordered_map_end_3(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            )
        } {
            return false;
        }
        let character: Ptr = ffi::restore_character(
            *ffi::node_iterator_get_2(seat)
                .add(PAIR_SECOND_2)
                .add(PLAYER_STATE_OBJECT_ID)
                .cast::<i32>(),
        );
        !character.is_null() && crate::objects::movementobject::restore_state(character).injured()
    }
}

// Online::ProgressionRestoreHealth
pub(crate) unsafe extern "C" fn online_progression_restore_health(
    this: Ptr,
    mut player: u32,
    fraction: f32,
) -> bool {
    unsafe {
        if (!ffi::online_is_hosting(this) || !((fraction > (0i32 as f32)) && (fraction <= 1_f32)))
            || !ffi::online_can_progression_restore_health(this, player)
        {
            return false;
        }
        let character: Ptr = ffi::restore_character(
            *((ffi::unordered_map_at_12(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut player).cast::<u8>(),
            ))
            .add(PLAYER_STATE_OBJECT_ID))
            .cast::<i32>(),
        );
        let phase: bool = !(*character
            .add(MOVEMENT_OBJECT_NET_RESTORE_PHASE)
            .cast::<bool>());
        ffi::movement_object_request_health_restore(character, phase, fraction);
        if !(*this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>()) {
            // All peers remember the request in case another machine takes over
            // the character for a throw or a grab while it is in flight.
            let command_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let command = command_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::basic_ostream_append_2(
                    ffi::std_append_3(
                        ffi::std_append_2(
                            ffi::basic_ostream_append(
                                ffi::std_append_2(
                                    ffi::basic_ostream_append(
                                        ffi::std_append(command, c_text(c"ohg heal ")),
                                        ffi::online_get_original_id(
                                            this,
                                            ffi::object_get_id(character),
                                        ),
                                    ),
                                    32i8,
                                ),
                                phase as i32,
                            ),
                            32i8,
                        ),
                        tmp.create(|dst| {
                            ffi::std_setprecision(dst, 9i32);
                        }),
                    ),
                    fraction,
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_9(
                    this,
                    tmp_2.create(|dst| {
                        ffi::basic_ostringstream_str(dst, command);
                    }),
                );
            }
        }
        true
    }
}

// Online::ReceiveHealthRestore
pub(crate) unsafe extern "C" fn online_receive_health_restore(
    this: Ptr,
    id: i32,
    phase: bool,
    fraction: f32,
) {
    unsafe {
        if !ffi::online_is_client(this) || !((fraction > (0i32 as f32)) && (fraction <= 1_f32)) {
            return;
        }
        {
            let character: Ptr = ffi::restore_character(ffi::online_get_object_id(this, id));
            if !character.is_null() {
                ffi::movement_object_request_health_restore(character, phase, fraction);
            }
        }
    }
}

// Online::OwnPlayerCharacter

// Our player's character (by the player states: a teammate dragging it runs it for now)
pub(crate) unsafe extern "C" fn online_own_player_character(this: Ptr, id: i32) -> bool {
    unsafe {
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL {
            return true;
        }
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1);
            });
            while ffi::std_detail_different_3(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if *it
                            .add(PAIR_SECOND_2)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>()
                            == id
                        {
                            return (*it.add(PAIR_SECOND_2).add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                as i32)
                                == (ffi::online_local_peer_id(this) as i32);
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        false
    }
}

// OwnPlayerCharacterOfAnyone
pub(crate) unsafe extern "C" fn own_player_character_of_anyone(id: i32) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let p: Ptr = view::cursor(begin1);
                    {
                        if *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() == id {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        false
    }
}

// Online::PlaceAvatar
pub(crate) unsafe extern "C" fn online_place_avatar(
    this: Ptr,
    id: i32,
    pos: Ptr,
    facing: Ptr,
    course_anchor: i32,
    vitals: Ptr,
) {
    unsafe {
        if !ffi::online_is_hosting(this) {
            return;
        }
        if vitals.is_null() || (*vitals.add(SAVED_VITALS_KNOCKED_OUT).cast::<i32>() <= 0i32) {
            let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let seat = seat_storage.create(|dst| {
                ffi::init_player_state(dst);
            });
            if ffi::online_try_get_player_state(this, seat, id) {
                ffi::online_commit_respawn_team(
                    this,
                    *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                );
            }
        }
        if ffi::online_own_player_character(this, id)
            || (ffi::online_is_local_avatar(this, id) && !ffi::own_player_character_of_anyone(id))
        {
            {
                let tmp = std::pin::pin!(Storage::<64>::new(None));
                ffi::vector_push_back_27(
                    this.add(ONLINE_PENDING_REVIVES),
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 64);
                            *dst.add(PENDING_REVIVE_ID).cast::<i32>() = id;
                            copy_bytes(pos, dst.add(PENDING_REVIVE_POS), 12);
                            copy_bytes(facing, dst.add(PENDING_REVIVE_FACING), 12);
                            *dst.add(PENDING_REVIVE_QUEUED_MS).cast::<f64>() =
                                ffi::online_clock_ms();
                            *dst.add(PENDING_REVIVE_COURSE_ANCHOR).cast::<i32>() = course_anchor;
                            (if !vitals.is_null() {
                                copy_bytes(vitals, dst.add(PENDING_REVIVE_VITALS), 16)
                            } else {
                                {
                                    zero_bytes(dst.add(PENDING_REVIVE_VITALS), 16);
                                    *dst.add(PENDING_REVIVE_VITALS)
                                        .add(SAVED_VITALS_KNOCKED_OUT)
                                        .cast::<i32>() = 1i32.wrapping_neg();
                                    *dst.add(PENDING_REVIVE_VITALS)
                                        .add(SAVED_VITALS_TEMP_HEALTH)
                                        .cast::<f32>() = 1.0f32;
                                    *dst.add(PENDING_REVIVE_VITALS)
                                        .add(SAVED_VITALS_BLOOD_HEALTH)
                                        .cast::<f32>() = 1.0f32;
                                    *dst.add(PENDING_REVIVE_VITALS)
                                        .add(SAVED_VITALS_PERMANENT_HEALTH)
                                        .cast::<f32>() = 1.0f32;
                                }
                            });
                        };
                    }),
                );
            }
        } else {
            let message_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let message = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                message_storage.create(|dst|{
                    ffi::std_add_3(
                        dst,
                         tmp_19.create(|dst|{
                            ffi::std_add_2(
                                dst,
                                 tmp_18.create(|dst|{
                                    ffi::std_add_3(
                                        dst,
                                         tmp_16.create(|dst|{
                                            ffi::std_add_2(
                                                dst,
                                                 tmp_15.create(|dst|{
                                                    ffi::std_add_3(
                                                        dst,
                                                         tmp_13.create(|dst|{
                                                            ffi::std_add_2(
                                                                dst,
                                                                 tmp_12.create(|dst|{
                                                                    ffi::std_add_3(
                                                                        dst,
                                                                         tmp_10.create(|dst|{
                                                                            ffi::std_add_2(
                                                                                dst,
                                                                                 tmp_9.create(|dst|{
                                                                                    ffi::std_add_3(
                                                                                        dst,
                                                                                         tmp_7.create(|dst|{
                                                                                            ffi::std_add_2(
                                                                                                dst,
                                                                                                 tmp_6.create(|dst|{
                                                                                                    ffi::std_add_3(
                                                                                                        dst,
                                                                                                         tmp_4.create(|dst|{
                                                                                                            ffi::std_add_2(
                                                                                                                dst,
                                                                                                                 tmp_3.create(|dst|{
                                                                                                                    ffi::std_add(
                                                                                                                        dst,
                                                                                                                         c_text(c"ohg revive "),
                                                                                                                         tmp_2.create(|dst|{
                                                                                                                            ffi::std_to_string(dst, ffi::online_get_original_id(this, id));
                                                                                                                        })
                                                                                                                    );
                                                                                                                }),
                                                                                                                 c_text(c" ")
                                                                                                            );
                                                                                                        }),
                                                                                                         tmp_5.create(|dst|{
                                                                                                            ffi::std_to_string_3(dst, *pos.wrapping_add(0).cast::<f32>());
                                                                                                        })
                                                                                                    );
                                                                                                }),
                                                                                                 c_text(c" ")
                                                                                            );
                                                                                        }),
                                                                                         tmp_8.create(|dst|{
                                                                                            ffi::std_to_string_3(dst, *pos.wrapping_add(4).cast::<f32>());
                                                                                        })
                                                                                    );
                                                                                }),
                                                                                 c_text(c" ")
                                                                            );
                                                                        }),
                                                                         tmp_11.create(|dst|{
                                                                            ffi::std_to_string_3(dst, *pos.wrapping_add(8).cast::<f32>());
                                                                        })
                                                                    );
                                                                }),
                                                                 c_text(c" ")
                                                            );
                                                        }),
                                                         tmp_14.create(|dst|{
                                                            ffi::std_to_string_3(dst, *facing.wrapping_add(0).cast::<f32>());
                                                        })
                                                    );
                                                }),
                                                 c_text(c" ")
                                            );
                                        }),
                                         tmp_17.create(|dst|{
                                            ffi::std_to_string_3(dst, *facing.wrapping_add(8).cast::<f32>());
                                        })
                                    );
                                }),
                                 c_text(c" ")
                            );
                        }),
                         tmp_20.create(|dst|{
                            ffi::std_to_string(
                                dst,
                                 if course_anchor >= 0i32 {ffi::online_get_original_id(this, course_anchor)} else {1i32.wrapping_neg()}
                            );
                        })
                    );
                })
            };
            if !vitals.is_null() {
                {
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign(
                        message,
                         tmp_31.create(|dst|{
                            ffi::std_add_3(
                                dst,
                                 tmp_29.create(|dst|{
                                    ffi::std_add_2(
                                        dst,
                                         tmp_28.create(|dst|{
                                            ffi::std_add_3(
                                                dst,
                                                 tmp_26.create(|dst|{
                                                    ffi::std_add_2(
                                                        dst,
                                                         tmp_25.create(|dst|{
                                                            ffi::std_add_3(
                                                                dst,
                                                                 tmp_23.create(|dst|{
                                                                    ffi::std_add_2(
                                                                        dst,
                                                                         tmp_22.create(|dst|{
                                                                            ffi::std_add(
                                                                                dst,
                                                                                 c_text(c" "),
                                                                                 tmp_21.create(|dst|{
                                                                                    ffi::std_to_string(dst, *vitals.add(SAVED_VITALS_KNOCKED_OUT).cast::<i32>());
                                                                                })
                                                                            );
                                                                        }),
                                                                         c_text(c" ")
                                                                    );
                                                                }),
                                                                 tmp_24.create(|dst|{
                                                                    ffi::std_to_string_3(dst, *vitals.add(SAVED_VITALS_TEMP_HEALTH).cast::<f32>());
                                                                })
                                                            );
                                                        }),
                                                         c_text(c" ")
                                                    );
                                                }),
                                                 tmp_27.create(|dst|{
                                                    ffi::std_to_string_3(dst, *vitals.add(SAVED_VITALS_BLOOD_HEALTH).cast::<f32>());
                                                })
                                            );
                                        }),
                                         c_text(c" ")
                                    );
                                }),
                                 tmp_30.create(|dst|{
                                    ffi::std_to_string_3(dst, *vitals.add(SAVED_VITALS_PERMANENT_HEALTH).cast::<f32>());
                                })
                            );
                        })
                    );
                }
            }
            {
                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_9(
                    this,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string(dst, message);
                    }),
                );
            }
        }
    }
}

// Online::ReviveAvatar
pub(crate) unsafe extern "C" fn online_revive_avatar(_this: Ptr, mo: Ptr, pos: Ptr, facing: Ptr) {
    unsafe {
        // Stock calls: full health (tutorial.as revive_all), dialogue control on
        // and off stands the body up, then the spot. Hotspots leave it alone a
        // moment (a lethal zone's list of who touches it still has the body)
        *mo.add(MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS).cast::<f64>() =
            ffi::online_clock_ms() + 1500.0f64;
        let spot_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let spot = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            spot_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_8.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_2.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            c_text(c"vec3("),
                                                            tmp.create(|dst| {
                                                                ffi::std_to_string_3(
                                                                    dst,
                                                                    *pos.wrapping_add(0)
                                                                        .cast::<f32>(),
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                    c_text(c", "),
                                                );
                                            }),
                                            tmp_4.create(|dst| {
                                                ffi::std_to_string_3(
                                                    dst,
                                                    *pos.wrapping_add(4).cast::<f32>(),
                                                );
                                            }),
                                        );
                                    }),
                                    c_text(c", "),
                                );
                            }),
                            tmp_7.create(|dst| {
                                ffi::std_to_string_3(dst, *pos.wrapping_add(8).cast::<f32>());
                            }),
                        );
                    }),
                    c_text(c")"),
                );
            })
        };
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_execute(
                mo,
                tmp_9.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Recover();"));
                }),
            );
        }
        if (*(mo
            .add(MOVEMENT_OBJECT_POSITION)
            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            < -90.0f32)
            || (ffi::distance(mo.add(MOVEMENT_OBJECT_POSITION), pos) > 2.0f32)
        {
            // A body away from the spot: dialogue control's end runs one update
            // where it lies (standing up from the ragdoll puts it there). Out of
            // the world that kills it again (aschar's y < -99), and a body still
            // falling (a kill zone over a drop) or through the floor takes the
            // guest down with it. The whole ragdoll goes to the spot first
            let offset_storage = std::pin::pin!(Storage::<12>::new(None));
            let offset = offset_storage.create(|dst| {
                view::Components::<3>::load(pos)
                    .sub(view::Components::<3>::load(
                        mo.add(MOVEMENT_OBJECT_POSITION),
                    ))
                    .store(dst);
            });
            {
                let range2: Ptr = ffi::movement_object_rigged_object(mo)
                    .add(RIGGED_OBJECT_SKELETON)
                    .add(SKELETON_PHYSICS_BONES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let b: Ptr = view::cursor(begin2);
                        {
                            if *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>() != NULL {
                                let t_storage = std::pin::pin!(Storage::<64>::new(None));
                                let t = t_storage.create(|dst| {
                                    ffi::bullet_object_get_transform(
                                        dst,
                                        *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                    );
                                });
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::mat4_set_translation_part(
                                        t,
                                        tmp_11.create(|dst| {
                                            view::Components::<3>::load(tmp_10.create(|dst| {
                                                ffi::mat4_get_translation_part(t).store(dst);
                                            }))
                                            .add(view::Components::<3>::load(offset))
                                            .store(dst);
                                        }),
                                    );
                                }
                                ffi::bullet_object_set_transform(
                                    *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                    t,
                                );
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::bullet_object_set_linear_velocity(
                                        *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                        tmp_12.create(|dst| {
                                            (view::Components::<3>::splat(0.0f32)).store(dst);
                                        }),
                                    );
                                }
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::bullet_object_set_angular_velocity(
                                        *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                        tmp_13.create(|dst| {
                                            (view::Components::<3>::splat(0.0f32)).store(dst);
                                        }),
                                    );
                                }
                                ffi::bullet_object_update_transform(
                                    *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 112);
                }
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    mo,
                    tmp_15.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_14.create(|dst| {
                                ffi::std_add_5(dst, c_text(c"this_mo.position = "), spot);
                            }),
                            c_text(c"; this_mo.velocity = vec3(0.0f);"),
                        );
                    }),
                );
            }
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::object_receive_script_message(
                mo,
                tmp_16.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"set_dialogue_control true"));
                }),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::object_receive_script_message(
                mo,
                tmp_17.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"set_dialogue_control false"));
                }),
            );
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_execute(
                mo,
                tmp_19.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_18.create(|dst| {
                            ffi::std_add_5(dst, c_text(c"this_mo.position = "), spot);
                        }),
                        c_text(c"; this_mo.velocity = vec3(0.0f);"),
                    );
                }),
            );
        }
        if view::Components::<3>::load(facing).length_squared() > 0.01_f32 {
            let f_storage = std::pin::pin!(Storage::<12>::new(None));
            let f = f_storage.create(|dst| {
                ffi::normalize(dst, facing);
            });
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    mo,
                     tmp_27.create(|dst|{
                        ffi::std_add_2(
                            dst,
                             tmp_26.create(|dst|{
                                ffi::std_add_2(
                                    dst,
                                     tmp_25.create(|dst|{
                                        ffi::std_add_2(
                                            dst,
                                             tmp_24.create(|dst|{
                                                ffi::std_add_3(
                                                    dst,
                                                     tmp_22.create(|dst|{
                                                        ffi::std_add_2(
                                                            dst,
                                                             tmp_21.create(|dst|{
                                                                ffi::std_add(
                                                                    dst,
                                                                     c_text(c"this_mo.SetRotationFromFacing(vec3("),
                                                                     tmp_20.create(|dst|{
                                                                        ffi::std_to_string_3(dst, *f.wrapping_add(0).cast::<f32>());
                                                                    })
                                                                );
                                                            }),
                                                             c_text(c", 0.0f, ")
                                                        );
                                                    }),
                                                     tmp_23.create(|dst|{
                                                        ffi::std_to_string_3(dst, *f.wrapping_add(8).cast::<f32>());
                                                    })
                                                );
                                            }),
                                             c_text(c")); ")
                                        );
                                    }),
                                     if *mo.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {c_text(c"SetCameraFromFacing(); ")} else {c_text(c"")}
                                );
                            }),
                             c_text(c"SetOnGround(true); FixDiscontinuity();")
                        );
                    })
                );
            }
        }
    }
}

// Online::SendLevelRequest

// Client: a level script's request to the host ("ohr ...")
pub(crate) unsafe extern "C" fn online_send_level_request(this: Ptr, msg: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_client(this)
            || (ffi::basic_string_compare(msg, 0i32 as u64, 4i32 as u64, c_text(c"ohr ")) != 0i32)
        {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_9(
                this,
                tmp.create(|dst| {
                    ffi::online_translate_i_ds(dst, this, msg, true);
                }),
            );
        }
        true
    }
}

// Online::UpdateObjects
pub(crate) unsafe extern "C" fn online_update_objects(this: Ptr, scenegraph: Ptr) {
    unsafe {
        let wall_ticks: u32 = crate::internal::timer::GAME.wall_ticks();
        let tick_delta: u32 =
            wall_ticks.wrapping_sub(*this.add(ONLINE_LAST_UPDATE_WALL_TICKS).cast::<u32>());
        let quarter_tick_delta: u32 = wall_ticks.wrapping_sub(
            *this
                .add(ONLINE_LAST_QUARTER_UPDATE_WALL_TICKS)
                .cast::<u32>(),
        );
        let is_quarter_tick: bool = quarter_tick_delta
            >= (*this.add(ONLINE_TICK_PERIOD).cast::<u32>()).wrapping_div(4i32 as u32);
        let is_tick: bool = tick_delta >= *this.add(ONLINE_TICK_PERIOD).cast::<u32>();
        ffi::online_stream_characters(this, scenegraph);
        // Test bridge tracking (only while a test asks for it)
        if !(ffi::unordered_map_empty_2(this.add(ONLINE_TRACK_SAMPLES))) {
            let now: f64 = ffi::online_clock_ms();
            {
                let range2: Ptr = this.add(ONLINE_TRACK_SAMPLES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_5(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_12(dst, range2);
                });
                while ffi::std_detail_different_12(begin2, end2) {
                    'body_1: {
                        let it: Ptr = ffi::node_iterator_star_5(begin2);
                        {
                            let o: Ptr = ffi::scene_graph_get_object_from_id(
                                scenegraph,
                                *it.add(PAIR_FIRST_20).cast::<i32>(),
                            );
                            if ((o == NULL)
                                || ((ffi::object_get_type(o) as i32) != (MOVEMENT_OBJECT as i32)))
                                || (view::elements::<40>(it.add(PAIR_SECOND_29)).len()
                                    >= (20000i32 as u64))
                            {
                                break 'body_1;
                            }
                            let mo: Ptr = o;
                            let s_storage = std::pin::pin!(Storage::<40>::new(None));
                            let s = s_storage.create(|dst| {
                                ffi::init_track_sample(dst);
                            });
                            *s.add(TRACK_SAMPLE_CLOCK_MS).cast::<f64>() = now;
                            *s.add(TRACK_SAMPLE_RENDER_SRC_MS).cast::<f64>() =
                                if *mo.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>() {
                                    ffi::buffer_render_src_ms(mo.add(MOVEMENT_OBJECT_NET_BUFFER))
                                } else {
                                    now
                                };
                            view::Components::<3>::load(mo.add(MOVEMENT_OBJECT_POSITION))
                                .store(s.add(TRACK_SAMPLE_POSITION));
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                }))
                                .store(s.add(TRACK_SAMPLE_BONES));
                            }
                            let mut n: i32 = 0i32;
                            {
                                let range3: Ptr = ffi::movement_object_rigged_object(mo)
                                    .add(RIGGED_OBJECT_SKELETON)
                                    .add(SKELETON_PHYSICS_BONES);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<112>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<112>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let bone: Ptr = view::cursor(begin3);
                                        {
                                            if *bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()
                                                != NULL
                                            {
                                                {
                                                    let tmp_2 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    {
                                                        let target = s.add(TRACK_SAMPLE_BONES);
                                                        view::Components::<3>::load(target).add(view::Components::<3>::load(
                                                            tmp_2.create(|dst|{
                                                                ffi::mat4_get_translation_part((*bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_TRANSFORM)).store(dst);
                                                            })
                                                        )).store(target)
                                                    };
                                                }
                                                n = n.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 112);
                                }
                            }
                            if n > 0i32 {
                                {
                                    let target = s.add(TRACK_SAMPLE_BONES);
                                    view::Components::<3>::load(target)
                                        .div(view::Components::<3>::splat(n as f32))
                                        .store(target)
                                };
                            }
                            ffi::vector_push_back_28(it.add(PAIR_SECOND_29), s);
                        }
                    }
                    ffi::node_iterator_next_5(begin2);
                }
            }
        }
        if ffi::online_is_hosting(this) {
            if is_tick {
                {
                    let it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let it_2 = it_2_storage.create(|dst| {
                        ffi::map_begin_12(dst, this.add(ONLINE_ITEM_STREAM_SENT));
                    });
                    while {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_21(
                            it_2,
                            tmp_3.create(|dst| {
                                ffi::map_end_19(dst, this.add(ONLINE_ITEM_STREAM_SENT));
                            }),
                        )
                    } {
                        let item: Ptr = ffi::scene_graph_get_object_from_id(
                            scenegraph,
                            *ffi::rb_tree_iterator_get_11(it_2)
                                .add(PAIR_FIRST_21)
                                .cast::<i32>(),
                        );
                        if item.is_null()
                            || ((ffi::object_get_type(item) as i32) != (ITEM_OBJECT as i32))
                        {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_iterator_assign_5(
                                    it_2,
                                    tmp_5.create(|dst| {
                                        ffi::map_erase_7(
                                            dst,
                                            this.add(ONLINE_ITEM_STREAM_SENT),
                                            tmp_4.create(|dst| {
                                                copy_bytes(it_2, dst, 8);
                                            }),
                                        );
                                    }),
                                );
                            }
                        } else {
                            ffi::rb_tree_iterator_next_10(it_2);
                        }
                    }
                }
                {
                    let range3_2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let o_2: Ptr = *view::cursor(begin3_2).cast::<Ptr>();
                            {
                                'choice_5: {
                                    match ffi::object_get_type(o_2) as i32 {
                                        key if key == (ENV_OBJECT as i32) => {
                                            if (*o_2
                                                .add(OBJECT_ONLINE_TRANSFORM_DIRTY)
                                                .cast::<bool>()
                                                && !(*o_2.add(OBJECT_ONLINE_LOCAL).cast::<bool>()))
                                                && ((*o_2.add(OBJECT_PARENT).cast::<Ptr>() == NULL)
                                                    || ((ffi::object_get_type(
                                                        *o_2.add(OBJECT_PARENT).cast::<Ptr>(),
                                                    )
                                                        as i32)
                                                        != (MOVEMENT_OBJECT as i32)))
                                            {
                                                ffi::online_send_25(this, o_2);
                                            }
                                        }
                                        key if key == (ITEM_OBJECT as i32) => {
                                            let item_2: Ptr = o_2;
                                            if !ffi::item_object_is_held(item_2)
                                                && (ffi::item_object_stuck_in_whom(item_2)
                                                    == 1i32.wrapping_neg())
                                            {
                                                let transform_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let transform = transform_storage.create(|dst| {
                                                    ffi::item_object_get_network_transform(
                                                        dst, item_2,
                                                    );
                                                });
                                                let previous_value_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let previous_value = {
                                                    let tmp_6 =
                                                        std::pin::pin!(Storage::<4>::new(None));
                                                    previous_value_storage.create(|dst| {
                                                        ffi::map_find_12(
                                                            dst,
                                                            this.add(ONLINE_ITEM_STREAM_SENT),
                                                            tmp_6.put(ffi::object_get_id(item_2)),
                                                        );
                                                    })
                                                };
                                                let first: bool = {
                                                    let tmp_7 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    ffi::std_equal_12(
                                                        previous_value,
                                                        tmp_7.create(|dst| {
                                                            ffi::map_end_19(
                                                                dst,
                                                                this.add(ONLINE_ITEM_STREAM_SENT),
                                                            );
                                                        }),
                                                    )
                                                };
                                                if ffi::anonymous_namespace_lich_item_due(
                                                    transform.add(MAT4_ENTRIES),
                                                    if first {
                                                        NULL
                                                    } else {
                                                        ffi::rb_tree_iterator_get_11(previous_value)
                                                            .add(PAIR_SECOND_30)
                                                            .add(ITEM_STREAM_STATE_TRANSFORM)
                                                            .add(MAT4_ENTRIES)
                                                    },
                                                    if first {
                                                        0.0f64
                                                    } else {
                                                        ffi::online_clock_ms()
                                                            - *ffi::rb_tree_iterator_get_11(
                                                                previous_value,
                                                            )
                                                            .add(PAIR_SECOND_30)
                                                            .add(ITEM_STREAM_STATE_SENT_MS)
                                                            .cast::<f64>()
                                                    },
                                                ) {
                                                    ffi::online_send_26(this, item_2);
                                                    {
                                                        let tmp_8 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        let tmp_9 =
                                                            std::pin::pin!(Storage::<72>::new(
                                                                Some(ffi::drop_item_stream_state,)
                                                            ));
                                                        ffi::item_stream_state_assign(
                                                        ffi::map_at_16(this.add(ONLINE_ITEM_STREAM_SENT), tmp_8.put(ffi::object_get_id(item_2))),
                                                         tmp_9.create(|dst|{
                                                            {
                                                                zero_bytes(dst,72);
                                                                ffi::init_mat4(dst.add(ITEM_STREAM_STATE_TRANSFORM), transform);
                                                                *dst.add(ITEM_STREAM_STATE_SENT_MS).cast::<f64>() = ffi::online_clock_ms();
                                                            };
                                                        })
                                                    );
                                                    }
                                                    ffi::atomic_base_next(
                                                        this.add(ONLINE_ITEM_UPDATES_SENT),
                                                    );
                                                } else {
                                                    ffi::atomic_base_next(
                                                        this.add(ONLINE_ITEM_UPDATES_IDLE_SKIPPED),
                                                    );
                                                }
                                            } else {
                                                {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<4>::new(None));
                                                    ffi::map_erase_8(
                                                        this.add(ONLINE_ITEM_STREAM_SENT),
                                                        tmp_10.put(ffi::object_get_id(item_2)),
                                                    );
                                                }
                                            }
                                            break 'choice_5;
                                        }
                                        _ => {}
                                    }
                                }
                                *o_2.add(OBJECT_ONLINE_TRANSFORM_DIRTY).cast::<bool>() = false;
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
            }
        } else {
            if ffi::online_is_client(this) {
                ffi::online_send_pending_item_launches(this, scenegraph);
                static ONCE_LAST_CAMERA_MS: OnceValue<8> = OnceValue::new(None);
                let last_camera_ms = ONCE_LAST_CAMERA_MS.get(|dst| {
                    *dst.cast::<f64>() = -(1.0E+9f64);
                });
                if (ffi::online_clock_ms() - *last_camera_ms.cast::<f64>()) >= 200.0f64 {
                    *last_camera_ms.cast::<f64>() = ffi::online_clock_ms();
                    ffi::online_send_player_camera_state(this);
                }
                // Send input information every frame, we want to make sure we get the latest.
                ffi::online_send_player_input_state(this);
            }
        }
        if is_tick {
            {
                let place = this.add(ONLINE_LAST_UPDATE_WALL_TICKS);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(tick_delta);
            };
        }
        if is_quarter_tick {
            {
                let place = this.add(ONLINE_LAST_QUARTER_UPDATE_WALL_TICKS);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(quarter_tick_delta);
            };
        }
    }
}

// Online::IsLobbyFull
pub(crate) unsafe extern "C" fn online_is_lobby_full(this: Ptr) -> bool {
    unsafe {
        let mut peers: u64 = 0i32 as u64;
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
                );
            });
            peers = view::elements::<152>(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS),
            )
            .len();
        }
        // Overgrowth Online: connections still joining count too (a flood of
        // half-open ones can't go past the limit; connection ids are 8 bits)
        peers >= (254i32 as u64)
    }
}

// Online::AddFreeAvatarsIds
pub(crate) unsafe extern "C" fn online_add_free_avatars_ids(this: Ptr) {
    unsafe {
        ffi::engine_get_avatar_ids(
            ffi::engine_instance(),
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_FREE_AVATARS),
        );
    }
}

// Online::RemoveAllAvatarIds
pub(crate) unsafe extern "C" fn online_remove_all_avatar_ids(this: Ptr) {
    unsafe {
        ffi::vector_clear(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_FREE_AVATARS),
        );
        ffi::vector_clear(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_TAKEN_AVATARS),
        );
    }
}

// Online::RemoveFreeAvatarId
pub(crate) unsafe extern "C" fn online_remove_free_avatar_id(this: Ptr, mut id: u32) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            it_storage.create(|dst| {
                ffi::std_find_3(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_FREE_AVATARS),
                            )
                            .first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_FREE_AVATARS),
                            )
                            .last,
                        );
                    }),
                    (&raw mut id).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(it)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<4>(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_FREE_AVATARS),
                        )
                        .last,
                    );
                }))
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                tmp_5.create(|dst| {
                    ffi::vector_erase_4(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_FREE_AVATARS),
                        tmp_4.create(|dst| {
                            ffi::init_normal_iterator(dst, it);
                        }),
                    );
                });
            }
        }
    }
}

// Online::AddFreeAvatarId
pub(crate) unsafe extern "C" fn online_add_free_avatar_id(this: Ptr, mut id: u32) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            it_storage.create(|dst| {
                ffi::std_find_3(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_TAKEN_AVATARS),
                            )
                            .first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_TAKEN_AVATARS),
                            )
                            .last,
                        );
                    }),
                    (&raw mut id).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(it)
                == view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<4>(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_TAKEN_AVATARS),
                        )
                        .last,
                    );
                }))
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back_3(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_FREE_AVATARS),
                    tmp_4.put(id as i32),
                );
            }
        }
    }
}

pub(crate) unsafe fn online_on_connection_change(
    this: Ptr,
    connection: u8,
    change: crate::network::lobby::Change,
) {
    use crate::network::lobby::Change;
    unsafe {
        let net = this.add(ONLINE_NET);
        if !ffi::online_is_active(this) {
            ffi::transport_close_connection(net, connection, DISCONNECTED);
            return;
        }
        match change {
            Change::Connected { greeted } => {
                ffi::atomic_assign(this.add(ONLINE_DIRECT_ALTERNATIVE), false);
                online_add_peer(this, connection, greeted);
            }
            Change::Disconnected { remote, reason } => {
                let client = ffi::online_is_client(this);
                if !remote
                    && client
                    && ffi::atomic_exchange(this.add(ONLINE_DIRECT_ALTERNATIVE), false)
                {
                    ffi::transport_close_connection(net, connection, DISCONNECTED);
                    ffi::atomic_assign(this.add(ONLINE_RETRY_DIRECT), true);
                    return;
                }
                ffi::online_close_connection(this, connection, reason);
                if !client {
                    return;
                }
                ffi::online_queue_stop_multiplayer(this, true);
                if super::disconnect::unusual(reason) {
                    let (title, message) = super::disconnect::notification(reason, remote);
                    super::host_values::with_string(title, |title| {
                        super::host_values::with_string(message.as_bytes(), |error| {
                            ffi::engine_queue_error_message(ffi::engine_instance(), title, error)
                        })
                    });
                }
            }
        }
    }
}

// Online::StopListening
pub(crate) unsafe extern "C" fn online_stop_listening(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(ONLINE_LISTEN_SOCKETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_set_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_set_end(dst, range1);
            });
            while ffi::std_detail_different_13(begin1, end1) {
                {
                    let socket: Ptr = ffi::node_iterator_star_6(begin1);
                    {
                        ffi::transport_close_listen_socket(
                            this.add(ONLINE_NET),
                            *socket.cast::<u8>(),
                        );
                    }
                }
                ffi::node_iterator_next_6(begin1);
            }
        }
        ffi::unordered_set_clear(this.add(ONLINE_LISTEN_SOCKETS));
    }
}

// Online::NetFrameworkHasFriendInviteOverlay
pub(crate) unsafe extern "C" fn online_net_framework_has_friend_invite_overlay(this: Ptr) -> bool {
    unsafe { ffi::transport_has_friend_invite_overlay(this.add(ONLINE_NET)) }
}

// Online::ActivateGameOverlayInviteDialog
pub(crate) unsafe extern "C" fn online_activate_game_overlay_invite_dialog(this: Ptr) {
    unsafe {
        if !ffi::online_is_active(this) {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 5242)
                    .bytes(b"Attempted to show Game Overlay Invite dialogue while offline!")
                    .newline();
            }
            return;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 5251)
                .bytes(b"Tried opening a game invite overlay, but we haven't compiled in any support for one.")
                .newline();
        }
    }
}

// Online::OpenToFriends

// Overgrowth Online (host, Steam): friends reach us through Steam (P2P), the
// lobby carries the invite and "Join Game"; open from the level's start, so
// friends can join without one (Join a friend)
pub(crate) unsafe extern "C" fn online_open_to_friends(this: Ptr, _overlay: bool) -> bool {
    unsafe {
        if *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() {
            return false;
        }
        false
    }
}

// Online::UpdateFriendPresence

// Overgrowth Online (host, Steam): what friends see in Join a friend: the
// campaign and level, the player count, our mods (they must match)
pub(crate) unsafe extern "C" fn online_update_friend_presence(this: Ptr, _scenegraph: Ptr) {
    unsafe { if *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() {} }
}

// Online::SteamFriendsAvailable

// Overgrowth Online: Join a friend works (Steam runs, we are signed in)
pub(crate) unsafe extern "C" fn online_steam_friends_available(_this: Ptr) -> bool {
    false
}

// Online::FriendGames

// Overgrowth Online: Join a friend (see SteamworksMatchmaking::FriendGames)
pub(crate) unsafe extern "C" fn online_friend_games(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, c_text(c""));
        output
    }
}

// Online::RequestPublicGames

// Overgrowth Online: the server browser (public games of Overgrowth Online)
pub(crate) unsafe extern "C" fn online_request_public_games(_this: Ptr) {
    {}
}

// Online::PublicGames
pub(crate) unsafe extern "C" fn online_public_games(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, c_text(c"none"));
        output
    }
}

// Online::JoinPublicGame
pub(crate) unsafe extern "C" fn online_join_public_game(_this: Ptr, _lobby: Ptr) -> bool {
    false
}

// Online::JoinFriend
pub(crate) unsafe extern "C" fn online_join_friend(_this: Ptr, _steam_id: Ptr) -> bool {
    false
}

// Online::CreateListenSocketIP
pub(crate) unsafe extern "C" fn online_create_listen_socket_ip(this: Ptr, local_address: Ptr) {
    unsafe {
        let mut listen_socket: u8 =
            ffi::transport_create_listen_socket_ip(this.add(ONLINE_NET), local_address);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            tmp.create(|dst| {
                ffi::unordered_set_insert(
                    dst,
                    this.add(ONLINE_LISTEN_SOCKETS),
                    (&raw mut listen_socket).cast::<u8>(),
                );
            });
        }
    }
}

// Online::ConnectP2P
pub(crate) unsafe extern "C" fn online_connect_p2_p(this: Ptr, steam_id: u64) {
    unsafe {
        if !ffi::online_is_active(this) {
            ffi::online_start_multiplayer(this, CLIENT);
            let mut conn_id: u8 = 0u8;
            if (ffi::transport_connect_p2_p(
                this.add(ONLINE_NET),
                steam_id,
                (&raw mut conn_id).cast::<u8>(),
            ) as i32)
                == (false as i32)
            {
                ffi::online_stop_multiplayer(this);
            } else {
                *this.add(ONLINE_PENDING_CONNECTION).cast::<u8>() = conn_id;
                *this.add(ONLINE_HAS_PENDING_CONNECTION).cast::<bool>() = true;
            }
        }
    }
}

// Online::CloseHostBrowser
pub(crate) unsafe extern "C" fn online_close_host_browser(this: Ptr) {
    unsafe {
        ffi::host_directory_close(this.add(ONLINE_NET));
    }
}

// Online::ConnectByIPAddress
pub(crate) unsafe extern "C" fn online_connect_by_ip_address(this: Ptr, address: Ptr) {
    unsafe {
        if ffi::online_is_active(this)
            || !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return;
        }
        ffi::online_start_multiplayer(this, CLIENT);
        ffi::basic_string_assign_2(this.add(ONLINE_DIRECT_ADDRESS), address);
        super::host_directory::start(this.addr(), address);
        ffi::online_update_direct_connection(this);
    }
}

// Online::UpdateDirectConnection
pub(crate) unsafe extern "C" fn online_update_direct_connection(this: Ptr) {
    unsafe {
        use super::host_directory::directory::{self, Route};
        use super::host_values::with_string;
        let mut retry = ffi::atomic_exchange(this.add(ONLINE_RETRY_DIRECT), false);
        loop {
            let route = directory::next(this.addr(), retry);
            if route == Route::Idle {
                return;
            }
            *this.add(ONLINE_HAS_PENDING_CONNECTION).cast::<bool>() = false;
            let Route::Connect { address, more } = route else {
                break;
            };
            ffi::atomic_assign(this.add(ONLINE_DIRECT_ALTERNATIVE), more);
            // Reserve time for another DNS answer within the connecting menu deadline.
            let opened = with_string(address.as_bytes(), |candidate| {
                ffi::transport_connect_by_ip_address(
                    this.add(ONLINE_NET),
                    candidate,
                    this.add(ONLINE_PENDING_CONNECTION),
                    if more { 3000 } else { 0 },
                )
            });
            if opened {
                *this.add(ONLINE_HAS_PENDING_CONNECTION).cast::<bool>() = true;
                return;
            }
            if !more {
                break;
            }
            retry = true;
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::engine_queue_error_message(
                ffi::engine_instance(),
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Connection failed"));
                }),
                tmp_5.create(|dst| {
                    ffi::std_add_5(
                        dst,
                        c_text(c"Could not resolve or connect to "),
                        this.add(ONLINE_DIRECT_ADDRESS),
                    );
                }),
            );
        }
        ffi::online_queue_stop_multiplayer_2(this);
    }
}

// Online::GetBindID
pub(crate) unsafe extern "C" fn online_get_bind_id(this: Ptr, binding_name: Ptr) -> u8 {
    unsafe {
        *(ffi::map_at_17(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_BINDING_ID_MAP),
            binding_name,
        ))
        .cast::<u8>()
    }
}

// Online::AssignBindID
pub(crate) unsafe extern "C" fn online_assign_bind_id(this: Ptr, binding_name: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_13(
                tmp.create(|dst| {
                    ffi::map_find_13(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_BINDING_ID_MAP),
                        binding_name,
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_4(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_BINDING_ID_MAP),
                    );
                }),
            )
        } {
            *(ffi::map_at_17(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_BINDING_ID_MAP),
                binding_name,
            ))
            .cast::<u8>() = ({
                let place = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_BINDING_ID_MAP_COUNTER);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                *place.cast::<u32>()
            } as u8);
            ffi::basic_string_assign_2(
                ffi::map_at_18(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_BINDING_NAME_MAP),
                    ffi::map_at_17(
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_BINDING_ID_MAP),
                        binding_name,
                    ),
                ),
                binding_name,
            );
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"regroup.cpp", 5437)
                    .bytes(b"Binding \x22")
                    .text(binding_name)
                    .bytes(b"\x22 has been assigned multiple times!")
                    .newline();
            }
        }
    }
}

// Online::NetworkDataThread
pub(crate) unsafe extern "C" fn online_network_data_thread(this: Ptr) {
    unsafe {
        screening::mark_socket();
        remote_input::pump(this);
    }
}

// Online::SendMessages
pub(crate) unsafe extern "C" fn online_send_messages(this: Ptr) {
    unsafe {
        ffi::online_send_message_objects(this);
        if ffi::online_is_hosting(this) {
            ffi::online_send_state_messages(this);
        }
    }
}

pub(crate) unsafe fn online_send_message_objects(this: Ptr) {
    unsafe { batch::flush(this) }
}

// Online::HandleConnectionsToBeClosed

// Main thread only (LateUpdate): CloseConnectionImmediate removes the player's
// character from the scene (scripts, GL resources). It used to run on the
// network thread, which crashed the host when a player dropped.
pub(crate) unsafe extern "C" fn online_handle_connections_to_be_closed(this: Ptr) {
    unsafe {
        let todo_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_25)));
        let todo = todo_storage.create(|dst| {
            ffi::init_vector_31(dst);
        });
        {
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(dst, this.add(ONLINE_CLOSE_QUEUE_LOCK));
            });
            while (ffi::queue_empty_2(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED),
            ) as i32)
                == (false as i32)
            {
                ffi::vector_push_back_30(
                    todo,
                    ffi::queue_front_2(
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED),
                    ),
                );
                ffi::queue_pop_2(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED),
                );
            }
        }
        {
            let range1: Ptr = todo;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connection: Ptr = view::cursor(begin1);
                    {
                        ffi::online_close_connection_immediate(
                            this,
                            *connection.add(CONNECTION_TO_BE_CLOSED_CONN_ID).cast::<u8>(),
                            *connection.add(CONNECTION_TO_BE_CLOSED_REASON).cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// NetSimNowMs
pub(crate) unsafe extern "C" fn net_sim_now_ms() -> f64 {
    crate::wall::now().ms()
}

// Online::SendMessageToConnection
pub(crate) unsafe extern "C" fn online_send_message_to_connection(
    this: Ptr,
    conn_id: u8,
    buffer: Ptr,
    bytes: u32,
    reliable: bool,
    flush: bool,
    lane: i32,
) {
    unsafe {
        if !(bytes != 0u32) {
            return;
        }
        let latency: i32 = (ffi::atomic_base_load_2(this.add(ONLINE_NET_SIM_LATENCY_MS)))
            .wrapping_add(ffi::atomic_base_load_2(array_element::<4>(
                this.add(ONLINE_NET_SIM_CONN_LATENCY_MS),
                conn_id as isize,
            )));
        let jitter: i32 = (ffi::atomic_base_load_2(this.add(ONLINE_NET_SIM_JITTER_MS)))
            .wrapping_add(ffi::atomic_base_load_2(array_element::<4>(
                this.add(ONLINE_NET_SIM_CONN_JITTER_MS),
                conn_id as isize,
            )));
        let loss: f32 = ffi::atomic_load_2(this.add(ONLINE_NET_SIM_LOSS));
        if (((latency <= 0i32) && (jitter <= 0i32)) && (loss <= 0.0f32))
            && ffi::deque_empty(this.add(ONLINE_NET_SIM_QUEUE))
        {
            ffi::atomic_base_add_assign(this.add(ONLINE_NET_BYTES_OUT), bytes as u64);
            ffi::atomic_base_next(this.add(ONLINE_NET_MSGS_OUT));
            ffi::transport_send_message_to_connection(
                this.add(ONLINE_NET),
                conn_id,
                buffer,
                bytes,
                reliable,
                flush,
                lane,
            );
            return;
        }
        if (!reliable && (loss > 0.0f32))
            && (((crate::random::draw() as f32) / (2147483647i32 as f32)) < loss)
        {
            ffi::atomic_base_next(this.add(ONLINE_NET_SIM_DROPPED));
            return;
        }
        let mut release: f64 = (ffi::net_sim_now_ms() + (latency as f64))
            + ((if jitter > 0i32 {
                crate::random::draw().wrapping_rem(jitter.wrapping_add(1i32))
            } else {
                0i32
            }) as f64);
        {
            let it_storage = std::pin::pin!(Storage::<32>::new(None));
            let it = it_storage.create(|dst| {
                ffi::deque_rbegin(dst, this.add(ONLINE_NET_SIM_QUEUE));
            });
            'cycle_1: while {
                let tmp = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_22(
                    it,
                    tmp.create(|dst| {
                        ffi::deque_rend(dst, this.add(ONLINE_NET_SIM_QUEUE));
                    }),
                )
            } {
                {
                    if ((*ffi::reverse_iterator_get(it)
                        .add(DELAYED_SEND_CONN_ID)
                        .cast::<u8>() as i32)
                        == (conn_id as i32))
                        && (*ffi::reverse_iterator_get(it)
                            .add(DELAYED_SEND_LANE)
                            .cast::<i32>()
                            == lane)
                    {
                        release = *(ffi::std_max_3(
                            (&raw mut release).cast::<u8>(),
                            ffi::reverse_iterator_get(it).add(DELAYED_SEND_RELEASE_MS),
                        ))
                        .cast::<f64>();
                        break 'cycle_1;
                    }
                }
                ffi::reverse_iterator_next(it);
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_delayed_send)));
            ffi::deque_push_back(
                this.add(ONLINE_NET_SIM_QUEUE),
                tmp_2.create(|dst| {
                    {
                        zero_bytes(dst, 56);
                        *dst.add(DELAYED_SEND_CONN_ID).cast::<u8>() = conn_id;
                        ffi::init_vector_32(
                            dst.add(DELAYED_SEND_DATA),
                            buffer,
                            buffer.wrapping_offset(bytes as isize),
                        );
                        *dst.add(DELAYED_SEND_RELIABLE).cast::<bool>() = reliable;
                        *dst.add(DELAYED_SEND_RELEASE_MS).cast::<f64>() = release;
                        *dst.add(DELAYED_SEND_LANE).cast::<i32>() = lane;
                    };
                }),
            );
        }
    }
}

// Online::FlushDelayedSends
pub(crate) unsafe extern "C" fn online_flush_delayed_sends(this: Ptr) {
    unsafe {
        if ffi::deque_empty(this.add(ONLINE_NET_SIM_QUEUE)) {
            return;
        }
        let now: f64 = ffi::net_sim_now_ms();
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let it_storage = std::pin::pin!(Storage::<32>::new(None));
            let it = it_storage.create(|dst| {
                ffi::deque_begin(dst, this.add(ONLINE_NET_SIM_QUEUE));
            });
            while {
                let tmp = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_23(
                    it,
                    tmp.create(|dst| {
                        ffi::deque_end(dst, this.add(ONLINE_NET_SIM_QUEUE));
                    }),
                )
            } {
                'body_1: {
                    if *ffi::deque_iterator_get(it)
                        .add(DELAYED_SEND_RELEASE_MS)
                        .cast::<f64>()
                        > now
                    {
                        ffi::deque_iterator_next(it);
                        break 'body_1;
                    }
                    let mut connected: bool = false;
                    {
                        let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CONNECTED_PEERS);
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<152>(range2).first);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<152>(range2).last);
                        });
                        while view::cursor(begin2) != view::cursor(end2) {
                            {
                                let peer: Ptr = view::cursor(begin2);
                                {
                                    connected = connected
                                        || ((*peer.add(PEER_CONN_ID).cast::<u8>() as i32)
                                            == (*ffi::deque_iterator_get(it)
                                                .add(DELAYED_SEND_CONN_ID)
                                                .cast::<u8>()
                                                as i32));
                                }
                            }
                            view::advance_cursor(begin2, 152);
                        }
                    }
                    if connected {
                        ffi::atomic_base_add_assign(
                            this.add(ONLINE_NET_BYTES_OUT),
                            view::elements::<1>(ffi::deque_iterator_get(it).add(DELAYED_SEND_DATA))
                                .len(),
                        );
                        ffi::atomic_base_next(this.add(ONLINE_NET_MSGS_OUT));
                        ffi::transport_send_message_to_connection(
                            this.add(ONLINE_NET),
                            *ffi::deque_iterator_get(it)
                                .add(DELAYED_SEND_CONN_ID)
                                .cast::<u8>(),
                            view::elements::<1>(ffi::deque_iterator_get(it).add(DELAYED_SEND_DATA))
                                .first,
                            view::elements::<1>(ffi::deque_iterator_get(it).add(DELAYED_SEND_DATA))
                                .len() as u32,
                            *ffi::deque_iterator_get(it)
                                .add(DELAYED_SEND_RELIABLE)
                                .cast::<bool>(),
                            true,
                            *ffi::deque_iterator_get(it)
                                .add(DELAYED_SEND_LANE)
                                .cast::<i32>(),
                        );
                    }
                    {
                        let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<32>::new(None));
                        ffi::deque_iterator_assign(
                            it,
                            tmp_3.create(|dst| {
                                ffi::deque_erase(
                                    dst,
                                    this.add(ONLINE_NET_SIM_QUEUE),
                                    tmp_2.create(|dst| {
                                        ffi::init_deque_iterator(dst, it);
                                    }),
                                );
                            }),
                        );
                    }
                }
            }
        }
    }
}

// Online::SendStateMessages
pub(crate) unsafe extern "C" fn online_send_state_messages(this: Ptr) {
    unsafe {
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage.create(|dst| {
            ffi::init_lock_guard(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_CONNECTED_PEERS_LOCK),
            );
        });
        {
            let range1: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CONNECTED_PEERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<152>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let conn: Ptr = view::cursor(begin1);
                    {
                        if *conn.add(PEER_SHOULD_SEND_STATE_MESSAGES).cast::<bool>() {
                            {
                                let guard_2_storage =
                                    std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
                                let _guard_2 = guard_2_storage.create(|dst| {
                                    ffi::init_lock_guard(
                                        dst,
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_STATE_PACKAGES_LOCK),
                                    );
                                });
                                {
                                    let range3: Ptr =
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_STATE_PACKAGES);
                                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin3 = begin3_storage.create(|dst| {
                                        ffi::unordered_map_begin_6(dst, range3);
                                    });
                                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end3 = end3_storage.create(|dst| {
                                        ffi::unordered_map_end_13(dst, range3);
                                    });
                                    while ffi::std_detail_different_14(begin3, end3) {
                                        {
                                            let package: Ptr = ffi::node_iterator_star_7(begin3);
                                            {
                                                {
                                                    let tmp = std::pin::pin!(Storage::<24>::new(
                                                        Some(ffi::drop_vector_11,)
                                                    ));
                                                    ffi::online_send_to_7(
                                                        this,
                                                        *conn.add(PEER_CONN_ID).cast::<u8>(),
                                                        *package.add(PAIR_FIRST_22).cast::<i32>(),
                                                        tmp.create(|dst| {
                                                            ffi::init_vector_33(
                                                                dst,
                                                                package
                                                                    .add(PAIR_SECOND_31)
                                                                    .add(ANGEL_SCRIPT_UPDATE_DATA),
                                                            );
                                                        }),
                                                        true,
                                                    );
                                                }
                                            }
                                        }
                                        ffi::node_iterator_next_7(begin3);
                                    }
                                }
                            }
                            *conn.add(PEER_SHOULD_SEND_STATE_MESSAGES).cast::<bool>() = false;
                        }
                    }
                }
                view::advance_cursor(begin1, 152);
            }
        }
    }
}

// Online::CheckNewMessages
pub(crate) unsafe extern "C" fn online_check_new_messages(this: Ptr) -> i32 {
    // A bounded receive never blocks on I/O. Packet storage is owned by
    // this loop, including throughout any early return or script callback.
    unsafe {
        let session = this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _guard = guard_storage
            .create(|p| ffi::init_lock_guard(p, session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK)));
        let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
        let mut batch = compression::Batch::default();
        let mut received = 0;
        for n in 0..peers.len() {
            let peer = peers.get(n);
            let conn = peer.add(PEER_CONN_ID).read();
            let player = peer.add(PEER_PEER_ID).read();
            for _ in 0..1024 {
                let Some(packet) = crate::network::lobby::receive(this.add(ONLINE_NET), conn)
                else {
                    break;
                };
                received += 1;
                ffi::atomic_base_add_assign(this.add(ONLINE_NET_BYTES_IN), packet.len() as u64);
                ffi::atomic_base_next(this.add(ONLINE_NET_MSGS_IN));
                if screening::intercept(player, &packet) {
                    continue;
                }
                let Some(data) = batch.unpack(&packet) else {
                    malformed(this, player);
                    continue;
                };
                let Some((tag, body)) = wire::document::packet(data, PacketKind::COUNT as u16)
                else {
                    malformed(this, player);
                    continue;
                };
                // Copy the decoded fields into their owning slot while the
                // decompression buffer is borrowed. Only its handle is queued.
                let owned = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_online_message_ref)));
                let incoming = owned.create(|dst| {
                    ffi::online_message_handler_template_deserialize(
                        dst,
                        ffi::global_message_handler(),
                        tag,
                        body,
                    );
                });
                let incoming_guard = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
                let _incoming = incoming_guard.create(|p| {
                    ffi::init_lock_guard(p, session.add(ONLINE_SESSION_INCOMING_MESSAGES_LOCK))
                });
                let message = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_incoming_message)));
                ffi::vector_push_back_31(
                    session.add(ONLINE_SESSION_INCOMING_MESSAGES),
                    message.create(|dst| {
                        zero_bytes(dst, 8);
                        dst.add(INCOMING_MESSAGE_FROM).write(player);
                        ffi::init_online_message_ref(dst.add(INCOMING_MESSAGE_MESSAGE), incoming);
                    }),
                );
            }
        }
        received
    }
}

unsafe fn malformed(this: Ptr, peer: u8) {
    let count = unsafe { &mut *this.add(ONLINE_NET_MALFORMED).cast::<u64>() };
    if count.is_multiple_of(100) {
        eprintln!("Dropped a malformed packet from peer {peer}");
    }
    *count = count.wrapping_add(1);
}

// Online::GetPeerTransportPing
pub(crate) unsafe extern "C" fn online_get_peer_transport_ping(this: Ptr, conn_id: u8) -> i32 {
    unsafe {
        let status_storage = std::pin::pin!(Storage::<56>::new(None));
        let status = status_storage.create(|dst| {
            zero_bytes(dst, 56);
        });
        ffi::transport_get_connection_status(this.add(ONLINE_NET), conn_id, status);
        *status.add(CONNECTION_STATUS_MS_PING).cast::<i32>()
    }
}

// Only for main-thread rollback at the simulation barrier.
pub(super) unsafe fn checkpoint_session() -> Ptr {
    unsafe { ffi::online_instance() }
}

pub(crate) unsafe fn share_created_objects(online: Ptr) -> bool {
    unsafe {
        online_is_hosting(online)
            && (online.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>().read()
                || !online.add(ONLINE_LOADING).cast::<bool>().read())
    }
}

pub(crate) unsafe fn share_sound(online: Ptr) -> bool {
    unsafe {
        online_is_active(online) && online.add(ONLINE_OWNED_SCRIPT_DEPTH).cast::<i32>().read() > 0
    }
}

// Opposite spectator requests cancel each other before the fixed update.
pub(crate) unsafe extern "C" fn spectate_next(this: Ptr) {
    unsafe {
        this.add(ONLINE_SPECTATE_NEXT).write(1);
        this.add(ONLINE_SPECTATE_PREVIOUS).write(0);
    }
}

pub(crate) unsafe extern "C" fn spectate_previous(this: Ptr) {
    unsafe {
        this.add(ONLINE_SPECTATE_NEXT).write(0);
        this.add(ONLINE_SPECTATE_PREVIOUS).write(1);
    }
}

// Have the next avatar pass restore the player's own appearance after the
// Arena randomizer finishes. The string is an application cache key.
pub(crate) unsafe extern "C" fn restore_own_character(this: Ptr) {
    unsafe { crate::text::clear(this.add(ONLINE_OWN_CHARACTER_APPLIED)) }
}

pub(crate) unsafe extern "C" fn edit_rebaseline_pending(this: Ptr) -> bool {
    unsafe { this.add(ONLINE_REBASELINE_AT_MS).cast::<f64>().read() >= 0. }
}

pub(crate) unsafe extern "C" fn autosave_soon(this: Ptr) {
    unsafe {
        this.add(ONLINE_LAST_AUTOSAVE_MS).cast::<f64>().write(-1e9);
        this.add(ONLINE_AUTOSAVE_MARK).cast::<i32>().write(-1);
    }
}
