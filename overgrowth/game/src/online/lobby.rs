//! Online/lobby from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/lobby.rs"]
mod ffi;

const CAMPAIGN_MATCH_SETTINGS: [&std::ffi::CStr; 11] = [
    c"game_difficulty",
    c"global_time_scale_mult",
    c"tutorials",
    c"campaign_mp_scaling",
    c"difficulty_scaling",
    c"campaign_ai_scaling",
    c"campaign_ai_scaling_rate",
    c"campaign_armor_scaling",
    c"campaign_weapon_scaling",
    c"armor_localized",
    c"oo_arena_random",
];

const MIGRATION_MATCH_SETTINGS: [&std::ffi::CStr; 13] = [
    c"oo_arena_bots",
    c"oo_arena_random",
    c"oo_public_game",
    c"game_difficulty",
    c"global_time_scale_mult",
    c"tutorials",
    c"campaign_mp_scaling",
    c"difficulty_scaling",
    c"campaign_ai_scaling",
    c"campaign_ai_scaling_rate",
    c"campaign_armor_scaling",
    c"campaign_weapon_scaling",
    c"armor_localized",
];

thread_local! {
    // Identity only. The lobby resets both markers when releasing a scene.
    static NATURAL_TEAM_GRAPH: std::cell::Cell<Ptr> = const { std::cell::Cell::new(NULL) };
    static APPEARANCE_GRAPH: std::cell::Cell<Ptr> = const { std::cell::Cell::new(NULL) };
}

use crate::online::races;
pub(crate) mod party;
pub(crate) mod team_changes;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const LOBBY_TEXT_PTR: usize = 0;
const LOBBY_TEXT_LEN: usize = 8;
const LOBBY_SINK_CTX: usize = 0;
const LOBBY_SINK_EMIT: usize = 8;
pub(crate) const STATE_HOST: usize = 0;
pub(crate) const STATE_LEADERS: usize = 8;
pub(crate) const PAIR_SECOND: usize = 4;
const PAIR_FIRST: usize = 0;
pub(crate) const ROSTER_SNAPSHOT_SLOTS: usize = 0;
pub(crate) const PAIR_SECOND_2: usize = 8;
const SLOT_VIEW_ID: usize = 0;
pub(crate) const PAIR_FIRST_2: usize = 0;
const SLOT_VIEW_ORDER: usize = 4;
pub(crate) const LOBBY_SLOT_ORDER: usize = 4;
const SLOT_VIEW_TEAM: usize = 8;
pub(crate) const LOBBY_SLOT_TEAM: usize = 72;
const SLOT_VIEW_NEXT_TEAM: usize = 12;
pub(crate) const LOBBY_SLOT_NEXT_TEAM: usize = 80;
const SLOT_VIEW_DIFFICULTY: usize = 16;
pub(crate) const LOBBY_SLOT_BOT_DIFFICULTY: usize = 96;
const SLOT_VIEW_STYLE: usize = 20;
pub(crate) const LOBBY_SLOT_BOT_AI: usize = 92;
const SLOT_VIEW_RESERVED: usize = 24;
pub(crate) const LOBBY_SLOT_TEAM_RESERVED: usize = 76;
const SLOT_VIEW_BOT: usize = 25;
pub(crate) const LOBBY_SLOT_IS_BOT: usize = 89;
const SLOT_VIEW_UID: usize = 32;
pub(crate) const LOBBY_SLOT_UID: usize = 8;
const SLOT_VIEW_NAME: usize = 48;
pub(crate) const LOBBY_SLOT_NAME: usize = 40;
pub(crate) const ROSTER_SNAPSHOT_PLAYERS: usize = 24;
pub(crate) const ONLINE_SESSION_PLAYER_STATES: usize = 448;
pub(crate) const PAIR_SECOND_3: usize = 8;
pub(crate) const PLAYER_STATE_PEER_ID: usize = 4;
pub(crate) const PAIR_FIRST_3: usize = 0;
pub(crate) const PLAYER_STATE_LOCAL_INDEX: usize = 8;
pub(crate) const PLAYER_STATE_TEAM: usize = 12;
pub(crate) const PLAYER_STATE_OBJECT_ID: usize = 56;
pub(crate) const PLAYER_STATE_SCREEN: usize = 16;
pub(crate) const PLAYER_STATE_IS_BOT: usize = 21;
pub(crate) const PLAYER_STATE_CONNECTED: usize = 20;
pub(crate) const PLAYER_STATE_PLAYERNAME: usize = 24;
const LOBBY_ROSTER_SLOTS: usize = 0;
const LOBBY_ROSTER_PLAYERS: usize = 16;
const MEMBER_INFO_ID: usize = 0;
const MEMBER_INFO_PEER: usize = 4;
const MEMBER_INFO_HUMAN: usize = 5;
const MEMBER_INFO_BOT: usize = 6;
const MEMBER_INFO_OPEN: usize = 7;
const MEMBER_INFO_LEADER: usize = 8;
const MEMBER_INFO_HOST: usize = 9;
const ACCESS_INFO_ACTOR: usize = 0;
const ACCESS_INFO_TARGET: usize = 12;
const ACCESS_INFO_ACTIVE: usize = 24;
const ACCESS_INFO_WAITING: usize = 25;
const ACCESS_INFO_MIGRATING: usize = 26;
const ACCESS_INFO_HOST_TEAMS: usize = 27;
const ACCESS_INFO_TEAM_MODE: usize = 28;
const ACCESS_INFO_TEAM_CHANGE: usize = 32;
const LOBBY_SLOT_ID: usize = 0;
const STAGED_LOBBY_SLOTS: usize = 8;
const STAGED_LOBBY_PLAYERS: usize = 16;
const PLAYER_STATE_CAMERA_ID: usize = 68;
const PLAYER_STATE_CONTROLLER_ID: usize = 64;
const STAGED_LOBBY_CURRENT: usize = 0;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const MOVEMENT_OBJECT_RIG_CHARACTER_PATH: usize = 2120;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const MOVEMENT_OBJECT_PROFILE_OUTFIT: usize = 2072;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const CAMERA_M_CAMERA_OBJECT: usize = 1240;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_LOCAL_PLAYER_ID: usize = 0;
const ONLINE_LOBBY_SLOTS: usize = 6936;
const ONLINE_LOBBY_AUTHORITY: usize = 6600;
const ONLINE_LOCAL_LOBBY_PROFILES: usize = 6552;
const ONLINE_MIGRATION_SAVED_PLAYERS: usize = 6656;
const ONLINE_CAMPAIGN_MAIN_PLAYER_ID: usize = 6580;
const ONLINE_LOBBY_FORCE_TEAMS: usize = 6597;
const ONLINE_CAMPAIGN_MAIN_AVATAR_ID: usize = 6584;
const LOCAL_LOBBY_PROFILE_NAME: usize = 0;
const LOCAL_LOBBY_PROFILE_SCREEN: usize = 32;
const ONLINE_LOBBY_WAITING: usize = 6576;
const ONLINE_MODE: usize = 4017;
const ONLINE_SINGLE_PLAYER_RUN: usize = 6578;
const ONLINE_SINGLE_PLAYER_SETUP: usize = 6577;
const ONLINE_LOBBY_MODE: usize = 6824;
const ONLINE_LOBBY_CAMPAIGN: usize = 6856;
const ONLINE_LOBBY_MAP: usize = 6888;
const ONLINE_LOBBY_LAYOUT: usize = 6920;
const ONLINE_LOBBY_HONOUR_MODE: usize = 6596;
const ONLINE_LOBBY_ALLOW_ALL_PAUSE: usize = 6589;
const ONLINE_LOBBY_BUILD: usize = 6816;
const ONLINE_LOBBY_HOST_CONTROLS_TEAMS: usize = 6598;
pub(super) const ONLINE_MODE_SETTINGS: usize = 5832;
pub(super) const ONLINE_LOBBY_VARIANTS: usize = 5880;
const SCENE_GRAPH_LEVEL: usize = 40;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const ONLINE_LOCAL_ONLY_SESSION: usize = 6579;
const ONLINE_LOADING: usize = 4036;
const ONLINE_LOBBY_START_PENDING: usize = 6588;
const ONLINE_CAMPAIGN_ID: usize = 2696;
const ONLINE_LEVEL_NAME: usize = 2624;
const ONLINE_MODE_TEAMS: usize = 6760;
const ONLINE_LOBBY_AUTO_ADMISSION: usize = 6984;
const ONLINE_LOBBY_ALLOW_LATECOMERS: usize = 6985;
const ONLINE_NEXT_LOCAL_PLAYER_ID: usize = 6928;
const JOIN_REQUEST_NAMES: usize = 0;
const JOIN_REQUEST_SCREENS: usize = 16;
const JOIN_REQUEST_PEER: usize = 32;
const JOIN_REQUEST_WAITING: usize = 33;
const JOIN_REQUEST_LATE: usize = 34;
const JOIN_REQUEST_AUTOMATIC: usize = 35;
const JOIN_REQUEST_ARENA: usize = 36;
const JOIN_REQUEST_DEFAULT_TEAM: usize = 40;
const ONLINE_SESSION_FREE_AVATARS: usize = 792;
const ONLINE_SESSION_TAKEN_AVATARS: usize = 816;
const LOBBY_SLOT_SWITCHING_BODY: usize = 84;
const LOBBY_SLOT_OBSERVED_DOWN: usize = 88;
const SLOT_META_HOST: usize = 0;
const SLOT_META_NEXT: usize = 4;
const SLOT_META_STYLE: usize = 8;
const ONLINE_LOBBY_AI_STYLE: usize = 6592;
const SLOT_META_AUTOMATIC: usize = 12;
const SLOT_META_LATE: usize = 13;
const ONLINE_SESSION_PLAYER_INPUTS: usize = 504;
const SESSION_CONTRACT_RULES: usize = 144;
const PAIR_SECOND_4: usize = 32;
const ONLINE_REMOTE_LOBBY_SAVE_SLOT: usize = 6924;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const PAIR_FIRST_4: usize = 0;
const PAIR_SECOND_5: usize = 4;
const ONLINE_TIME_FROZEN: usize = 4480;
const CONFIG_MAP: usize = 0;
const CONFIG_VAL_DATA: usize = 0;
const ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH: usize = 4120;
const ONLINE_MIGRATION_SAVED_AUTHORITY: usize = 6704;
const ONLINE_COOP_CUTSCENE_PLAYERS: usize = 6072;
const ONLINE_COOP_HIDDEN: usize = 6048;
const ONLINE_SESSION_CONNECTED_PEERS: usize = 208;
const PEER_PEER_ID: usize = 0;
const PEER_CONN_ID: usize = 1;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const ONLINE_MENU_PAUSERS: usize = 4432;
const ONLINE_BUILD_SESSION: usize = 4808;
const ONLINE_BUILD_ON_LOAD: usize = 4752;
const ONLINE_PRELOADED_LEVEL: usize = 2656;
const ONLINE_PRELOAD_LOADED: usize = 2688;
const ONLINE_OWN_CHARACTER_APPLIED: usize = 6504;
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
const ONLINE_CLIENT_PLAYER_KEY_STATES: usize = 4216;
const ONLINE_LAST_SAFE_GROUND: usize = 6184;
const ONLINE_COOP_CUTSCENE: usize = 6041;
const ONLINE_REMOTE_CUTSCENE_ACTIVE: usize = 6040;
const ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES: usize = 8;
const ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES: usize = 88;
const ONLINE_SESSION_STATE_PACKAGES_LOCK: usize = 288;
const ONLINE_SESSION_STATE_PACKAGES: usize = 328;
const ONLINE_SCRIPT_API_OUTGOING: usize = 4280;
const ONLINE_SCRIPT_API_DELIVERIES: usize = 4304;
const ONLINE_SESSION_OUTGOING_MESSAGES_LOCK: usize = 560;
const ONLINE_MESSAGE_BASE_CAT: usize = 4;
const ONLINE_SESSION_OUTGOING_MESSAGES: usize = 600;
const OUTGOING_MESSAGE_MESSAGE: usize = 4;
const ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES: usize = 624;
const ONLINE_SESSION_CLIENT_CONNECTION_MANAGER: usize = 232;
const VEC3_ENTRIES: usize = 0;
const LABELED_COLOR_LABEL: usize = 0;
const LABELED_COLOR_COLOR: usize = 32;
const MOVEMENT_OBJECT_CHARACTER_PATH: usize = 856;
const MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER: usize = 968;
pub(super) const SELECTED_VARIANT_NAME: usize = 0;
pub(super) const SELECTED_VARIANT_DESCRIPTION: usize = 32;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_6: usize = 4;
const CAMPAIGN_LEVELS: usize = 928;
const LEVEL_PATH: usize = 355;
const LEVEL_ID: usize = 0;
const ENGINE_SAVE_FILE: usize = 256;
const ONLINE_DIRECT_ADDRESS: usize = 6272;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT: u32 = 21u32;
const PROMOTE_HOST: u32 = 0u32;
const PROMOTE_LEADER: u32 = 1u32;
const NO_MULTIPLAYER: u8 = 0u8;
const ORIGINAL: u32 = 0u32;
const K_ENGINE_LEVEL_STATE: u32 = 1u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const K_IN_GAME: u32 = 0u32;
const HOST: u8 = 1u8;
const LOBBY: i32 = 0i32;
const MODE: i32 = 1i32;
const INSANE: i32 = 5;
const PV_P: i32 = 3i32;
const PV_P_WEAPONS: u32 = 3u32;
const NETWORK: i32 = 0i32;
const OBJECT_VALUE: u32 = 7u32;
const ARRAY_VALUE: u32 = 6u32;
const HANDOFF: i32 = 2i32;
const RENAME_MEMBER: u32 = 2u32;
const SET_TEAM: u32 = 4u32;
const REMOVE_MEMBER: u32 = 3u32;
const DISCONNECTED: i32 = 1001i32;
const LEVEL_PERSISTENT: i32 = 2i32;
const LEVEL_TRANSIENT: i32 = 1i32;
const K_ANY_PATH: u32 = 31u32;

// (anonymous namespace)::Encode
unsafe fn anonymous_namespace_encode(output: Ptr, value: Ptr) -> Ptr {
    unsafe {
        {
            ffi::fast_writer_write(output, value);
            output
        }
    }
}

// (anonymous namespace)::LobbyText::LobbyText
pub(crate) unsafe extern "C" fn initialize_lobby_text_lobby_text(this: Ptr, s: Ptr) {
    unsafe {
        *this.add(LOBBY_TEXT_PTR).cast::<Ptr>() = view::characters(s).first;
        *this.add(LOBBY_TEXT_LEN).cast::<u64>() = view::characters(s).len();
    }
}

// (anonymous namespace)::LobbyText::str
unsafe fn lobby_text_str(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        (if *this.add(LOBBY_TEXT_LEN).cast::<u64>() != 0u64 {
            ffi::init_basic_string(
                output,
                *this.add(LOBBY_TEXT_PTR).cast::<Ptr>(),
                *this.add(LOBBY_TEXT_LEN).cast::<u64>(),
            )
        } else {
            ffi::init_basic_string_2(output)
        });
        output
    }
}

// (anonymous namespace)::StringSink
pub(crate) unsafe extern "C" fn anonymous_namespace_string_sink(output: Ptr, text: Ptr) -> Ptr {
    unsafe {
        {
            let _tmp = std::pin::pin!(Storage::<1>::new(None));
            {
                zero_bytes(output, 16);
                *output.add(LOBBY_SINK_CTX).cast::<Ptr>() = text;
                *output.add(LOBBY_SINK_EMIT).cast::<Ptr>() =
                    ffi::pointer_anonymous_namespace_string_sink_callback();
            };
            output
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_string_sink_callback(
    _environment: Ptr,
    p: Ptr,
    v: Ptr,
) {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    p,
                    tmp.create(|dst| {
                        lobby_text_str(dst, v);
                    }),
                );
            }
        }
    }
}

// (anonymous namespace)::RosterSnapshot::view
pub(crate) unsafe extern "C" fn roster_snapshot_view(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 32);
            ffi::init_lobby_span(
                output.add(LOBBY_ROSTER_SLOTS),
                this.add(ROSTER_SNAPSHOT_SLOTS),
            );
            ffi::init_lobby_span_2(
                output.add(LOBBY_ROSTER_PLAYERS),
                this.add(ROSTER_SNAPSHOT_PLAYERS),
            );
        };
        output
    }
}

// (anonymous namespace)::Member
pub(crate) unsafe extern "C" fn anonymous_namespace_member(
    output: Ptr,
    session: Ptr,
    slots: Ptr,
    roles: Ptr,
    mut id: u32,
) -> Ptr {
    unsafe {
        let info_storage = std::pin::pin!(Storage::<12>::new(None));
        let info = info_storage.create(|dst| {
            {
                zero_bytes(dst, 12);
                *dst.add(MEMBER_INFO_ID).cast::<u32>() = id;
                *dst.add(MEMBER_INFO_PEER).cast::<u8>() = 255i32 as u8;
                *dst.add(MEMBER_INFO_HUMAN).cast::<bool>() = false;
                *dst.add(MEMBER_INFO_BOT).cast::<bool>() = false;
                *dst.add(MEMBER_INFO_OPEN).cast::<bool>() = false;
                *dst.add(MEMBER_INFO_LEADER).cast::<bool>() = false;
                *dst.add(MEMBER_INFO_HOST).cast::<bool>() =
                    (id == *roles.add(STATE_HOST).cast::<u32>()) && (id != 4294967295u32);
            };
        });
        if session.is_null() {
            copy_bytes(info, output, 12);
            return output;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find(
                dst,
                session.add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal(
                it,
                tmp.create(|dst| {
                    ffi::unordered_map_end(dst, session.add(ONLINE_SESSION_PLAYER_STATES));
                }),
            )
        } {
            *info.add(MEMBER_INFO_OPEN).cast::<bool>() =
                ffi::map_count_2(slots, (&raw mut id).cast::<u8>()) != (0i32 as u64);
            copy_bytes(info, output, 12);
            return output;
        }
        *info.add(MEMBER_INFO_PEER).cast::<u8>() = *ffi::node_const_iterator_get(it)
            .add(PAIR_SECOND_3)
            .add(PLAYER_STATE_PEER_ID)
            .cast::<u8>();
        *info.add(MEMBER_INFO_BOT).cast::<bool>() = *ffi::node_const_iterator_get(it)
            .add(PAIR_SECOND_3)
            .add(PLAYER_STATE_IS_BOT)
            .cast::<bool>();
        *info.add(MEMBER_INFO_HUMAN).cast::<bool>() = !(*info.add(MEMBER_INFO_BOT).cast::<bool>());
        *info.add(MEMBER_INFO_LEADER).cast::<bool>() =
            (*info.add(MEMBER_INFO_HUMAN).cast::<bool>()
                && (ffi::map_count(roles.add(STATE_LEADERS), info.add(MEMBER_INFO_PEER)) != 0u64))
                && (*(ffi::map_at_2(roles.add(STATE_LEADERS), info.add(MEMBER_INFO_PEER)))
                    .cast::<u32>()
                    == id);
        copy_bytes(info, output, 12);
        output
    }
}

// (anonymous namespace)::Allowed
pub(crate) unsafe extern "C" fn anonymous_namespace_allowed(
    action: u32,
    session: Ptr,
    slots: Ptr,
    roles: Ptr,
    actor: u32,
    target: u32,
    active: bool,
    waiting: bool,
    migrating: bool,
    host_teams: bool,
    team_mode: bool,
    team_change: i32,
) -> bool {
    unsafe {
        if session.is_null() {
            return false;
        }
        let info_storage = std::pin::pin!(Storage::<36>::new(None));
        let info = info_storage.create(|dst| {
            {
                zero_bytes(dst, 36);
                ffi::anonymous_namespace_member(
                    dst.add(ACCESS_INFO_ACTOR),
                    session,
                    slots,
                    roles,
                    actor,
                );
                ffi::anonymous_namespace_member(
                    dst.add(ACCESS_INFO_TARGET),
                    session,
                    slots,
                    roles,
                    target,
                );
                *dst.add(ACCESS_INFO_ACTIVE).cast::<bool>() = active;
                *dst.add(ACCESS_INFO_WAITING).cast::<bool>() = waiting;
                *dst.add(ACCESS_INFO_MIGRATING).cast::<bool>() = migrating;
                *dst.add(ACCESS_INFO_HOST_TEAMS).cast::<bool>() = host_teams;
                *dst.add(ACCESS_INFO_TEAM_MODE).cast::<bool>() = team_mode;
                *dst.add(ACCESS_INFO_TEAM_CHANGE).cast::<i32>() = team_change;
            };
        });
        ffi::anonymous_namespace_lich_lobby_allowed(info, action as i32) != 0i32
    }
}

// (anonymous namespace)::NameOrDefault
unsafe fn anonymous_namespace_name_or_default(output: Ptr, name: Ptr, index: u32) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_name(
                tmp.create(|dst| {
                    ffi::init_lobby_text(dst, name);
                }),
                index,
                tmp_2.create(|dst| {
                    ffi::anonymous_namespace_string_sink(dst, result_2);
                }),
            );
        }
        ffi::init_basic_string_3(output, result_2);
        output
    }
}

// (anonymous namespace)::NewSlotUID
unsafe fn anonymous_namespace_new_slot_uid(output: Ptr, id: u32) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_uid(
                id,
                tmp.create(|dst| {
                    ffi::anonymous_namespace_string_sink(dst, result_2);
                }),
            );
        }
        ffi::init_basic_string_3(output, result_2);
        output
    }
}

// (anonymous namespace)::TeamChoiceLimit
pub(crate) unsafe extern "C" fn anonymous_namespace_team_choice_limit(slots: Ptr) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_team_limit(tmp_2.create(|dst| {
                ffi::init_lobby_span(
                    dst,
                    (tmp.create(|dst| {
                        ffi::init_roster_snapshot(dst, NULL, slots);
                    }))
                    .add(ROSTER_SNAPSHOT_SLOTS),
                );
            }))
        }
    }
}

// (anonymous namespace)::SetSlot
pub(crate) unsafe extern "C" fn anonymous_namespace_set_slot(slot_2: Ptr, v: Ptr) {
    unsafe {
        *slot_2.add(LOBBY_SLOT_ID).cast::<u32>() = *v.add(SLOT_VIEW_ID).cast::<u32>();
        *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>() = *v.add(SLOT_VIEW_ORDER).cast::<u32>();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                slot_2.add(LOBBY_SLOT_UID),
                tmp.create(|dst| {
                    lobby_text_str(dst, v.add(SLOT_VIEW_UID));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                slot_2.add(LOBBY_SLOT_NAME),
                tmp_2.create(|dst| {
                    lobby_text_str(dst, v.add(SLOT_VIEW_NAME));
                }),
            );
        }
        *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() = *v.add(SLOT_VIEW_TEAM).cast::<i32>();
        *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = *v.add(SLOT_VIEW_NEXT_TEAM).cast::<i32>();
        *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = *v.add(SLOT_VIEW_BOT).cast::<bool>();
        *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>() =
            *v.add(SLOT_VIEW_RESERVED).cast::<bool>();
        *slot_2.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>() =
            *v.add(SLOT_VIEW_DIFFICULTY).cast::<i32>();
        *slot_2.add(LOBBY_SLOT_BOT_AI).cast::<i32>() = *v.add(SLOT_VIEW_STYLE).cast::<i32>();
    }
}

// (anonymous namespace)::PutSlot
pub(crate) unsafe extern "C" fn anonymous_namespace_put_slot(ctx: Ptr, v: Ptr, _n: u32) {
    unsafe {
        ffi::anonymous_namespace_set_slot(ffi::map_at_3(ctx, v.add(SLOT_VIEW_ID)), v);
    }
}

// (anonymous namespace)::DecodeSlotDefinitions
pub(crate) unsafe extern "C" fn anonymous_namespace_decode_slot_definitions(
    data: Ptr,
    slots: Ptr,
    next: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_decode(
                tmp_2.create(|dst| {
                    ffi::init_lobby_text(
                        dst,
                        tmp.create(|dst| {
                            anonymous_namespace_encode(dst, data);
                        }),
                    );
                }),
                next,
                slots,
                self::anonymous_namespace_put_slot as *const () as Ptr,
            ) != 0i32
        }
    }
}

// (anonymous namespace)::PutStaged
pub(crate) unsafe extern "C" fn anonymous_namespace_put_staged(ctx: Ptr, v: Ptr, mut owner: u32) {
    unsafe {
        let plan: Ptr = ctx;
        let slot_2: Ptr = ffi::map_at_3(
            *plan.add(STAGED_LOBBY_SLOTS).cast::<Ptr>(),
            v.add(SLOT_VIEW_ID),
        );
        ffi::anonymous_namespace_set_slot(slot_2, v);
        if !(*slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>()) && (owner == 4294967295u32) {
            return;
        }
        let player: Ptr = ffi::map_at_4(
            *plan.add(STAGED_LOBBY_PLAYERS).cast::<Ptr>(),
            slot_2.add(LOBBY_SLOT_ID),
        );
        if *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() {
            *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() = true;
            ffi::basic_string_assign_2(
                player.add(PLAYER_STATE_PLAYERNAME),
                slot_2.add(LOBBY_SLOT_NAME),
            );
            *player.add(PLAYER_STATE_PEER_ID).cast::<u8>() = 255i32 as u8;
            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = 4294967295u32;
            *player.add(PLAYER_STATE_SCREEN).cast::<i32>() = 0i32;
            *player.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() = {
                let place = player.add(PLAYER_STATE_CAMERA_ID);
                *place.cast::<i32>() = 1i32.wrapping_neg();
                *place.cast::<i32>()
            };
        } else {
            ffi::player_state_assign(
                player,
                ffi::unordered_map_at(
                    (*plan.add(STAGED_LOBBY_CURRENT).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut owner).cast::<u8>(),
                ),
            );
        }
        *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() =
            *slot_2.add(LOBBY_SLOT_ID).cast::<u32>();
        *player.add(PLAYER_STATE_TEAM).cast::<i32>() = *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>();
        *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// (anonymous namespace)::ApplyCompetitiveRace

// Role and powerup changes can happen mid-life. SwitchCharacter heals the
// fighter and drops their gear, so use the replicated rig swap on every peer.
pub(crate) unsafe extern "C" fn anonymous_namespace_apply_competitive_race(
    player: Ptr,
    avatar: Ptr,
) {
    unsafe {
        let race: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::pv_p_rules_trait(
                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                tmp.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"race"));
                }),
            )
        };
        let Some(body) = races::RACES.get(race as usize) else {
            return;
        };
        if (ffi::std_equal(
            avatar.add(MOVEMENT_OBJECT_RIG_CHARACTER_PATH),
            c_text(body.character),
        ) || ffi::movement_object_rigged_object(avatar).is_null())
            || !(ffi::unique_ptr_as_bool(avatar.add(MOVEMENT_OBJECT_AS_CONTEXT)))
        {
            return;
        }
        // Leave the current skeleton in place until the fighter recovers or respawns.
        let k_ragdoll_state: i32 = 4i32;
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((!(ffi::movement_object_as_has_var(
                avatar,
                tmp_2.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                }),
            )) || (ffi::movement_object_as_get_int_var(
                avatar,
                tmp_3.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                }),
            ) != 0i32))
                || !(ffi::movement_object_as_has_var(
                    avatar,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"state"));
                    }),
                )))
                || (ffi::movement_object_as_get_int_var(
                    avatar,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"state"));
                    }),
                ) == k_ragdoll_state)
        } {
            return;
        }
        let facing_storage = std::pin::pin!(Storage::<12>::new(None));
        let facing = facing_storage.create(|dst| {
            ffi::movement_object_get_facing(avatar).store(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                avatar.add(MOVEMENT_OBJECT_PROFILE_OUTFIT),
                if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    })
                } else {
                    tmp_8.create(|dst| {
                        ffi::local_profiles_outfit(
                            dst,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            tmp_7.create(|dst| {
                                ffi::init_basic_string_4(dst, c_text(body.species));
                            }),
                        );
                    })
                },
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_apply_network_character(
                avatar,
                tmp_9.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(body.character));
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            ffi::movement_object_set_rotation_from_facing(
                avatar,
                crate::view::Components::<3>::load(tmp_10.create(|dst| {
                    copy_bytes(facing, dst, 12);
                })),
            );
        }
    }
}

// (anonymous namespace)::CaptureNaturalPlayerTeam
pub(crate) unsafe extern "C" fn anonymous_namespace_capture_natural_player_team(
    graph: Ptr,
    level: Ptr,
    avatar: i32,
) {
    unsafe {
        if (NATURAL_TEAM_GRAPH.get() != graph)
            || ffi::std_different_3(ffi::global_natural_team_level(), level)
        {
            ffi::basic_string_clear(ffi::global_natural_player_team());
            NATURAL_TEAM_GRAPH.set(graph);
            ffi::basic_string_assign_2(ffi::global_natural_team_level(), level);
        }
        if !(view::characters(ffi::global_natural_player_team()).is_empty()) {
            return;
        }
        let object: Ptr = ffi::scene_graph_get_object_from_id(graph, avatar);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !object.is_null()
                && ffi::script_params_has_param(
                    ffi::object_get_script_params(object),
                    tmp.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"Teams"));
                    }),
                )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    ffi::global_natural_player_team(),
                    ffi::script_params_get_string_val(
                        ffi::object_get_script_params(object),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"Teams"));
                        }),
                    ),
                );
            }
        }
    }
}

// (anonymous namespace)::MatchSettingAvailable
pub(crate) unsafe extern "C" fn anonymous_namespace_match_setting_available(
    key_value: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !crate::scripting::angelscript::asfuncs::scaling_setting(crate::text::bytes(key_value))
                || ffi::mod_loading_has_session_feature(
                    ffi::mod_loading_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"scaling"));
                    }),
                )
        }
    }
}

// (anonymous namespace)::NormalizeCampaignMatchSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_normalize_campaign_match_setting(
    key_value: Ptr,
    value: Ptr,
    normalized: Ptr,
) -> bool {
    unsafe {
        if !crate::scripting::angelscript::asfuncs::match_setting(crate::text::bytes(key_value))
            || (view::characters(value).len() > (64i32 as u64))
        {
            return false;
        }
        if ffi::std_equal(key_value, c_text(c"difficulty_preset")) {
            let presets_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let presets = presets_storage.create(|dst| {
                ffi::config_get_difficulty_presets(dst, ffi::global_config());
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(tmp_3.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(presets).first);
                        }),
                        tmp_2.create(|dst| {
                            view::set_pointer(dst, view::elements::<32>(presets).last);
                        }),
                        value,
                    );
                })) == view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(presets).last);
                }))
            } {
                return false;
            }
            ffi::basic_string_assign_2(normalized, value);
        } else {
            if ffi::std_equal(key_value, c_text(c"campaign_ai_scaling_rate")) {
                if ((view::characters(value).len() != (1i32 as u64))
                    || ((*(view::characters(value).get(0i32 as u64)).cast::<i8>() as i32)
                        < (48i8 as i32)))
                    || ((*(view::characters(value).get(0i32 as u64)).cast::<i8>() as i32)
                        > (52i8 as i32))
                {
                    return false;
                }
                ffi::basic_string_assign_2(normalized, value);
            } else {
                if ffi::std_equal(key_value, c_text(c"armor_localized"))
                    && ffi::std_equal(value, c_text(c"2"))
                {
                    ffi::basic_string_assign_2(normalized, value);
                } else {
                    let scale = crate::insane::ceiling(crate::text::bytes(key_value));
                    if scale.is_some()
                        || ffi::std_equal(key_value, c_text(c"game_difficulty"))
                        || ffi::std_equal(key_value, c_text(c"global_time_scale_mult"))
                    {
                        let difficulty = ffi::std_equal(key_value, c_text(c"game_difficulty"));
                        let raw = crate::text::bytes(value);
                        let Some(number) = (match scale {
                            Some(cap) => lobby_range(raw, 0.0..=cap),
                            None => lobby_number(raw, difficulty),
                        }) else {
                            return false;
                        };
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_string_variant)));
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                normalized,
                                tmp_6.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        tmp_5.create(|dst| {
                                            ffi::init_string_variant(dst, number);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        if ((ffi::std_different_4(value, c_text(c"0"))
                            && ffi::std_different_4(value, c_text(c"1")))
                            && ffi::std_different_4(value, c_text(c"false")))
                            && ffi::std_different_4(value, c_text(c"true"))
                        {
                            return false;
                        }
                        ffi::basic_string_assign_3(
                            normalized,
                            if ffi::std_equal(value, c_text(c"1"))
                                || ffi::std_equal(value, c_text(c"true"))
                            {
                                c_text(c"1")
                            } else {
                                c_text(c"0")
                            },
                        );
                    }
                }
            }
        }
        true
    }
}

// (anonymous namespace)::ApplyCampaignMatchSnapshot
pub(crate) unsafe extern "C" fn anonymous_namespace_apply_campaign_match_snapshot(settings: Ptr) {
    unsafe {
        if !ffi::value_is_object(settings) {
            return;
        }
        let mut changed: bool = false;
        {
            for key in CAMPAIGN_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        let value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let value = value_storage.create(|dst| {
                            ffi::init_basic_string_2(dst);
                        });
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (!(ffi::anonymous_namespace_match_setting_available(tmp.create(
                                |dst| {
                                    ffi::init_basic_string_4(dst, key_value);
                                },
                            ))) || !(ffi::value_is_string(ffi::value_at(settings, key_value))))
                                || !(ffi::anonymous_namespace_normalize_campaign_match_setting(
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string_4(dst, key_value);
                                    }),
                                    tmp_3.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(settings, key_value),
                                        );
                                    }),
                                    value,
                                ))
                        } {
                            continue;
                        }
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::std_different_3(
                                tmp_5.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        ffi::config_at(
                                            ffi::global_config(),
                                            tmp_4.create(|dst| {
                                                ffi::init_basic_string_4(dst, key_value);
                                            }),
                                        ),
                                    );
                                }),
                                value,
                            )
                        } {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::string_variant_assign(
                                    ffi::config_get_ref(ffi::global_config(), key_value),
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_5(dst, value);
                                    }),
                                );
                            }
                            changed = true;
                        }
                    }
                }
            }
        }
        if changed {
            ffi::config_reload_dynamic_settings(ffi::global_config());
        }
    }
}

// (anonymous namespace)::SeedLocalView
pub(crate) unsafe extern "C" fn anonymous_namespace_seed_local_view(
    graph: Ptr,
    player: Ptr,
    anchor_id: i32,
) {
    unsafe {
        let target: Ptr = if !graph.is_null() {
            ffi::scene_graph_get_object_from_id(
                graph,
                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            )
        } else {
            NULL
        };
        let anchor_object: Ptr = if !graph.is_null() {
            ffi::scene_graph_get_object_from_id(graph, anchor_id)
        } else {
            NULL
        };
        if ((target.is_null()
            || ((ffi::object_get_type(target) as i32) != (MOVEMENT_OBJECT as i32)))
            || anchor_object.is_null())
            || ((ffi::object_get_type(anchor_object) as i32) != (MOVEMENT_OBJECT as i32))
        {
            return;
        }
        let avatar: Ptr = target;
        let anchor: Ptr = anchor_object;
        let camera_id: i32 = {
            crate::math::scalar::maximum::<i32>(
                0i32,
                (*player.add(PLAYER_STATE_SCREEN).cast::<i32>()).wrapping_sub(1i32),
            )
        };
        let previous_value: i32 = ffi::active_cameras_get_id();
        let source: Ptr =
            ffi::active_cameras_get_camera(*anchor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>());
        ffi::active_cameras_set(camera_id);
        let destination: Ptr = ffi::active_cameras_get();
        if (!source.is_null() && !destination.is_null()) && (source != destination) {
            crate::graphics::camera::clone_view(destination, source);
            *destination.add(CAMERA_M_CAMERA_OBJECT).cast::<Ptr>() = NULL;
            ffi::camera_unlock_view(destination);
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                ffi::camera_set_pos(
                    destination,
                    tmp_5.create(|dst| {
                        view::Components::<3>::load(tmp_4.create(|dst| {
                            view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::camera_get_pos(source).store(dst);
                            }))
                            .add(view::Components::<3>::load(
                                avatar.add(MOVEMENT_OBJECT_POSITION),
                            ))
                            .store(dst);
                        }))
                        .sub(view::Components::<3>::load(
                            anchor.add(MOVEMENT_OBJECT_POSITION),
                        ))
                        .store(dst);
                    }),
                );
            }
            ffi::camera_fix_discontinuity(destination);
            {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                ffi::camera_set_velocity(
                    destination,
                    tmp_6.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            }
        }
        *avatar.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = camera_id;
        ffi::active_cameras_set(previous_value);
    }
}

// Online::LocalPeerID
pub(crate) unsafe extern "C" fn online_local_peer_id(this: Ptr) -> u8 {
    unsafe {
        (if ffi::online_is_hosting(this) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            255i32
        } else {
            (*((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_LOCAL_PLAYER_ID))
                .cast::<u32>() as u8) as i32
        }) as u8
    }
}

// Online::LobbyPlayerIDForLocalIndex
pub(crate) unsafe extern "C" fn online_lobby_player_id_for_local_index(
    this: Ptr,
    index: u32,
) -> u32 {
    unsafe {
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2);
                });
                while ffi::std_detail_different_2(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if (!(*entry
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>())
                                && ((*entry
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_PEER_ID)
                                    .cast::<u8>() as i32)
                                    == (ffi::online_local_peer_id(this) as i32)))
                                && (*entry
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_LOCAL_INDEX)
                                    .cast::<u32>()
                                    == index)
                            {
                                return *entry.add(PAIR_FIRST_3).cast::<u32>();
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
            return 4294967295u32;
        }
        (255i32 as u32).wrapping_add(index)
    }
}

// Online::LocalLobbyLeaderPlayerID
pub(crate) unsafe extern "C" fn online_local_lobby_leader_player_id(this: Ptr) -> u32 {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp = std::pin::pin!(Storage::<1>::new(None));
            found_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS),
                    tmp.put(ffi::online_local_peer_id(this)),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_equal_2(
                found,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS));
                }),
            ) {
                ffi::online_lobby_player_id_for_local_index(this, 0i32 as u32)
            } else {
                *ffi::rb_tree_const_iterator_get(found)
                    .add(PAIR_SECOND)
                    .cast::<u32>()
            }
        }
    }
}

// Online::CanDriveLobbyMenu
pub(crate) unsafe extern "C" fn online_can_drive_lobby_menu(this: Ptr, local_index: i32) -> bool {
    unsafe {
        let id: u32 = ffi::online_lobby_player_id_for_local_index(this, local_index as u32);
        ffi::anonymous_namespace_lich_lobby_menu(
            local_index,
            id,
            ffi::online_local_lobby_leader_player_id(this),
            ffi::online_is_client(this),
            ffi::online_is_lobby_host(this, id),
        ) != 0i32
    }
}

// Online::ResetLocalPartyForRole
pub(crate) unsafe extern "C" fn online_reset_local_party_for_role(this: Ptr) {
    unsafe {
        if !ffi::online_is_active(this) {
            ffi::vector_clear(this.add(ONLINE_LOCAL_LOBBY_PROFILES));
        }
    }
}

// Online::ResolveLobbyActor
pub(crate) unsafe extern "C" fn online_resolve_lobby_actor(this: Ptr, actor: u32) -> u32 {
    unsafe {
        if actor == 4294967295u32 {
            ffi::online_local_lobby_leader_player_id(this)
        } else {
            actor
        }
    }
}

// Online::IsLobbyHost
pub(crate) unsafe extern "C" fn online_is_lobby_host(this: Ptr, id: u32) -> bool {
    unsafe {
        (id != 4294967295u32)
            && (if ffi::online_is_active(this) {
                id == *this
                    .add(ONLINE_LOBBY_AUTHORITY)
                    .add(STATE_HOST)
                    .cast::<u32>()
            } else {
                id == (255i32 as u32)
            })
    }
}

// Online::IsLobbyLeader
pub(crate) unsafe extern "C" fn online_is_lobby_leader(this: Ptr, id: u32) -> bool {
    unsafe {
        if !ffi::online_is_active(this) {
            return id == 255;
        }
        crate::roster::snapshot::is_leader(
            this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read(),
            this.add(ONLINE_LOBBY_AUTHORITY),
            id,
        )
    }
}

// Online::RefreshLobbyAuthorities
pub(crate) unsafe extern "C" fn online_refresh_lobby_authorities(this: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return;
        }
        let roles_storage = std::pin::pin!(Storage::<1028>::new(None));
        let roles = roles_storage.create(|dst| {
            ffi::init_roles(dst, this.add(ONLINE_LOBBY_AUTHORITY));
        });
        let reserved: bool = ffi::online_lobby_migration_busy(this)
            && (ffi::map_count_3(
                this.add(ONLINE_MIGRATION_SAVED_PLAYERS),
                this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID),
            ) != 0u64);
        let team: i32 = ffi::online_campaign_main_lobby_team(this);
        let affiliation: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>()
                && !(view::characters(tmp.create(|dst| {
                    ffi::online_campaign_team_affiliation(dst, this, team);
                }))
                .is_empty())
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_authority(
                tmp_3.create(|dst| {
                    ffi::init_lobby_span_2(
                        dst,
                        (tmp_2.create(|dst| {
                            ffi::init_roster_snapshot_2(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                            );
                        }))
                        .add(ROSTER_SNAPSHOT_PLAYERS),
                    );
                }),
                roles,
                this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID),
                this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID),
                reserved,
                affiliation,
                team,
            );
        }
        ffi::roles_apply(roles, this.add(ONLINE_LOBBY_AUTHORITY));
    }
}

// Online::CanPromoteLobbyHost
pub(crate) unsafe extern "C" fn online_can_promote_lobby_host(
    this: Ptr,
    target: u32,
    actor: u32,
) -> bool {
    unsafe {
        !party::watching(target)
            && ffi::anonymous_namespace_allowed(
                PROMOTE_HOST,
                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                this.add(ONLINE_LOBBY_SLOTS),
                this.add(ONLINE_LOBBY_AUTHORITY),
                ffi::online_resolve_lobby_actor(this, actor),
                target,
                ffi::online_is_active(this),
                ffi::online_lobby_waiting(this),
                ffi::online_lobby_migration_busy(this),
            )
    }
}

// Online::PromoteLobbyHost
pub(crate) unsafe extern "C" fn online_promote_lobby_host(
    this: Ptr,
    target: u32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ffi::online_lobby_migration_busy(this)
            || !ffi::online_can_promote_lobby_host(this, target, actor)
        {
            return false;
        }
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"promote_host"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"actor")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_3.create(|dst| {
                    ffi::init_value_3(dst, target);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_4.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}

// Online::CanPromoteLobbyLeader
pub(crate) unsafe extern "C" fn online_can_promote_lobby_leader(
    this: Ptr,
    target: u32,
    actor: u32,
) -> bool {
    unsafe {
        ffi::anonymous_namespace_allowed(
            PROMOTE_LEADER,
            *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
            this.add(ONLINE_LOBBY_SLOTS),
            this.add(ONLINE_LOBBY_AUTHORITY),
            ffi::online_resolve_lobby_actor(this, actor),
            target,
            ffi::online_is_active(this),
            ffi::online_lobby_waiting(this),
            ffi::online_lobby_migration_busy(this),
        )
    }
}

// Online::PromoteLobbyLeader
pub(crate) unsafe extern "C" fn online_promote_lobby_leader(
    this: Ptr,
    target: u32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if !ffi::online_can_promote_lobby_leader(this, target, actor) {
            return false;
        }
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"promote_leader"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"actor")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_3.create(|dst| {
                    ffi::init_value_3(dst, target);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_4.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}

// Online::LocalLobbyNames
pub(crate) unsafe extern "C" fn online_local_lobby_names(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let names_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let names = names_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        {
            let range1: Ptr = this.add(ONLINE_LOCAL_LOBBY_PROFILES);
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
                    let profile: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back_4(names, profile.add(LOCAL_LOBBY_PROFILE_NAME));
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        if view::elements::<32>(names).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_5(
                    names,
                    tmp.create(|dst| {
                        ffi::online_utility_get_player_name(dst);
                    }),
                );
            }
        }
        ffi::init_vector_4(output, names);
        output
    }
}

// Online::LocalLobbyScreens
pub(crate) unsafe extern "C" fn online_local_lobby_screens(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let screens_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let screens = screens_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        {
            let range1: Ptr = this.add(ONLINE_LOCAL_LOBBY_PROFILES);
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
                    let profile: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back_6(screens, profile.add(LOCAL_LOBBY_PROFILE_SCREEN));
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        if view::elements::<4>(screens).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back_7(screens, tmp.put(1i32));
            }
        }
        ffi::init_vector_6(output, screens);
        output
    }
}

// Online::HasMultipleLobbyHumans
pub(crate) unsafe extern "C" fn online_has_multiple_lobby_humans(this: Ptr) -> bool {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return false;
        }
        let mut humans: i32 = 0i32;
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different_2(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if (*entry
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_CONNECTED)
                            .cast::<bool>()
                            && !(*entry
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>()))
                            && ({
                                humans = humans.wrapping_add(1i32);
                                humans
                            } > 1i32)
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

// Online::AllowsSoloCinematics
pub(crate) unsafe extern "C" fn online_allows_solo_cinematics(this: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_active(this) {
            return !ffi::online_is_awaiting_shutdown(this);
        }
        if !ffi::online_is_hosting(this) || ffi::online_lobby_waiting(this) {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_count_if(
                tmp.create(|dst| {
                    ffi::unordered_map_begin_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
                tmp_3.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            ) == (1i32 as i64)
        }
    }
}
pub(crate) unsafe extern "C" fn online_allows_solo_cinematics_callback(
    _environment: Ptr,
    entry: Ptr,
) -> bool {
    unsafe {
        {
            *entry
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_CONNECTED)
                .cast::<bool>()
                && !(*entry
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_IS_BOT)
                    .cast::<bool>())
        }
    }
}

// Online::LocalLobbyPlayerCount
pub(crate) unsafe extern "C" fn online_local_lobby_player_count(this: Ptr) -> u32 {
    if let Some(local) = crate::timeline::views::display() {
        return local.count;
    }
    unsafe {
        let profiles: u32 = {
            crate::math::scalar::maximum::<u32>(
                1u32,
                view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() as u32,
            )
        };
        if (ffi::online_is_active(this) && !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>()))
            && (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL)
        {
            let mut count: u32 = 0i32 as u32;
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2);
                });
                while ffi::std_detail_different_2(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if !(*entry
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>())
                                && ((*entry
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_PEER_ID)
                                    .cast::<u8>() as i32)
                                    == (ffi::online_local_peer_id(this) as i32))
                            {
                                count = count.wrapping_add(1u32);
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
            return crate::math::scalar::maximum::<u32>(profiles, count);
        }
        profiles
    }
}

// Online::CampaignMainAvatarID
pub(crate) unsafe extern "C" fn online_campaign_main_avatar_id(this: Ptr) -> i32 {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return 1i32.wrapping_neg();
        }
        let main_storage = std::pin::pin!(Storage::<8>::new(None));
        let main = main_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                main,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) && (*ffi::node_iterator_get(main)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_OBJECT_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg())
        } {
            return *ffi::node_iterator_get(main)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_OBJECT_ID)
                .cast::<i32>();
        }
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>()
    }
}

// Online::CanAdoptLocalSession
pub(crate) unsafe extern "C" fn online_can_adopt_local_session(this: Ptr) -> bool {
    unsafe {
        (ffi::atomic_load(this.add(ONLINE_MODE)) == NO_MULTIPLAYER)
            && (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
    }
}

// Online::BeginSinglePlayerSetup
pub(crate) unsafe extern "C" fn online_begin_single_player_setup(this: Ptr) -> bool {
    unsafe {
        // End game queues this screen after disposing the world. Tear down the
        // private simulation here, when scripts can no longer be using its actors.
        if ((*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>()
            && ffi::online_is_local_only_session(this))
            && ffi::online_lobby_waiting(this))
            && !(ffi::engine_is_level_loaded(ffi::engine_instance()))
        {
            ffi::online_stop_multiplayer(this);
        }
        if !ffi::online_can_adopt_local_session(this)
            || ffi::engine_is_level_loaded(ffi::engine_instance())
        {
            return false;
        }
        *this.add(ONLINE_SINGLE_PLAYER_SETUP).cast::<bool>() = true;
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MODE));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_CAMPAIGN));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MAP));
        *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ORIGINAL;
        *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() = {
            let place = this.add(ONLINE_LOBBY_FORCE_TEAMS);
            *place.cast::<bool>() = {
                let place = this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE);
                *place.cast::<bool>() = {
                    let place = this.add(ONLINE_LOBBY_HONOUR_MODE);
                    *place.cast::<bool>() = false;
                    *place.cast::<bool>()
                };
                *place.cast::<bool>()
            };
            *place.cast::<bool>()
        };
        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() = true;
        ffi::map_clear_2(this.add(ONLINE_MODE_SETTINGS));
        ffi::map_clear_3(this.add(ONLINE_LOBBY_VARIANTS));
        true
    }
}

// Online::ClearSinglePlayer
pub(crate) unsafe extern "C" fn online_clear_single_player(this: Ptr) {
    unsafe {
        if !(*this.add(ONLINE_SINGLE_PLAYER_SETUP).cast::<bool>())
            && !(*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>())
        {
            return;
        }
        crate::profiles::forget_solo();
        *this.add(ONLINE_SINGLE_PLAYER_SETUP).cast::<bool>() = {
            let place = this.add(ONLINE_SINGLE_PLAYER_RUN);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MODE));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_CAMPAIGN));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MAP));
        *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ORIGINAL;
        *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() = {
            let place = this.add(ONLINE_LOBBY_HONOUR_MODE);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        ffi::map_clear_2(this.add(ONLINE_MODE_SETTINGS));
        ffi::map_clear_3(this.add(ONLINE_LOBBY_VARIANTS));
    }
}

// Online::RestoreSinglePlayer
pub(crate) unsafe extern "C" fn online_restore_single_player(this: Ptr, save: Ptr) {
    unsafe {
        ffi::online_clear_single_player(this);
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_different(
                ffi::value_at(save, c_text(c"single_player")),
                tmp.create(|dst| {
                    ffi::init_value_4(dst, true);
                }),
            )
        } {
            return;
        }
        *this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>() = true;
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_MODE),
                tmp_2.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(save, c_text(c"mode")));
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_CAMPAIGN),
                tmp_3.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(save, c_text(c"campaign")));
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_MAP),
                tmp_4.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(save, c_text(c"map")));
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ffi::value_as_int(tmp_6.create(|dst| {
                ffi::value_get(
                    dst,
                    save,
                    c_text(c"layout"),
                    tmp_5.create(|dst| {
                        ffi::init_value_5(dst, 0i32);
                    }),
                );
            })) as u32;
        }
    }
}

unsafe fn needs_local_seats(this: Ptr) -> bool {
    unsafe {
        ffi::online_is_survival_mode(this)
            || super::lobby_settings::get(this, b"progression") != 0
            || crate::internal::modloading::needs_local_roster(crate::text::bytes(
                this.add(ONLINE_LOBBY_MODE),
            ))
            || ((ffi::online_is_campaign_play_mode(this)
                || ffi::std_equal(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena")))
                && super::local_profiles::tracks_unlocks())
    }
}

// Online::PrepareSinglePlayerLevel
pub(crate) unsafe extern "C" fn online_prepare_single_player_level(this: Ptr) {
    unsafe {
        // Only session mods need player slots before scripts load. In particular,
        // an ordinary arena must load its authored script.
        if !(*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>()) {
            return;
        }
        if ffi::online_can_adopt_local_session(this)
            && (needs_local_seats(this) || ffi::session_saves_has_solo_roster())
        {
            ffi::online_ensure_local_session(this);
        }
        if ffi::online_is_local_only_session(this) {
            ffi::session_saves_restore_solo_roster();
        }
    }
}

// Online::EnsureLocalSession
pub(crate) unsafe extern "C" fn online_ensure_local_session(this: Ptr) -> bool {
    unsafe {
        if ffi::online_is_active(this) {
            return true;
        }
        // AwaitingShutdown is deliberately inactive, but its old session and
        // worker still exist until StopMultiplayer finishes on the main thread.
        if !ffi::online_can_adopt_local_session(this) {
            return false;
        }
        let engine: Ptr = ffi::engine_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        let loaded: bool = (ffi::engine_is_level_loaded(engine) && !graph.is_null())
            && !(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null();
        let loading_world: bool = ((*engine
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_LEVEL_STATE as i32))
            || ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32));
        if !loaded && !loading_world {
            return false;
        }
        if loaded
            && ((*((*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            return false;
        }
        let existing_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let existing = existing_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        if loaded {
            ffi::scene_graph_get_player_character_i_ds(graph, existing);
        }
        while {
            view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len()
                < crate::math::scalar::maximum::<u64>(
                    1i32 as u64,
                    view::elements::<4>(existing).len(),
                )
        } {
            let profile_storage =
                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_local_lobby_profile)));
            let profile = profile_storage.create(|dst| {
                ffi::init_local_lobby_profile(dst);
            });
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    profile.add(LOCAL_LOBBY_PROFILE_NAME),
                    if view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).is_empty() {
                        tmp_3.create(|dst| {
                            ffi::online_utility_get_player_name(dst);
                        })
                    } else {
                        tmp_5.create(|dst| {
                            anonymous_namespace_name_or_default(
                                dst,
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string_4(dst, c_text(c""));
                                }),
                                view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len()
                                    as u32,
                            );
                        })
                    },
                );
            }
            *profile.add(LOCAL_LOBBY_PROFILE_SCREEN).cast::<i32>() =
                (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() as i32)
                    .wrapping_add(1i32);
            ffi::vector_push_back_8(this.add(ONLINE_LOCAL_LOBBY_PROFILES), profile);
        }
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = false;
        {
            let tmp_6 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_state)));
            ffi::state_assign(
                this.add(ONLINE_LOBBY_AUTHORITY),
                tmp_6.create(|dst| {
                    ffi::init_state(dst);
                }),
            );
        }
        ffi::online_start_multiplayer(this, HOST, true);
        ffi::online_reset_mode_challenge(this);
        *this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>() = true;
        *this.add(ONLINE_LOADING).cast::<bool>() = !loaded;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = !loaded;
        if !(*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>()) {
            ffi::basic_string_clear(this.add(ONLINE_LOBBY_MAP));
            *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ORIGINAL;
            *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() = false;
        }
        {
            let campaign: Ptr = ffi::engine_get_current_campaign(engine);
            if !campaign.is_null() {
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        this.add(ONLINE_CAMPAIGN_ID),
                        tmp_7.create(|dst| {
                            ffi::scriptable_campaign_get_campaign_id(dst, campaign);
                        }),
                    );
                }
                if !(*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>()) {
                    ffi::basic_string_assign_2(
                        this.add(ONLINE_LOBBY_MODE),
                        ffi::basic_string_assign_2(
                            this.add(ONLINE_LOBBY_CAMPAIGN),
                            this.add(ONLINE_CAMPAIGN_ID),
                        ),
                    );
                }
            } else {
                if !(*this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>()) {
                    ffi::basic_string_assign_3(this.add(ONLINE_LOBBY_MODE), c_text(c"local"));
                    ffi::basic_string_clear(this.add(ONLINE_LOBBY_CAMPAIGN));
                }
            }
        }
        *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() =
            ffi::online_lobby_player_id_for_local_index(this, 0i32 as u32);
        ffi::local_profiles_use_primary(*this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>());
        // Direct Play can adopt a world after SceneLoaded has already fired.
        if loaded && !ffi::session_saves_loading() {
            ffi::friendly_progression_capture_map_upgrades();
        }
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() =
            if view::elements::<4>(existing).is_empty() {
                1i32.wrapping_neg()
            } else {
                *(view::elements::<4>(existing).first).cast::<i32>()
            };
        if !(view::elements::<4>(existing).is_empty()) {
            ffi::anonymous_namespace_capture_natural_player_team(
                graph,
                this.add(ONLINE_LEVEL_NAME),
                *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>(),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let range1: Ptr = tmp_8.create(|dst| {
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
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if (*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64)
                            < view::elements::<4>(existing).len()
                        {
                            ffi::online_possess_avatar(
                                this,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                *(view::elements::<4>(existing).get(
                                    *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64,
                                ))
                                .cast::<i32>(),
                            );
                            ffi::online_remove_free_avatar_id(
                                this,
                                *(view::elements::<4>(existing).get(
                                    *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64,
                                ))
                                .cast::<i32>() as u32,
                            );
                            *(ffi::map_at_5(
                                ffi::global_initialized_appearances(),
                                player.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .cast::<i32>() = *(view::elements::<4>(existing)
                                .get(*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64))
                            .cast::<i32>();
                            let adopted_storage =
                                std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                            let adopted = adopted_storage.create(|dst| {
                                ffi::init_player_state(dst, player);
                            });
                            *adopted.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() =
                                *(view::elements::<4>(existing).get(
                                    *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64,
                                ))
                                .cast::<i32>();
                            ffi::anonymous_namespace_seed_local_view(
                                graph,
                                adopted,
                                *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        if loaded {
            ffi::online_assign_peer_avatars(this, ffi::online_local_peer_id(this));
        }
        ffi::engine_commit_pause(engine);
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::OpenLobbyToNetwork
pub(crate) unsafe extern "C" fn online_open_lobby_to_network(this: Ptr, actor: u32) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || !(ffi::online_is_lobby_host(this, ffi::online_resolve_lobby_actor(this, actor)))
        {
            return false;
        }
        ffi::online_start_hosting_multiplayer(this);
        !(*this.add(ONLINE_LOCAL_ONLY_SESSION).cast::<bool>())
    }
}

// Online::GetLocalPlayerStates
pub(crate) unsafe extern "C" fn online_get_local_player_states(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2);
                });
                while ffi::std_detail_different_2(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            let seat = entry.add(PAIR_SECOND_3);
                            if !*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                && *seat.add(PLAYER_STATE_PEER_ID).cast::<u8>()
                                    == ffi::online_local_peer_id(this)
                                && let Some(local) = crate::timeline::views::device(
                                    *seat.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                                )
                            {
                                ffi::vector_push_back_9(result_2, seat);
                                let row = view::elements::<72>(result_2).back();
                                *row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() =
                                    *entry.add(PAIR_FIRST_3).cast::<u32>();
                                *row.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = local;
                                *row.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                    ffi::input_get_local_player_input_id(
                                        ffi::input_instance(),
                                        local,
                                    );
                                let screen = row.add(PLAYER_STATE_SCREEN).cast::<i32>();
                                *row.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                    (*screen).saturating_sub(1).max(0);
                                if crate::timeline::views::display().is_some() {
                                    *screen = local as i32 + 1;
                                }
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        } else {
            let names_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let names = names_storage.create(|dst| {
                ffi::online_local_lobby_names(dst, this);
            });
            {
                let mut i: u64 = 0i32 as u64;
                while i < view::elements::<32>(names).len() {
                    {
                        let state_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let state = state_storage.create(|dst| {
                            ffi::init_player_state_2(dst);
                        });
                        *state.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = if i == (0i32 as u64) {
                            255i32 as u32
                        } else {
                            (255i32 as u64).wrapping_add(i) as u32
                        };
                        *state.add(PLAYER_STATE_PEER_ID).cast::<u8>() = 255i32 as u8;
                        *state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = i as u32;
                        *state.add(PLAYER_STATE_SCREEN).cast::<i32>() = if i < view::elements::<40>(
                            this.add(ONLINE_LOCAL_LOBBY_PROFILES),
                        )
                        .len()
                        {
                            *((view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).get(i))
                                .add(LOCAL_LOBBY_PROFILE_SCREEN))
                            .cast::<i32>()
                        } else {
                            i.wrapping_add(1i32 as u64) as i32
                        };
                        ffi::basic_string_assign_2(
                            state.add(PLAYER_STATE_PLAYERNAME),
                            view::elements::<32>(names).get(i),
                        );
                        *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
                        ffi::vector_push_back_9(result_2, state);
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(result_2).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(result_2).last);
                }),
                tmp_5.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        ffi::init_vector_8(output, result_2);
        output
    }
}
pub(crate) unsafe extern "C" fn online_get_local_player_states_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        {
            *a.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                < *b.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
        }
    }
}

// Online::BeginLobby
pub(crate) unsafe extern "C" fn online_begin_lobby(this: Ptr, local_only: bool) -> bool {
    unsafe {
        if ffi::online_is_active(this) {
            return ffi::online_is_hosting(this) && *this.add(ONLINE_LOBBY_WAITING).cast::<bool>();
        }
        ffi::online_clear_single_player(this);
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
            ffi::vector_push_back_8(this.add(ONLINE_LOCAL_LOBBY_PROFILES), profile);
        }
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = true;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MODE));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_CAMPAIGN));
        ffi::basic_string_clear(this.add(ONLINE_LOBBY_MAP));
        *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ORIGINAL;
        *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() = true;
        {
            let tmp_2 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_state)));
            ffi::state_assign(
                this.add(ONLINE_LOBBY_AUTHORITY),
                tmp_2.create(|dst| {
                    ffi::init_state(dst);
                }),
            );
        }
        ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
        ffi::basic_string_clear(this.add(ONLINE_LEVEL_NAME));
        ffi::basic_string_clear(this.add(ONLINE_CAMPAIGN_ID));
        if local_only {
            super::online::begin_session(this, HOST, false, true);
        } else {
            ffi::online_start_hosting_multiplayer(this);
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::online_establish_peer_players(
                this,
                255i32 as u8,
                tmp_3.create(|dst| {
                    ffi::online_local_lobby_names(dst, this);
                }),
            );
        }
        ffi::online_is_hosting(this)
    }
}

// Online::AddLocalLobbyPlayer
pub(crate) unsafe extern "C" fn online_add_local_lobby_player(this: Ptr, name: Ptr) -> u32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            !(ffi::anonymous_namespace_lich_lobby_local_join(
                tmp_2.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                ffi::online_is_active(this),
                *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>(),
                ffi::online_lobby_waiting(this),
                *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>(),
                ffi::online_lobby_migration_busy(this),
            ) != 0i32)
        } {
            return 4294967295u32;
        }
        let engine: Ptr = ffi::engine_instance();
        let world: bool = (ffi::engine_is_level_loaded(engine)
            || ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_LEVEL_STATE as i32)))
            || ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32));
        if (!ffi::online_is_active(this) && world) && !ffi::online_ensure_local_session(this) {
            return 1i32.wrapping_neg() as u32;
        }
        if view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).is_empty() {
            let primary_storage =
                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_local_lobby_profile)));
            let primary = primary_storage.create(|dst| {
                ffi::init_local_lobby_profile(dst);
            });
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    primary.add(LOCAL_LOBBY_PROFILE_NAME),
                    tmp_3.create(|dst| {
                        ffi::online_utility_get_player_name(dst);
                    }),
                );
            }
            ffi::vector_push_back_8(this.add(ONLINE_LOCAL_LOBBY_PROFILES), primary);
        }
        let profile_storage =
            std::pin::pin!(Storage::<40>::new(Some(ffi::drop_local_lobby_profile)));
        let profile = profile_storage.create(|dst| {
            ffi::init_local_lobby_profile(dst);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                profile.add(LOCAL_LOBBY_PROFILE_NAME),
                tmp_4.create(|dst| {
                    anonymous_namespace_name_or_default(
                        dst,
                        name,
                        view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() as u32,
                    );
                }),
            );
        }
        *profile.add(LOCAL_LOBBY_PROFILE_SCREEN).cast::<i32>() =
            (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() as i32)
                .wrapping_add(1i32);
        ffi::vector_push_back_8(this.add(ONLINE_LOCAL_LOBBY_PROFILES), profile);
        ffi::input_set_up_for_x_players(
            ffi::input_instance(),
            view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() as u32,
            ffi::online_is_active(this),
        );
        if ffi::online_is_hosting(this) {
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                ffi::online_establish_peer_players(
                    this,
                    255i32 as u8,
                    tmp_5.create(|dst| {
                        ffi::online_local_lobby_names(dst, this);
                    }),
                );
            }
            ffi::online_assign_peer_avatars(this, ffi::online_local_peer_id(this));
            ffi::online_broadcast_lobby(this);
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                let range2: Ptr = tmp_6.create(|dst| {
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
                        let state: Ptr = view::cursor(begin2);
                        {
                            if ((*state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>())
                                .wrapping_add(1i32 as u32) as u64)
                                == view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len()
                            {
                                return *state.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        } else {
            if ffi::online_is_client(this) {
                let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let request = request_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                {
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(request, c_text(c"action")),
                        tmp_7.create(|dst| {
                            ffi::init_value_2(dst, c_text(c"join"));
                        }),
                    );
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(request, c_text(c"name")),
                        tmp_8.create(|dst| {
                            ffi::init_value_6(dst, profile.add(LOCAL_LOBBY_PROFILE_NAME));
                        }),
                    );
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(request, c_text(c"local_index")),
                        tmp_9.create(|dst| {
                            ffi::init_value_3(
                                dst,
                                (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len())
                                    .wrapping_sub(1i32 as u64)
                                    as u32,
                            );
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_submit_lobby_request(
                        this,
                        tmp_10.create(|dst| {
                            anonymous_namespace_encode(dst, request);
                        }),
                    );
                }
            }
        }
        ((255i32 as u64)
            .wrapping_add(view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len()))
        .wrapping_sub(1i32 as u64) as u32
    }
}

// Online::HasSpaceForLobbySlot
pub(crate) unsafe extern "C" fn online_has_space_for_lobby_slot(this: Ptr) -> bool {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
            || (*this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>()
                >= 4294967295u32.wrapping_sub(1i32 as u32))
        {
            return false;
        }
        // The common case needs no allocation. At capacity, count the union of
        // persisted slots and active seats that have not been recorded yet.
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            ((ffi::map_size(this.add(ONLINE_LOBBY_SLOTS))).wrapping_add(ffi::unordered_map_size(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            )) < (4096u32 as u64))
                || (view::elements::<104>(tmp.create(|dst| {
                    ffi::online_get_lobby_slots(dst, this);
                }))
                .len()
                    < (4096u32 as u64))
        }
    }
}

// Online::OpenLobbySlot
pub(crate) unsafe extern "C" fn online_open_lobby_slot(this: Ptr, mut actor: u32) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor) {
            return false;
        }
        if !ffi::online_is_active(this) && !ffi::online_ensure_local_session(this) {
            return false;
        }
        if !ffi::online_has_space_for_lobby_slot(this) {
            return false;
        }
        if ffi::online_is_client(this) {
            let msg_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let msg = msg_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(msg, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"open_slot"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(msg, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_3.create(|dst| {
                        anonymous_namespace_encode(dst, msg);
                    }),
                );
            }
            return true;
        }
        if !ffi::online_is_hosting(this) {
            return false;
        }
        ffi::online_sync_lobby_slot_definitions(this);
        let slot_2_storage = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_lobby_slot)));
        let slot_2 = slot_2_storage.create(|dst| {
            ffi::init_lobby_slot(dst);
        });
        *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = false;
        {
            let tmp_4 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
            *slot_2.add(LOBBY_SLOT_ID).cast::<u32>() = ffi::anonymous_namespace_lich_lobby_new_slot(
                tmp_5.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp_4.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                this.add(ONLINE_NEXT_LOCAL_PLAYER_ID),
            );
        }
        if *slot_2.add(LOBBY_SLOT_ID).cast::<u32>() == 4294967295u32 {
            return false;
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                slot_2.add(LOBBY_SLOT_UID),
                tmp_6.create(|dst| {
                    anonymous_namespace_new_slot_uid(dst, *slot_2.add(LOBBY_SLOT_ID).cast::<u32>());
                }),
            );
        }
        {
            let range1: Ptr = this.add(ONLINE_LOBBY_SLOTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_5(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>() =
                            crate::math::scalar::maximum::<u32>(
                                (slot_2.add(LOBBY_SLOT_ORDER)).cast::<u32>().read(),
                                (entry.add(PAIR_SECOND_2).add(LOBBY_SLOT_ORDER))
                                    .cast::<u32>()
                                    .read(),
                            );
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        {
            let place = slot_2.add(LOBBY_SLOT_ORDER);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        ffi::basic_string_assign_3(slot_2.add(LOBBY_SLOT_NAME), c_text(c"Open slot"));
        *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() = ffi::online_campaign_main_lobby_team(this);
        ffi::lobby_slot_assign(
            ffi::map_at_3(this.add(ONLINE_LOBBY_SLOTS), slot_2.add(LOBBY_SLOT_ID)),
            slot_2,
        );
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::AddLobbyBot
pub(crate) unsafe extern "C" fn online_add_lobby_bot(
    this: Ptr,
    name: Ptr,
    mut actor: u32,
    difficulty: i32,
) -> u32 {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ffi::online_lobby_migration_busy(this)
            || (!view::characters(name).is_empty()
                && !ffi::online_utility_is_valid_player_name(name))
        {
            return 4294967295u32;
        }
        if !ffi::online_is_active(this) && !ffi::online_ensure_local_session(this) {
            return 4294967295u32;
        }
        if (!ffi::online_is_hosting(this) || !ffi::online_is_lobby_host(this, actor))
            || !ffi::online_has_space_for_lobby_slot(this)
        {
            return 4294967295u32;
        }
        let bot_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let bot = bot_storage.create(|dst| {
            ffi::init_player_state_2(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            *bot.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() =
                ffi::anonymous_namespace_lich_lobby_new_slot(
                    tmp_2.create(|dst| {
                        ffi::roster_snapshot_view(
                            dst,
                            tmp.create(|dst| {
                                ffi::init_roster_snapshot(
                                    dst,
                                    *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                    this.add(ONLINE_LOBBY_SLOTS),
                                );
                            }),
                        );
                    }),
                    this.add(ONLINE_NEXT_LOCAL_PLAYER_ID),
                );
        }
        if *bot.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() == 4294967295u32 {
            return 4294967295u32;
        }
        *bot.add(PLAYER_STATE_PEER_ID).cast::<u8>() = 255i32 as u8;
        *bot.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = u32::MAX;
        *bot.add(PLAYER_STATE_IS_BOT).cast::<bool>() = true;
        *bot.add(PLAYER_STATE_SCREEN).cast::<i32>() = 0i32;
        *bot.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() = 1i32.wrapping_neg();
        *bot.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() = 1i32.wrapping_neg();
        *bot.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::basic_string_assign_2(bot.add(PLAYER_STATE_PLAYERNAME), name);
        if view::characters(bot.add(PLAYER_STATE_PLAYERNAME)).is_empty() {
            {
                let tmp_3 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                ffi::anonymous_namespace_lich_lobby_bot_name(
                    tmp_4.create(|dst| {
                        ffi::init_lobby_span_2(
                            dst,
                            (tmp_3.create(|dst| {
                                ffi::init_roster_snapshot_2(
                                    dst,
                                    *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                );
                            }))
                            .add(ROSTER_SNAPSHOT_PLAYERS),
                        );
                    }),
                    tmp_5.create(|dst| {
                        ffi::anonymous_namespace_string_sink(dst, bot.add(PLAYER_STATE_PLAYERNAME));
                    }),
                );
            }
        }
        *bot.add(PLAYER_STATE_TEAM).cast::<i32>() =
            if ffi::std_equal(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena"))
                || ffi::std_equal(
                    this.add(ONLINE_LOBBY_CAMPAIGN),
                    c_text(c"com-wolfire-arena"),
                )
            {
                (ffi::unordered_map_size(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                ))
                .wrapping_add(1i32 as u64) as i32
            } else {
                ffi::online_campaign_main_lobby_team(this)
            };
        ffi::player_state_assign(
            ffi::unordered_map_at_2(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                bot.add(PLAYER_STATE_PLAYER_ID),
            ),
            bot,
        );
        let slot_2: Ptr = ffi::map_at_3(
            this.add(ONLINE_LOBBY_SLOTS),
            bot.add(PLAYER_STATE_PLAYER_ID),
        );
        *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = true;
        *slot_2.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>() = difficulty;
        ffi::online_assign_lobby_bots(this);
        ffi::online_broadcast_lobby(this);
        *bot.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
    }
}

// Online::EstablishPeerPlayers
pub(crate) unsafe extern "C" fn online_establish_peer_players(
    this: Ptr,
    peer: u8,
    names: Ptr,
    requested_screens: Ptr,
) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        ffi::online_sync_lobby_slot_definitions(this);
        let screens_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let screens = screens_storage.create(|dst| {
            (if (peer as i32) == (ffi::online_local_peer_id(this) as i32) {
                {
                    ffi::online_local_lobby_screens(dst, this);
                }
            } else {
                ffi::init_vector_9(dst, requested_screens)
            });
        });
        let labels_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let labels = labels_storage.create(|dst| {
            ffi::init_vector_10(dst);
        });
        {
            let range1: Ptr = names;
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
                    let name: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_emplace_back(labels, name);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        let request_storage = std::pin::pin!(Storage::<48>::new(None));
        let request = request_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                ffi::init_lobby_span_3(dst.add(JOIN_REQUEST_NAMES), labels);
                ffi::init_lobby_span_4(dst.add(JOIN_REQUEST_SCREENS), screens);
                *dst.add(JOIN_REQUEST_PEER).cast::<u8>() = peer;
                *dst.add(JOIN_REQUEST_WAITING).cast::<bool>() = ffi::online_lobby_waiting(this);
                *dst.add(JOIN_REQUEST_LATE).cast::<bool>() =
                    *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>();
                *dst.add(JOIN_REQUEST_AUTOMATIC).cast::<bool>() =
                    *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>();
                *dst.add(JOIN_REQUEST_ARENA).cast::<bool>() =
                    ffi::std_equal(this.add(ONLINE_LOBBY_MODE), c_text(c"com-wolfire-arena"))
                        || ffi::std_equal(
                            this.add(ONLINE_LOBBY_CAMPAIGN),
                            c_text(c"com-wolfire-arena"),
                        );
                *dst.add(JOIN_REQUEST_DEFAULT_TEAM).cast::<i32>() =
                    ffi::online_campaign_main_lobby_team(this);
            };
        });
        let additions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let additions = additions_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            let _tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            !(ffi::anonymous_namespace_lich_lobby_join(
                tmp_2.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_roster_snapshot_3(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                                this.add(ONLINE_LOBBY_AUTHORITY),
                            );
                        }),
                    );
                }),
                request,
                this.add(ONLINE_NEXT_LOCAL_PLAYER_ID),
                additions,
                ffi::pointer_online_establish_peer_players_callback(),
            ) != 0i32)
        } {
            return false;
        }
        {
            let range1_2: Ptr = additions;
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
                        let mut id: u32 = *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                        *player.add(PLAYER_STATE_PEER_ID).cast::<u8>() = peer;
                        if (peer as i32) == (ffi::online_local_peer_id(this) as i32) {
                            *player.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                ffi::input_get_local_player_input_id(
                                    ffi::input_instance(),
                                    *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                                );
                            *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                (*player.add(PLAYER_STATE_SCREEN).cast::<i32>()).wrapping_sub(1i32);
                        }
                        ffi::player_state_assign_2(
                            ffi::unordered_map_at_2(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                (&raw mut id).cast::<u8>(),
                            ),
                            ffi::std_move(player),
                        );
                        if !ffi::online_lobby_waiting(this) {
                            party::late(id);
                        }
                        if (peer as i32) != (ffi::online_local_peer_id(this) as i32) {
                            ffi::online_assign_new_controller_for_player(this, id);
                        }
                    }
                }
                view::advance_cursor(begin1_2, 72);
            }
        }
        ffi::online_broadcast_lobby(this);
        true
    }
}
pub(crate) unsafe extern "C" fn online_establish_peer_players_callback(
    _environment: Ptr,
    ctx: Ptr,
    id: u32,
    index: u32,
    team: i32,
    screen: i32,
    name: Ptr,
) {
    unsafe {
        {
            let players: Ptr = ctx;
            ffi::vector_emplace_back_2(players);
            let p: Ptr = view::elements::<72>(players).back();
            *p.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = id;
            *p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = index;
            *p.add(PLAYER_STATE_TEAM).cast::<i32>() = team;
            *p.add(PLAYER_STATE_SCREEN).cast::<i32>() = screen;
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    p.add(PLAYER_STATE_PLAYERNAME),
                    tmp.create(|dst| {
                        lobby_text_str(dst, name);
                    }),
                );
            }
            *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// Online::AssignPeerAvatars
pub(crate) unsafe extern "C" fn online_assign_peer_avatars(this: Ptr, peer: u8) {
    unsafe {
        if ((!ffi::online_is_hosting(this) || *this.add(ONLINE_LOADING).cast::<bool>())
            || *this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
            || !(ffi::engine_is_level_loaded(ffi::engine_instance()))
        {
            return;
        }
        let ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let ids = ids_storage.create(|dst| {
            ffi::init_vector_11(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let _tmp_3 = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_lobby_avatar_order(
                tmp_2.create(|dst| {
                    ffi::init_lobby_span_2(
                        dst,
                        (tmp.create(|dst| {
                            ffi::init_roster_snapshot_2(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                            );
                        }))
                        .add(ROSTER_SNAPSHOT_PLAYERS),
                    );
                }),
                peer,
                *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>(),
                ids,
                online_assign_peer_avatars_callback as *const () as Ptr,
            );
        }
        {
            let range1: Ptr = ids;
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
                    let mut id: u32 = *view::cursor(begin1).cast::<u32>();
                    {
                        let state: Ptr = ffi::unordered_map_at_2(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                            (&raw mut id).cast::<u8>(),
                        );
                        if *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() != 1i32.wrapping_neg() {
                            ffi::online_remove_free_avatar_id(
                                this,
                                *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() as u32,
                            );
                            break 'body_1;
                        }
                        let mut avatar: i32 = 1i32.wrapping_neg();
                        let available: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_FREE_AVATARS);
                        let index: i32 = {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::anonymous_namespace_lich_lobby_choose_avatar(
                                tmp_4.create(|dst| {
                                    ffi::init_lobby_span_4(dst, available);
                                }),
                                id == *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>(),
                                *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>(),
                            )
                        };
                        if index >= 0i32 {
                            avatar =
                                *(view::elements::<4>(available).get(index as u64)).cast::<i32>();
                            {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_8.create(|dst| {
                                    ffi::vector_erase(
                                        dst,
                                        available,
                                        tmp_7.create(|dst| {
                                            ffi::init_normal_iterator(
                                                dst,
                                                tmp_6.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::cursor(tmp_5.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<4>(available)
                                                                    .first,
                                                            );
                                                        }))
                                                        .wrapping_offset(
                                                            ((index as i64) as isize)
                                                                .wrapping_mul(4),
                                                        ),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                });
                            }
                            ffi::vector_push_back_6(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_TAKEN_AVATARS),
                                (&raw mut avatar).cast::<u8>(),
                            );
                        }
                        if avatar == 1i32.wrapping_neg() {
                            avatar = ffi::online_create_character(this);
                        }
                        if avatar == 1i32.wrapping_neg() {
                            break 'body_1;
                        }
                        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                        ffi::anonymous_namespace_capture_natural_player_team(
                            graph,
                            this.add(ONLINE_LEVEL_NAME),
                            avatar,
                        );
                        ffi::online_possess_avatar(this, id, avatar);
                        if id == *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() {
                            *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = avatar;
                        }
                        if (peer as i32) == (ffi::online_local_peer_id(this) as i32) {
                            ffi::anonymous_namespace_seed_local_view(
                                graph,
                                state,
                                ffi::online_campaign_main_avatar_id(this),
                            );
                        }
                        ffi::online_apply_assigned_team(this, avatar);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::online_assign_lobby_bots(this);
    }
}
pub(crate) unsafe extern "C" fn online_assign_peer_avatars_callback(ctx: Ptr, mut id: u32) {
    unsafe {
        {
            if !party::watching(id) {
                ffi::vector_push_back_10(ctx, (&raw mut id).cast::<u8>());
            }
        }
    }
}

// Online::SyncLobbySlotDefinitions
pub(crate) unsafe extern "C" fn online_sync_lobby_slot_definitions(this: Ptr) {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return;
        }
        let current_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
        let current = current_storage.create(|dst| {
            ffi::init_roster_snapshot(
                dst,
                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                this.add(ONLINE_LOBBY_SLOTS),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_sync(
                tmp.create(|dst| {
                    ffi::roster_snapshot_view(dst, current);
                }),
                tmp_2.create(|dst| {
                    zero_bytes(dst, 16);
                }),
                true,
                this.add(ONLINE_LOBBY_SLOTS),
                self::anonymous_namespace_put_slot as *const () as Ptr,
            );
        }
    }
}

// Online::GetLobbySlot
pub(crate) unsafe extern "C" fn online_get_lobby_slot(this: Ptr, mut id: u32) -> Ptr {
    unsafe {
        let slot_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let slot_2 = slot_2_storage.create(|dst| {
            ffi::map_find_2(
                dst,
                this.add(ONLINE_LOBBY_SLOTS),
                (&raw mut id).cast::<u8>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_equal_3(
                slot_2,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(ONLINE_LOBBY_SLOTS));
                }),
            ) {
                NULL
            } else {
                ffi::rb_tree_const_iterator_get_2(slot_2).add(PAIR_SECOND_2)
            }
        }
    }
}

// Online::GetLobbySlots
pub(crate) unsafe extern "C" fn online_get_lobby_slots(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let output_2_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_output)));
        let output_2 = output_2_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = this.add(ONLINE_LOBBY_SLOTS);
                ffi::init_vector_12(dst.add(8));
            };
        });
        ffi::vector_reserve_3(output_2.add(8), ffi::map_size(this.add(ONLINE_LOBBY_SLOTS)));
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            let _tmp_4 = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_lobby_sync(
                tmp_2.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                tmp_3.create(|dst| {
                    zero_bytes(dst, 16);
                }),
                false,
                output_2,
                online_get_lobby_slots_callback as *const () as Ptr,
            );
        }
        ffi::init_vector_13(output, ffi::std_move_2(output_2.add(8)));
        output
    }
}
pub(crate) unsafe extern "C" fn online_get_lobby_slots_callback(p: Ptr, view: Ptr, _n: u32) {
    unsafe {
        {
            let out_value: Ptr = p;
            let old_storage = std::pin::pin!(Storage::<8>::new(None));
            let old = old_storage.create(|dst| {
                ffi::map_find_2(dst, *out_value.add(0).cast::<Ptr>(), view.add(SLOT_VIEW_ID));
            });
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_lobby_slot)));
                let tmp_3 = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_lobby_slot)));
                ffi::vector_push_back_11(
                    out_value.add(8),
                    if ffi::std_equal_3(
                        old,
                        tmp.create(|dst| {
                            ffi::map_end_2(dst, *out_value.add(0).cast::<Ptr>());
                        }),
                    ) {
                        tmp_2.create(|dst| {
                            {
                                zero_bytes(dst, 104);
                                *dst.add(LOBBY_SLOT_ID).cast::<u32>() = 0i32 as u32;
                                *dst.add(LOBBY_SLOT_ORDER).cast::<u32>() = 0i32 as u32;
                                ffi::init_basic_string_2(dst.add(LOBBY_SLOT_UID));
                                ffi::init_basic_string_2(dst.add(LOBBY_SLOT_NAME));
                                *dst.add(LOBBY_SLOT_TEAM).cast::<i32>() = 1i32;
                                *dst.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>() = false;
                                *dst.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = 0i32;
                                *dst.add(LOBBY_SLOT_SWITCHING_BODY).cast::<i32>() =
                                    1i32.wrapping_neg();
                                *dst.add(LOBBY_SLOT_OBSERVED_DOWN).cast::<bool>() = false;
                                *dst.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = true;
                                *dst.add(LOBBY_SLOT_BOT_AI).cast::<i32>() = LOBBY;
                                *dst.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>() = LOBBY;
                            };
                        })
                    } else {
                        tmp_3.create(|dst| {
                            ffi::init_lobby_slot_2(
                                dst,
                                ffi::rb_tree_const_iterator_get_2(old).add(PAIR_SECOND_2),
                            );
                        })
                    },
                );
            }
            ffi::anonymous_namespace_set_slot(view::elements::<104>(out_value.add(8)).back(), view);
        }
    }
}

// Online::SaveLobbySlots
pub(crate) unsafe extern "C" fn online_save_lobby_slots(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let meta_storage = std::pin::pin!(Storage::<16>::new(None));
        let meta = meta_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(SLOT_META_HOST).cast::<u32>() = *this
                    .add(ONLINE_LOBBY_AUTHORITY)
                    .add(STATE_HOST)
                    .cast::<u32>();
                *dst.add(SLOT_META_NEXT).cast::<u32>() =
                    *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>();
                *dst.add(SLOT_META_STYLE).cast::<i32>() =
                    *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>();
                *dst.add(SLOT_META_AUTOMATIC).cast::<bool>() =
                    *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>();
                *dst.add(SLOT_META_LATE).cast::<bool>() =
                    *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>();
            };
        });
        let data_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let data = data_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_save(
                tmp_2.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                tmp_3.create(|dst| {
                    copy_bytes(meta, dst, 16);
                }),
                tmp_4.create(|dst| {
                    ffi::anonymous_namespace_string_sink(dst, data);
                }),
            );
        }
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_value(dst);
        });
        if !ffi::reader_parse(data, result_2, false) {
            ffi::init_value(output);
            return output;
        }
        party::save(&mut *result_2.cast());
        ffi::local_profiles_save_slots(result_2);
        ffi::init_value_7(output, result_2);
        output
    }
}

// Online::StageLobbySlots
pub(crate) unsafe extern "C" fn online_stage_lobby_slots(
    this: Ptr,
    saved: Ptr,
    slots: Ptr,
    players: Ptr,
    authority: Ptr,
    next: Ptr,
) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        let staged_storage = std::pin::pin!(Storage::<24>::new(None));
        let staged = staged_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(STAGED_LOBBY_CURRENT).cast::<Ptr>() =
                    *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
                *dst.add(STAGED_LOBBY_SLOTS).cast::<Ptr>() = slots;
                *dst.add(STAGED_LOBBY_PLAYERS).cast::<Ptr>() = players;
            };
        });
        let roles_storage = std::pin::pin!(Storage::<1028>::new(None));
        let roles = roles_storage.create(|dst| {
            ffi::init_roles(dst, this.add(ONLINE_LOBBY_AUTHORITY));
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(None));
            !(ffi::anonymous_namespace_lich_lobby_stage(
                tmp_2.create(|dst| {
                    ffi::init_lobby_text(
                        dst,
                        tmp.create(|dst| {
                            anonymous_namespace_encode(dst, saved);
                        }),
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                roles,
                next,
                staged,
                crate::online::lobby::anonymous_namespace_put_staged as *const () as Ptr,
            ) != 0i32)
        } {
            return false;
        }
        ffi::roles_apply(roles, authority);
        true
    }
}

// Online::ValidateLobbySlots
pub(crate) unsafe extern "C" fn online_validate_lobby_slots(this: Ptr, saved: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_active(this) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                return ffi::anonymous_namespace_lich_lobby_accepts(
                    tmp_2.create(|dst| {
                        ffi::init_lobby_text(
                            dst,
                            tmp.create(|dst| {
                                anonymous_namespace_encode(dst, saved);
                            }),
                        );
                    }),
                    view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len(),
                ) != 0i32;
            }
        }
        let slots_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let slots = slots_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let players_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let players = players_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        let roles_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_state)));
        let roles = roles_storage.create(|dst| {
            ffi::init_state(dst);
        });
        let mut next: u32 = 0u32;
        ffi::online_stage_lobby_slots(
            this,
            saved,
            slots,
            players,
            roles,
            (&raw mut next).cast::<u8>(),
        )
    }
}

// Online::RestoreLobbySlots
pub(crate) unsafe extern "C" fn online_restore_lobby_slots(this: Ptr, saved: Ptr) -> bool {
    unsafe {
        let restoring_solo: bool = (ffi::online_single_player_run(this)
            && ffi::online_is_local_only_session(this))
            && ffi::session_saves_has_solo_roster();
        if ((!ffi::online_lobby_waiting(this) && !restoring_solo)
            || ffi::online_lobby_migration_busy(this))
            || ffi::engine_is_level_loaded(ffi::engine_instance())
        {
            return false;
        }
        let slots_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let slots = slots_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let players_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let players = players_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        let authority_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_state)));
        let authority = authority_storage.create(|dst| {
            ffi::init_state(dst);
        });
        let mut next: u32 = 0u32;
        if !(ffi::online_stage_lobby_slots(
            this,
            saved,
            slots,
            players,
            authority,
            (&raw mut next).cast::<u8>(),
        )) {
            return false;
        }
        let observers = party::observers(this);
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different_2(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        ffi::online_release_menu_pause(
                            this,
                            *entry.add(PAIR_FIRST_3).cast::<u32>(),
                        );
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        ffi::map_assign(this.add(ONLINE_LOBBY_SLOTS), ffi::std_move_3(slots));
        ffi::local_profiles_load_slots(saved);
        ffi::unordered_map_clear_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
        );
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::unordered_map_insert(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                tmp.create(|dst| {
                    ffi::map_begin_4(dst, players);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_4(dst, players);
                }),
            );
        }
        ffi::unordered_map_clear_3(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
        );
        ffi::state_assign(this.add(ONLINE_LOBBY_AUTHORITY), ffi::std_move_4(authority));
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>() =
                ffi::value_as_int(tmp_4.create(|dst| {
                    ffi::value_get(
                        dst,
                        saved,
                        c_text(c"ai_style"),
                        tmp_3.create(|dst| {
                            ffi::init_value_5(dst, MODE);
                        }),
                    );
                }));
        }
        *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at(saved, c_text(c"auto_admit")));
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>() =
                ffi::value_as_bool(tmp_6.create(|dst| {
                    ffi::value_get(
                        dst,
                        saved,
                        c_text(c"allow_latecomers"),
                        tmp_5.create(|dst| {
                            ffi::init_value_4(dst, true);
                        }),
                    );
                }));
        }
        party::restore(this, &*saved.cast(), observers);
        *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() = next;
        ffi::map_clear_4(ffi::global_initialized_appearances());
        if !(ffi::map_count_2(
            this.add(ONLINE_LOBBY_SLOTS),
            this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID),
        ) != 0u64)
        {
            *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() = *this
                .add(ONLINE_LOBBY_AUTHORITY)
                .add(STATE_HOST)
                .cast::<u32>();
        }
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::online_apply_local_lobby_screens(this);
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyAllowLatecomers
pub(crate) unsafe extern "C" fn online_set_lobby_allow_latecomers(
    this: Ptr,
    allow: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor) {
            return false;
        }
        if !ffi::online_is_active(this) && !ffi::online_ensure_local_session(this) {
            return false;
        }
        if ffi::online_is_client(this) {
            let msg_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let msg = msg_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(msg, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"latecomers"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(msg, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(msg, c_text(c"allow")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, allow);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, msg);
                    }),
                );
            }
        } else {
            *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>() = allow;
            ffi::online_broadcast_lobby(this);
        }
        true
    }
}

// Online::SetLobbyAutoAdmission
pub(crate) unsafe extern "C" fn online_set_lobby_auto_admission(
    this: Ptr,
    automatic: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (!ffi::online_lobby_waiting(this) || ffi::online_lobby_migration_busy(this))
            || !ffi::online_is_lobby_host(this, actor)
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"slot_admission"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"automatic")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, automatic);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        if !ffi::online_is_hosting(this) {
            return false;
        }
        *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>() = automatic;
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyBotDifficulty
pub(crate) unsafe extern "C" fn online_set_lobby_bot_difficulty(
    this: Ptr,
    mut id: u32,
    choice: i32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        let slot_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let slot_2 = slot_2_storage.create(|dst| {
            ffi::map_find_3(
                dst,
                this.add(ONLINE_LOBBY_SLOTS),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (((((!ffi::online_lobby_waiting(this) || ffi::online_lobby_migration_busy(this))
                || !ffi::online_is_lobby_host(this, actor))
                || ffi::std_equal_4(
                    slot_2,
                    tmp.create(|dst| {
                        ffi::map_end_3(dst, this.add(ONLINE_LOBBY_SLOTS));
                    }),
                ))
                || !(*ffi::rb_tree_iterator_get(slot_2)
                    .add(PAIR_SECOND_2)
                    .add(LOBBY_SLOT_IS_BOT)
                    .cast::<bool>()))
                || (choice < LOBBY))
                || (choice > INSANE)
        } {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp_2.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"bot_difficulty"));
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"id")),
                    tmp_4.create(|dst| {
                        ffi::init_value_3(dst, id);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"choice")),
                    tmp_5.create(|dst| {
                        ffi::init_value_5(dst, choice);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_6.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
        } else {
            if *ffi::rb_tree_iterator_get(slot_2)
                .add(PAIR_SECOND_2)
                .add(LOBBY_SLOT_BOT_DIFFICULTY)
                .cast::<i32>()
                != choice
            {
                *ffi::rb_tree_iterator_get(slot_2)
                    .add(PAIR_SECOND_2)
                    .add(LOBBY_SLOT_BOT_DIFFICULTY)
                    .cast::<i32>() = choice;
                ffi::online_broadcast_lobby(this);
            }
        }
        true
    }
}

// Online::SetLobbyAIStyle
pub(crate) unsafe extern "C" fn online_set_lobby_ai_style(
    this: Ptr,
    mut id: u32,
    choice: i32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ((!ffi::online_lobby_waiting(this) || ffi::online_lobby_migration_busy(this))
            || !ffi::online_is_lobby_host(this, actor))
            || (choice > PV_P)
        {
            return false;
        }
        let global: bool = id == 4294967295u32;
        let slot_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let slot_2 = slot_2_storage.create(|dst| {
            ffi::map_find_3(
                dst,
                this.add(ONLINE_LOBBY_SLOTS),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (choice < (if global { MODE } else { LOBBY }))
                || (!global
                    && (ffi::std_equal_4(
                        slot_2,
                        tmp.create(|dst| {
                            ffi::map_end_3(dst, this.add(ONLINE_LOBBY_SLOTS));
                        }),
                    ) || !(*ffi::rb_tree_iterator_get(slot_2)
                        .add(PAIR_SECOND_2)
                        .add(LOBBY_SLOT_IS_BOT)
                        .cast::<bool>())))
        } {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp_2.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"ai_style"));
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"id")),
                    tmp_4.create(|dst| {
                        ffi::init_value_3(dst, id);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"choice")),
                    tmp_5.create(|dst| {
                        ffi::init_value_5(dst, choice);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_6.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
        } else {
            let selected: Ptr = if global {
                this.add(ONLINE_LOBBY_AI_STYLE)
            } else {
                ffi::rb_tree_iterator_get(slot_2)
                    .add(PAIR_SECOND_2)
                    .add(LOBBY_SLOT_BOT_AI)
            };
            if *selected.cast::<i32>() != choice {
                *selected.cast::<i32>() = choice;
                ffi::online_broadcast_lobby(this);
            }
        }
        true
    }
}

// Online::LobbyBotUsesPvP
pub(crate) unsafe extern "C" fn online_lobby_bot_uses_pv_p(this: Ptr, id: u32) -> bool {
    unsafe {
        let slot_2: Ptr = ffi::online_get_lobby_slot(this, id);
        !slot_2.is_null()
            && (ffi::anonymous_namespace_lich_lobby_style(
                *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>(),
                *slot_2.add(LOBBY_SLOT_BOT_AI).cast::<i32>(),
                *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>(),
                (ffi::online_is_competitive(this) || ffi::online_is_survival_mode(this))
                    || ffi::online_is_campaign_play_mode(this),
            ) != 0i32)
    }
}

// Online::LobbyBotBaseDifficulty
pub(crate) unsafe extern "C" fn online_lobby_bot_base_difficulty(this: Ptr, id: u32) -> f32 {
    unsafe { bot_settings(this, id).0 }
}

pub(crate) unsafe fn bot_starting_rank(this: Ptr, id: u32) -> i32 {
    unsafe { bot_settings(this, id).1 }
}

// Numeric difficulty remains in [0,1]. A separate rank lets a Mode bot
// pick the mode's authored setting even if the lobby uses Insane.
unsafe fn bot_settings(this: Ptr, id: u32) -> (f32, i32) {
    unsafe {
        let slot_2: Ptr = ffi::online_get_lobby_slot(this, id);
        let choice: i32 = if !slot_2.is_null() {
            *slot_2.add(LOBBY_SLOT_BOT_DIFFICULTY).cast::<i32>()
        } else {
            LOBBY
        };
        let mut mode_default: Ptr = NULL;
        if choice == MODE {
            {
                let mode: Ptr = ffi::mod_loading_get_session_feature(
                    ffi::mod_loading_instance(),
                    this.add(ONLINE_LOBBY_MODE),
                );
                if !mode.is_null() {
                    let setting_storage = std::pin::pin!(Storage::<8>::new(None));
                    let setting = {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        setting_storage.create(|dst| {
                            ffi::map_find_4(
                                dst,
                                mode.add(SESSION_CONTRACT_RULES),
                                tmp.create(|dst| {
                                    ffi::init_basic_string_4(dst, c_text(c"bot_base_difficulty"));
                                }),
                            );
                        })
                    };
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_6(
                            setting,
                            tmp_2.create(|dst| {
                                ffi::map_end_5(dst, mode.add(SESSION_CONTRACT_RULES));
                            }),
                        )
                    } {
                        mode_default =
                            ffi::rb_tree_const_iterator_get_3(setting).add(PAIR_SECOND_4);
                    }
                }
            }
        }
        let level = ffi::anonymous_namespace_lich_lobby_difficulty(
            choice,
            mode_default,
            crate::internal::config::lookup::float("game_difficulty"),
        );
        let inherits = choice == LOBBY || (choice == MODE && mode_default.is_null());
        let rank = if choice == INSANE
            || (inherits && crate::internal::config::lookup::boolean("insane_ai"))
        {
            3
        } else {
            (level.clamp(0.0, 1.0) * 2.) as i32
        };
        (level, rank)
    }
}

// Online::SetLobbySlotPlayer
pub(crate) unsafe extern "C" fn online_set_lobby_slot_player(
    this: Ptr,
    mut id: u32,
    player: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ((!ffi::online_is_active(this) || ffi::online_lobby_migration_busy(this))
            || !ffi::online_is_lobby_host(this, actor))
            || !(ffi::map_count_2(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id).cast::<u8>()) != 0u64)
        {
            return false;
        }
        let occupied_storage = std::pin::pin!(Storage::<8>::new(None));
        let occupied = occupied_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                occupied,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) && !(*ffi::node_iterator_get(occupied)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
        } {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp_2.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"slot_kind"));
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"id")),
                    tmp_4.create(|dst| {
                        ffi::init_value_3(dst, id);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"player")),
                    tmp_5.create(|dst| {
                        ffi::init_value_4(dst, player);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_6.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        let slot_2: Ptr = ffi::map_at_6(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id).cast::<u8>());
        if (*slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() as i32) == (!player as i32) {
            return true;
        }
        if *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() != 0i32 {
            *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() =
                *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>();
            *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>() = true;
            *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = 0i32;
        }
        if player {
            ffi::online_retire_slot_bot(this, id);
        } else {
            let bot_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let bot = bot_storage.create(|dst| {
                ffi::init_player_state_2(dst);
            });
            *bot.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = id;
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    bot.add(PLAYER_STATE_PLAYERNAME),
                    if ffi::std_equal(slot_2.add(LOBBY_SLOT_NAME), c_text(c"Open slot")) {
                        tmp_8.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"Bot "),
                                tmp_7.create(|dst| {
                                    ffi::std_to_string(
                                        dst,
                                        *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>(),
                                    );
                                }),
                            );
                        })
                    } else {
                        tmp_9.create(|dst| {
                            ffi::init_basic_string_5(dst, slot_2.add(LOBBY_SLOT_NAME));
                        })
                    },
                );
            }
            *bot.add(PLAYER_STATE_TEAM).cast::<i32>() = *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>();
            *bot.add(PLAYER_STATE_IS_BOT).cast::<bool>() = true;
            *bot.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = u32::MAX;
            *bot.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
            *bot.add(PLAYER_STATE_SCREEN).cast::<i32>() = 0i32;
            *bot.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() = {
                let place = bot.add(PLAYER_STATE_CAMERA_ID);
                *place.cast::<i32>() = 1i32.wrapping_neg();
                *place.cast::<i32>()
            };
            ffi::player_state_assign(
                ffi::unordered_map_at_2(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id).cast::<u8>(),
                ),
                bot,
            );
        }
        *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = !player;
        if !player {
            ffi::online_assign_lobby_bots(this);
        }
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SwapLobbySlots
pub(crate) unsafe extern "C" fn online_swap_lobby_slots(
    this: Ptr,
    mut first: u32,
    mut second: u32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        let admit =
            !ffi::online_lobby_waiting(this) && party::watching(first) && party::open(this, second);
        if (((((!ffi::online_lobby_waiting(this) && !admit)
            || ffi::online_lobby_migration_busy(this))
            || !ffi::online_is_lobby_host(this, actor))
            || (first == second))
            || !(ffi::map_count_2(this.add(ONLINE_LOBBY_SLOTS), (&raw mut first).cast::<u8>())
                != 0u64))
            || !(ffi::map_count_2(this.add(ONLINE_LOBBY_SLOTS), (&raw mut second).cast::<u8>())
                != 0u64)
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"slot_swap"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"first")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, first);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"second")),
                    tmp_4.create(|dst| {
                        ffi::init_value_3(dst, second);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_5.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        let occupants_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let occupants = occupants_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_7.create(|dst| {
                {
                    let items = tmp_6.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<u32>() = first;
                            *dst.add(4).cast::<u32>() = second;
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
                    let mut id: u32 = *begin1.cast::<u32>();
                    {
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = found_storage.create(|dst| {
                            ffi::unordered_map_find_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                (&raw mut id).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_different_2(
                                found,
                                tmp_8.create(|dst| {
                                    ffi::unordered_map_end_2(
                                        dst,
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_PLAYER_STATES),
                                    );
                                }),
                            )
                        } {
                            ffi::player_state_assign(
                                ffi::map_at_4(occupants, (&raw mut id).cast::<u8>()),
                                ffi::node_iterator_get(found).add(PAIR_SECOND_3),
                            );
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        let roles_storage = std::pin::pin!(Storage::<1028>::new(None));
        let roles = roles_storage.create(|dst| {
            ffi::init_roles(dst, this.add(ONLINE_LOBBY_AUTHORITY));
        });
        if !(ffi::anonymous_namespace_lich_lobby_swap(
            first,
            second,
            ffi::map_count_3(occupants, (&raw mut first).cast::<u8>()) != 0u64,
            ffi::map_count_3(occupants, (&raw mut second).cast::<u8>()) != 0u64,
            roles,
        ) != 0i32)
        {
            return false;
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
            let range1_2: Ptr = tmp_10.create(|dst| {
                {
                    let items = tmp_9.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<u32>() = first;
                            *dst.add(4).cast::<u32>() = second;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin1_2: Ptr = ffi::initializer_list_begin(range1_2);
            let end1_2: Ptr = ffi::initializer_list_end(range1_2);
            while begin1_2 != end1_2 {
                {
                    let mut target: u32 = *begin1_2.cast::<u32>();
                    {
                        let mut source: u32 = if target == first { second } else { first };
                        ffi::unordered_map_erase(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                            (&raw mut target).cast::<u8>(),
                        );
                        ffi::unordered_map_erase_2(
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_INPUTS),
                            (&raw mut target).cast::<u8>(),
                        );
                        let slot_2: Ptr = ffi::map_at_6(
                            this.add(ONLINE_LOBBY_SLOTS),
                            (&raw mut target).cast::<u8>(),
                        );
                        if ffi::map_count_3(occupants, (&raw mut source).cast::<u8>()) != 0u64 {
                            let bound_storage =
                                std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                            let bound = bound_storage.create(|dst| {
                                ffi::init_player_state(
                                    dst,
                                    ffi::map_at_7(occupants, (&raw mut source).cast::<u8>()),
                                );
                            });
                            *bound.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() = target;
                            *bound.add(PLAYER_STATE_TEAM).cast::<i32>() =
                                *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>();
                            *bound.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
                            ffi::player_state_assign(
                                ffi::unordered_map_at_2(
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_PLAYER_STATES),
                                    (&raw mut target).cast::<u8>(),
                                ),
                                bound,
                            );
                            *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() =
                                *bound.add(PLAYER_STATE_IS_BOT).cast::<bool>();
                            ffi::basic_string_assign_2(
                                slot_2.add(LOBBY_SLOT_NAME),
                                bound.add(PLAYER_STATE_PLAYERNAME),
                            );
                        } else {
                            *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() = false;
                        }
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        ffi::local_profiles_swap(first, second);
        ffi::roles_apply(roles, this.add(ONLINE_LOBBY_AUTHORITY));
        party::moved(first, second);
        if admit {
            return party::action(this, b"admit", second, 0, actor);
        }
        ffi::online_apply_local_lobby_screens(this);
        ffi::online_broadcast_lobby(this);
        true
    }
}

// ReadLayout
pub(crate) unsafe extern "C" fn read_layout(message: Ptr) -> u32 {
    unsafe {
        if !(ffi::value_is_int(ffi::value_at(message, c_text(c"layout")))) {
            return ORIGINAL;
        }
        let layout: i32 = ffi::value_as_int(ffi::value_at(message, c_text(c"layout")));
        if (layout >= (ORIGINAL as i32)) && (layout <= (PV_P_WEAPONS as i32)) {
            layout as u32
        } else {
            ORIGINAL
        }
    }
}

// Online::LobbySaveSlot
pub(crate) unsafe extern "C" fn online_lobby_save_slot(this: Ptr) -> i32 {
    unsafe {
        if !ffi::online_lobby_waiting(this) {
            return 1i32.wrapping_neg();
        }
        if ffi::online_is_client(this) {
            *this.add(ONLINE_REMOTE_LOBBY_SAVE_SLOT).cast::<i32>()
        } else {
            ffi::session_saves_lobby_slot(
                this.add(ONLINE_LOBBY_MODE),
                this.add(ONLINE_LOBBY_CAMPAIGN),
                this.add(ONLINE_LOBBY_MAP),
                *this.add(ONLINE_LOBBY_BUILD).cast::<bool>(),
            )
        }
    }
}

// Online::LobbyPayload
pub(crate) unsafe extern "C" fn online_lobby_payload(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let message = message_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"snapshot"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"waiting")),
                tmp_2.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_WAITING).cast::<bool>());
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"save_slot")),
                tmp_3.create(|dst| {
                    ffi::init_value_5(dst, ffi::online_lobby_save_slot(this));
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"mode")),
                tmp_4.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_LOBBY_MODE));
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"campaign")),
                tmp_5.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_LOBBY_CAMPAIGN));
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"map")),
                tmp_6.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_LOBBY_MAP));
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"layout")),
                tmp_7.create(|dst| {
                    ffi::init_value_5(dst, *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() as i32);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"build")),
                tmp_8.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_BUILD).cast::<bool>());
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"allow_all_pause")),
                tmp_9.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>());
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"honour_mode")),
                tmp_10.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>());
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"force_teams")),
                tmp_11.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>());
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"mode_settings")),
                tmp_12.create(|dst| {
                    ffi::online_lobby_mode_settings(dst, this);
                }),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"session_mods")),
                tmp_13.create(|dst| {
                    ffi::session_mods_snapshot(dst, NETWORK);
                }),
            );
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"host_controls_teams")),
                tmp_14.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"slot_definitions")),
                tmp_15.create(|dst| {
                    ffi::online_save_lobby_slots(dst, this);
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"profiles")),
                tmp_16.create(|dst| {
                    ffi::local_profiles_public_state(dst);
                }),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"match_settings")),
                tmp_17.create(|dst| {
                    ffi::init_value_8(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            for key in CAMPAIGN_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        if {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_match_setting_available(tmp_18.create(|dst| {
                                ffi::init_basic_string_4(dst, key_value);
                            }))
                        } {
                            {
                                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_21 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(
                                        ffi::value_at_2(message, c_text(c"match_settings")),
                                        key_value,
                                    ),
                                    tmp_21.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            tmp_20.create(|dst| {
                                                ffi::string_variant_str(
                                                    dst,
                                                    ffi::config_at(
                                                        ffi::global_config(),
                                                        tmp_19.create(|dst| {
                                                            ffi::init_basic_string_4(
                                                                dst, key_value,
                                                            );
                                                        }),
                                                    ),
                                                );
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
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"decision_host")),
                tmp_22.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        *this
                            .add(ONLINE_LOBBY_AUTHORITY)
                            .add(STATE_HOST)
                            .cast::<u32>(),
                    );
                }),
            );
        }
        let scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        {
            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"cutscene")),
                tmp_23.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        (((*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()
                            && !(*this.add(ONLINE_LOADING).cast::<bool>()))
                            && !scene.is_null())
                            && !(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
                            && ffi::level_dialogue_camera_control(
                                *scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            ),
                    );
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"campaign_main_player")),
                tmp_24.create(|dst| {
                    ffi::init_value_3(dst, *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>());
                }),
            );
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"campaign_main_object")),
                tmp_25.create(|dst| {
                    ffi::init_value_5(
                        dst,
                        ffi::online_get_original_id(
                            this,
                            *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>(),
                        ),
                    );
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"leaders")),
                tmp_26.create(|dst| {
                    ffi::init_value_8(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_2: Ptr = this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end(dst, range1_2);
            });
            while ffi::std_different(begin1_2, end1_2) {
                {
                    let leader: Ptr = ffi::rb_tree_const_iterator_star(begin1_2);
                    {
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"peer")),
                                tmp_27.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *leader.add(PAIR_FIRST).cast::<u8>() as i32,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"player")),
                                tmp_28.create(|dst| {
                                    ffi::init_value_3(dst, *leader.add(PAIR_SECOND).cast::<u32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(message, c_text(c"leaders")), row);
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1_2);
            }
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"natural_team")),
                tmp_29.create(|dst| {
                    ffi::init_value_6(dst, ffi::global_natural_player_team());
                }),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"level"),
                ),
                tmp_30.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_LEVEL_NAME));
                }),
            );
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"main_tags"),
                ),
                tmp_32.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        tmp_31.create(|dst| {
                            ffi::online_campaign_faction_main_tags(dst, this);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"main_team"),
                ),
                tmp_33.create(|dst| {
                    ffi::init_value_5(dst, ffi::online_campaign_main_lobby_team(this));
                }),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"anchor_player"),
                ),
                tmp_34.create(|dst| {
                    ffi::init_value_3(dst, ffi::online_campaign_faction_anchor_player(this));
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"prefix"),
                ),
                tmp_36.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        tmp_35.create(|dst| {
                            ffi::online_campaign_faction_prefix(dst, this);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                    c_text(c"enemies"),
                ),
                tmp_37.create(|dst| {
                    ffi::init_value_8(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1_3: Ptr = tmp_38.create(|dst| {
                ffi::online_campaign_enemy_faction_profiles(dst, this);
            });
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let profile: Ptr = view::cursor(begin1_3);
                    {
                        {
                            let tmp_39 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at_2(
                                    ffi::value_at_2(message, c_text(c"campaign_factions")),
                                    c_text(c"enemies"),
                                ),
                                tmp_39.create(|dst| {
                                    ffi::init_value_6(dst, profile);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_3, 32);
            }
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"mode_teams")),
                tmp_40.create(|dst| {
                    ffi::init_value_8(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_4: Ptr = this.add(ONLINE_MODE_TEAMS);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                ffi::unordered_map_begin_3(dst, range1_4);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                ffi::unordered_map_end_3(dst, range1_4);
            });
            while ffi::std_detail_different_3(begin1_4, end1_4) {
                {
                    let assignment: Ptr = ffi::node_const_iterator_star_2(begin1_4);
                    {
                        let row_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_2 = row_2_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_41 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row_2, c_text(c"object")),
                                tmp_41.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *assignment.add(PAIR_FIRST_4).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row_2, c_text(c"team")),
                                tmp_42.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *assignment.add(PAIR_SECOND_5).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(message, c_text(c"mode_teams")), row_2);
                    }
                }
                ffi::node_const_iterator_next_2(begin1_4);
            }
        }
        {
            let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"frozen")),
                tmp_43.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_TIME_FROZEN).cast::<bool>());
                }),
            );
        }
        {
            let tmp_44 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"players")),
                tmp_44.create(|dst| {
                    ffi::init_value_8(dst, ARRAY_VALUE);
                }),
            );
        }
        if *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() != NULL {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2);
                });
                while ffi::std_detail_different_2(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            let p: Ptr = entry.add(PAIR_SECOND_3);
                            let row_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row_3 = row_3_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_45 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"id")),
                                    tmp_45.create(|dst| {
                                        ffi::init_value_3(
                                            dst,
                                            *entry.add(PAIR_FIRST_3).cast::<u32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_46 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"peer")),
                                    tmp_46.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            *p.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_47 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"local_index")),
                                    tmp_47.create(|dst| {
                                        ffi::init_value_3(
                                            dst,
                                            *p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_48 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"name")),
                                    tmp_48.create(|dst| {
                                        ffi::init_value_6(dst, p.add(PLAYER_STATE_PLAYERNAME));
                                    }),
                                );
                            }
                            {
                                let tmp_49 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"team")),
                                    tmp_49.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            *p.add(PLAYER_STATE_TEAM).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_50 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"screen")),
                                    tmp_50.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            *p.add(PLAYER_STATE_SCREEN).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_51 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"connected")),
                                    tmp_51.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *p.add(PLAYER_STATE_CONNECTED).cast::<bool>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_52 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"bot")),
                                    tmp_52.create(|dst| {
                                        ffi::init_value_4(
                                            dst,
                                            *p.add(PLAYER_STATE_IS_BOT).cast::<bool>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_53 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"object")),
                                    tmp_53.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            ffi::online_get_original_id(
                                                this,
                                                *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                            ),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_54 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"controller")),
                                    tmp_54.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            *p.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_55 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"camera")),
                                    tmp_55.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            *p.add(PLAYER_STATE_CAMERA_ID).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            ffi::value_append(ffi::value_at_2(message, c_text(c"players")), row_3);
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        party::publish(&mut *message.cast(), ffi::online_lobby_migration_busy(this));
        anonymous_namespace_encode(output, message);
        output
    }
}

// Online::BroadcastLobby
pub(crate) unsafe extern "C" fn online_broadcast_lobby(this: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(this) || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>() == NULL)
        {
            return;
        }
        ffi::local_profiles_sync_roster();
        ffi::online_sync_lobby_slot_definitions(this);
        ffi::online_refresh_lobby_authorities(this);
        let mut humans: u32 = 0u32;
        let mut openings: u32 = 0u32;
        {
            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
            ffi::anonymous_namespace_lich_lobby_counts(
                tmp_2.create(|dst| {
                    ffi::roster_snapshot_view(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_roster_snapshot(
                                dst,
                                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                this.add(ONLINE_LOBBY_SLOTS),
                            );
                        }),
                    );
                }),
                (&raw mut humans).cast::<u8>(),
                (&raw mut openings).cast::<u8>(),
            );
        }
        ffi::host_directory_publish(
            humans,
            openings,
            *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>()
                && ffi::online_has_space_for_lobby_slot(this),
            *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>(),
            *this.add(ONLINE_LOBBY_WAITING).cast::<bool>(),
        );
        // Team IDs also own shared progression wallets and campaign affiliation.
        // Keep their identity when a removed unit leaves a gap in the roster.
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send(
                this,
                tmp_3.create(|dst| {
                    ffi::online_lobby_payload(dst, this);
                }),
            );
        }
    }
}

// Online::ExportLobbyForMigration
pub(crate) unsafe extern "C" fn online_export_lobby_for_migration(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let message = message_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::reader_parse(
                tmp.create(|dst| {
                    ffi::online_lobby_payload(dst, this);
                }),
                message,
                false,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"match_settings")),
                tmp_2.create(|dst| {
                    ffi::init_value_8(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            for key in MIGRATION_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        if {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_match_setting_available(tmp_3.create(|dst| {
                                ffi::init_basic_string_4(dst, key_value);
                            })) && ffi::config_has_key(ffi::global_config(), key_value)
                        } {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_6 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(
                                        ffi::value_at_2(message, c_text(c"match_settings")),
                                        key_value,
                                    ),
                                    tmp_6.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            tmp_5.create(|dst| {
                                                ffi::string_variant_str(
                                                    dst,
                                                    (ffi::map_at_8(
                                                        ffi::global_config().add(CONFIG_MAP),
                                                        tmp_4.create(|dst| {
                                                            ffi::init_basic_string_4(
                                                                dst, key_value,
                                                            );
                                                        }),
                                                    ))
                                                    .add(CONFIG_VAL_DATA),
                                                );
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
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"default_hot_join_character")),
                tmp_7.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH));
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"saved_mods")),
                tmp_8.create(|dst| {
                    ffi::session_mods_snapshot(dst, HANDOFF);
                }),
            );
        }
        party::handoff(&mut *message.cast());
        anonymous_namespace_encode(output, message);
        output
    }
}

// Online::RestoreLobbyForMigration
pub(crate) unsafe extern "C" fn online_restore_lobby_for_migration(
    this: Ptr,
    payload: Ptr,
    origin_local_peer: u8,
    mut target_host: u32,
) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let message = message_storage.create(|dst| {
            ffi::init_value(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            (!ffi::reader_parse(payload, message, false)
                || !(ffi::value_is_array(ffi::value_at_2(message, c_text(c"players")))))
                || !(ffi::value_as_bool(tmp_2.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"waiting"),
                        tmp.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                })))
        } {
            return false;
        }
        let mod_error_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let mod_error = mod_error_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if (!(ffi::online_receive_lobby_mode_settings(
            this,
            ffi::value_at_2(message, c_text(c"mode_settings")),
            true,
        )) || !(ffi::session_mods_validate(
            ffi::value_at_2(message, c_text(c"session_mods")),
            NETWORK,
            mod_error,
        ))) || !(ffi::session_mods_validate(
            ffi::value_at_2(message, c_text(c"saved_mods")),
            HANDOFF,
            mod_error,
        )) {
            return false;
        }
        let slot_definitions_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let slot_definitions = slot_definitions_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let mut slot_next: u32 = 256i32 as u32;
        if ffi::value_is_member(message, c_text(c"slot_definitions"))
            && !(ffi::anonymous_namespace_decode_slot_definitions(
                ffi::value_at_2(message, c_text(c"slot_definitions")),
                slot_definitions,
                (&raw mut slot_next).cast::<u8>(),
            ))
        {
            return false;
        }
        let saved_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let saved = saved_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        {
            let range1: Ptr = ffi::value_at_2(message, c_text(c"players"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row: Ptr = ffi::value_iterator_star(begin1);
                    {
                        let player_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let player = player_storage.create(|dst| {
                            ffi::init_player_state_2(dst);
                        });
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() =
                                ffi::value_as_u_int(tmp_4.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"id"),
                                        tmp_3.create(|dst| {
                                            ffi::init_value_5(dst, 0i32);
                                        }),
                                    );
                                }));
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_PEER_ID).cast::<u8>() =
                                ffi::value_as_u_int(tmp_6.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"peer"),
                                        tmp_5.create(|dst| {
                                            ffi::init_value_5(dst, 0i32);
                                        }),
                                    );
                                })) as u8;
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() =
                                ffi::value_as_u_int(tmp_8.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"local_index"),
                                        tmp_7.create(|dst| {
                                            ffi::init_value_5(dst, 0i32);
                                        }),
                                    );
                                }));
                        }
                        {
                            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                player.add(PLAYER_STATE_PLAYERNAME),
                                tmp_11.create(|dst| {
                                    ffi::value_as_string(
                                        dst,
                                        tmp_10.create(|dst| {
                                            ffi::value_get(
                                                dst,
                                                row,
                                                c_text(c"name"),
                                                tmp_9.create(|dst| {
                                                    ffi::init_value_2(dst, c_text(c"UNKNOWN"));
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_TEAM).cast::<i32>() =
                                ffi::value_as_int(tmp_13.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"team"),
                                        tmp_12.create(|dst| {
                                            ffi::init_value_5(dst, 1i32);
                                        }),
                                    );
                                }));
                        }
                        {
                            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_SCREEN).cast::<i32>() =
                                ffi::value_as_int(tmp_15.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"screen"),
                                        tmp_14.create(|dst| {
                                            ffi::init_value_5(dst, 1i32);
                                        }),
                                    );
                                }));
                        }
                        {
                            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_CONNECTED).cast::<bool>() =
                                ffi::value_as_bool(tmp_17.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"connected"),
                                        tmp_16.create(|dst| {
                                            ffi::init_value_4(dst, true);
                                        }),
                                    );
                                }));
                        }
                        *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() = 1i32.wrapping_neg();
                        {
                            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() =
                                ffi::value_as_bool(tmp_19.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"bot"),
                                        tmp_18.create(|dst| {
                                            ffi::init_value_4(dst, false);
                                        }),
                                    );
                                }));
                        }
                        if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            *player.add(PLAYER_STATE_PEER_ID).cast::<u8>() = 255i32 as u8;
                            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = u32::MAX;
                            *player.add(PLAYER_STATE_SCREEN).cast::<i32>() = 0i32;
                            *player.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                1i32.wrapping_neg();
                            *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() = 1i32.wrapping_neg();
                        }
                        if ((!(ffi::online_utility_is_valid_player_name(
                            player.add(PLAYER_STATE_PLAYERNAME),
                        )) || (*player.add(PLAYER_STATE_TEAM).cast::<i32>() < 1i32))
                            || (!(*player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                && (*player.add(PLAYER_STATE_SCREEN).cast::<i32>() < 1i32)))
                            || (ffi::map_count_3(saved, player.add(PLAYER_STATE_PLAYER_ID)) != 0u64)
                        {
                            return false;
                        }
                        ffi::player_state_assign(
                            ffi::map_at_4(saved, player.add(PLAYER_STATE_PLAYER_ID)),
                            player,
                        );
                    }
                }
                ffi::value_iterator_next(begin1);
            }
        }
        let target_storage = std::pin::pin!(Storage::<8>::new(None));
        let target = target_storage.create(|dst| {
            ffi::map_find_5(dst, saved, (&raw mut target_host).cast::<u8>());
        });
        if {
            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
            (ffi::std_equal_5(
                target,
                tmp_20.create(|dst| {
                    ffi::map_end_4(dst, saved);
                }),
            ) || *ffi::rb_tree_iterator_get_2(target)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
                || ((*ffi::rb_tree_iterator_get_2(target)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_PEER_ID)
                    .cast::<u8>() as i32)
                    != (origin_local_peer as i32))
        } {
            return false;
        }
        ffi::map_assign_2(this.add(ONLINE_MIGRATION_SAVED_PLAYERS), saved);
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() =
                ffi::value_as_u_int(tmp_22.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"campaign_main_player"),
                        tmp_21.create(|dst| {
                            ffi::init_value_3(dst, target_host);
                        }),
                    );
                }));
        }
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        {
            let tmp_23 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_state)));
            ffi::state_assign(
                this.add(ONLINE_MIGRATION_SAVED_AUTHORITY),
                tmp_23.create(|dst| {
                    ffi::init_state(dst);
                }),
            );
        }
        *this
            .add(ONLINE_MIGRATION_SAVED_AUTHORITY)
            .add(STATE_HOST)
            .cast::<u32>() = target_host;
        {
            let range1_2: Ptr = ffi::value_at_2(message, c_text(c"leaders"));
            let begin1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::value_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::value_end(dst, range1_2);
            });
            while ffi::value_iterator_base_different(begin1_2, end1_2) {
                {
                    let leader: Ptr = ffi::value_iterator_star(begin1_2);
                    {
                        {
                            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_28 = std::pin::pin!(Storage::<1>::new(None));
                            *(ffi::map_at(
                                this.add(ONLINE_MIGRATION_SAVED_AUTHORITY)
                                    .add(STATE_LEADERS),
                                tmp_28.put(ffi::value_as_u_int(tmp_27.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        leader,
                                        c_text(c"peer"),
                                        tmp_26.create(|dst| {
                                            ffi::init_value_5(dst, 255i32);
                                        }),
                                    );
                                })) as u8),
                            ))
                            .cast::<u32>() = ffi::value_as_u_int(tmp_25.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    leader,
                                    c_text(c"player"),
                                    tmp_24.create(|dst| {
                                        ffi::init_value_5(dst, 255i32);
                                    }),
                                );
                            }));
                        }
                    }
                }
                ffi::value_iterator_next(begin1_2);
            }
        }
        ffi::state_assign_2(
            this.add(ONLINE_LOBBY_AUTHORITY),
            this.add(ONLINE_MIGRATION_SAVED_AUTHORITY),
        );
        ffi::map_clear(this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS));
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = true;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = false;
        {
            let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_MODE),
                tmp_31.create(|dst| {
                    ffi::value_as_string(
                        dst,
                        tmp_30.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"mode"),
                                tmp_29.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c""));
                                }),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_CAMPAIGN),
                tmp_34.create(|dst| {
                    ffi::value_as_string(
                        dst,
                        tmp_33.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"campaign"),
                                tmp_32.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c""));
                                }),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(ONLINE_LOBBY_MAP),
                tmp_37.create(|dst| {
                    ffi::value_as_string(
                        dst,
                        tmp_36.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"map"),
                                tmp_35.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c""));
                                }),
                            );
                        }),
                    );
                }),
            );
        }
        *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ffi::read_layout(message);
        {
            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_39 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() =
                ffi::value_as_bool(tmp_39.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"build"),
                        tmp_38.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }));
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_41 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>() =
                ffi::value_as_bool(tmp_41.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"allow_all_pause"),
                        tmp_40.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }));
        }
        {
            let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() =
                ffi::value_as_bool(tmp_43.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"honour_mode"),
                        tmp_42.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }));
        }
        {
            let tmp_44 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_45 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>() =
                ffi::value_as_bool(tmp_45.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"force_teams"),
                        tmp_44.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }));
        }
        {
            let tmp_46 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() =
                ffi::value_as_bool(tmp_47.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"host_controls_teams"),
                        tmp_46.create(|dst| {
                            ffi::init_value_4(dst, true);
                        }),
                    );
                }));
        }
        ffi::online_receive_lobby_mode_settings_2(
            this,
            ffi::value_at_2(message, c_text(c"mode_settings")),
        );
        ffi::session_mods_restore(ffi::value_at_2(message, c_text(c"saved_mods")), HANDOFF);
        ffi::session_mods_restore(ffi::value_at_2(message, c_text(c"session_mods")), NETWORK);
        let settings: Ptr = ffi::value_at_2(message, c_text(c"match_settings"));
        if ffi::value_is_object(settings) {
            {
                for key in MIGRATION_MATCH_SETTINGS
                    .into_iter()
                    .chain(crate::insane::keys())
                {
                    {
                        let key_value = c_text(key);
                        {
                            if {
                                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (ffi::anonymous_namespace_match_setting_available(tmp_48.create(
                                    |dst| {
                                        ffi::init_basic_string_4(dst, key_value);
                                    },
                                )) && ffi::value_is_string(ffi::value_at(settings, key_value)))
                                    && (view::characters(tmp_49.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(settings, key_value),
                                        );
                                    }))
                                    .len()
                                        <= (128i32 as u64))
                            } {
                                {
                                    let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::string_variant_assign(
                                        ffi::config_get_ref(ffi::global_config(), key_value),
                                        tmp_50.create(|dst| {
                                            ffi::value_as_string(
                                                dst,
                                                ffi::value_at(settings, key_value),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            ffi::config_reload_dynamic_settings(ffi::global_config());
        }
        let default_character_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let default_character = {
            let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            default_character_storage.create(|dst| {
                ffi::value_as_string(
                    dst,
                    tmp_52.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"default_hot_join_character"),
                            tmp_51.create(|dst| {
                                ffi::init_value_2(dst, c_text(c""));
                            }),
                        );
                    }),
                );
            })
        };
        if !view::characters(default_character).is_empty()
            && (view::characters(default_character).len() < (4096i32 as u64))
        {
            ffi::basic_string_assign_2(
                this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH),
                default_character,
            );
        }
        ffi::unordered_map_clear_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
        );
        ffi::unordered_map_clear_3(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
        );
        ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
        *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() = 256i32 as u32;
        ffi::map_assign(
            this.add(ONLINE_LOBBY_SLOTS),
            ffi::std_move_3(slot_definitions),
        );
        if (origin_local_peer as i32) != 255i32 {
            {
                let range2_2: Ptr = ffi::value_at_2(
                    ffi::value_at_2(message, c_text(c"slot_definitions")),
                    c_text(c"slots"),
                );
                let begin2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::value_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::value_end(dst, range2_2);
                });
                while ffi::value_iterator_base_different(begin2_2, end2_2) {
                    {
                        let slot_2: Ptr = ffi::value_iterator_star(begin2_2);
                        {
                            {
                                let tmp_53 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                tmp_53.create(|dst| {
                                    ffi::value_remove_member(dst, slot_2, c_text(c"profile"));
                                });
                            }
                        }
                    }
                    ffi::value_iterator_next(begin2_2);
                }
            }
        }
        ffi::local_profiles_load_slots(ffi::value_at_2(message, c_text(c"slot_definitions")));
        {
            let tmp_54 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_55 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>() =
                ffi::value_as_int(tmp_55.create(|dst| {
                    ffi::value_get(
                        dst,
                        ffi::value_at_2(message, c_text(c"slot_definitions")),
                        c_text(c"ai_style"),
                        tmp_54.create(|dst| {
                            ffi::init_value_5(dst, MODE);
                        }),
                    );
                }));
        }
        {
            let tmp_56 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_57 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_58 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_59 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>() =
                ffi::value_as_bool(tmp_59.create(|dst| {
                    ffi::value_get(
                        dst,
                        tmp_57.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"slot_definitions"),
                                tmp_56.create(|dst| {
                                    ffi::init_value(dst);
                                }),
                            );
                        }),
                        c_text(c"auto_admit"),
                        tmp_58.create(|dst| {
                            ffi::init_value_4(dst, true);
                        }),
                    );
                }));
        }
        {
            let tmp_60 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_61 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>() =
                ffi::value_as_bool(tmp_61.create(|dst| {
                    ffi::value_get(
                        dst,
                        ffi::value_at_2(message, c_text(c"slot_definitions")),
                        c_text(c"allow_latecomers"),
                        tmp_60.create(|dst| {
                            ffi::init_value_4(dst, true);
                        }),
                    );
                }));
        }
        party::receive(&*message.cast());
        party::take_over(this, &*message.cast());
        *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() = crate::math::scalar::maximum::<u32>(
            (this.add(ONLINE_NEXT_LOCAL_PLAYER_ID)).cast::<u32>().read(),
            slot_next,
        );
        {
            let range1_3: Ptr = saved;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_4(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_4(dst, range1_3);
            });
            while ffi::std_different_7(begin1_3, end1_3) {
                {
                    let row_2: Ptr = ffi::rb_tree_iterator_star_2(begin1_3);
                    {
                        if (*row_2.add(PAIR_FIRST_3).cast::<u32>()
                            >= *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>())
                            && (*row_2.add(PAIR_FIRST_3).cast::<u32>() != 4294967295u32)
                        {
                            *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() =
                                (*row_2.add(PAIR_FIRST_3).cast::<u32>()).wrapping_add(1i32 as u32);
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_3);
            }
        }
        {
            let range1_4: Ptr = saved;
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                ffi::map_begin_4(dst, range1_4);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                ffi::map_end_4(dst, range1_4);
            });
            while ffi::std_different_7(begin1_4, end1_4) {
                {
                    let row_3: Ptr = ffi::rb_tree_iterator_star_2(begin1_4);
                    {
                        if *row_3
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>()
                        {
                            ffi::player_state_assign(
                                ffi::unordered_map_at_2(
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_PLAYER_STATES),
                                    row_3.add(PAIR_FIRST_3),
                                ),
                                row_3.add(PAIR_SECOND_3),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_4);
            }
        }
        ffi::vector_clear(this.add(ONLINE_LOCAL_LOBBY_PROFILES));
        let local_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let local = local_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        {
            let range1_5: Ptr = saved;
            let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_5 = begin1_5_storage.create(|dst| {
                ffi::map_begin_4(dst, range1_5);
            });
            let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_5 = end1_5_storage.create(|dst| {
                ffi::map_end_4(dst, range1_5);
            });
            while ffi::std_different_7(begin1_5, end1_5) {
                {
                    let row_4: Ptr = ffi::rb_tree_iterator_star_2(begin1_5);
                    {
                        if !(*row_4
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                            && ((*row_4
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>() as i32)
                                == (origin_local_peer as i32))
                        {
                            ffi::vector_push_back_9(local, row_4.add(PAIR_SECOND_3));
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_5);
            }
        }
        {
            let tmp_62 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_63 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_64 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort_2(
                tmp_62.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(local).first);
                }),
                tmp_63.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(local).last);
                }),
                tmp_64.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        {
            let range1_6: Ptr = local;
            let begin1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_6 = begin1_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_6).first);
            });
            let end1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_6 = end1_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1_6).last);
            });
            while view::cursor(begin1_6) != view::cursor(end1_6) {
                {
                    let player_2: Ptr = view::cursor(begin1_6);
                    {
                        let profile_storage =
                            std::pin::pin!(Storage::<40>::new(Some(ffi::drop_local_lobby_profile)));
                        let profile = profile_storage.create(|dst| {
                            ffi::init_local_lobby_profile(dst);
                        });
                        ffi::basic_string_assign_2(
                            profile.add(LOCAL_LOBBY_PROFILE_NAME),
                            player_2.add(PLAYER_STATE_PLAYERNAME),
                        );
                        *profile.add(LOCAL_LOBBY_PROFILE_SCREEN).cast::<i32>() =
                            *player_2.add(PLAYER_STATE_SCREEN).cast::<i32>();
                        ffi::vector_push_back_8(this.add(ONLINE_LOCAL_LOBBY_PROFILES), profile);
                    }
                }
                view::advance_cursor(begin1_6, 72);
            }
        }
        ffi::input_set_up_for_x_players(
            ffi::input_instance(),
            view::elements::<72>(local).len() as u32,
            true,
        );
        ffi::online_restore_migrated_peer(this, 255i32 as u8, origin_local_peer)
    }
}
pub(crate) unsafe extern "C" fn online_restore_lobby_for_migration_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        {
            *a.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                < *b.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
        }
    }
}

// Online::RestoreMigratedPeer
pub(crate) unsafe extern "C" fn online_restore_migrated_peer(
    this: Ptr,
    mut new_peer: u8,
    mut old_peer: u8,
) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        let mut restored: bool = false;
        {
            let range1: Ptr = this.add(ONLINE_MIGRATION_SAVED_PLAYERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_4(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_4(dst, range1);
            });
            while ffi::std_different_7(begin1, end1) {
                'body_1: {
                    let row: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        if *row
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>()
                            || ((*row
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>() as i32)
                                != (old_peer as i32))
                        {
                            break 'body_1;
                        }
                        let player_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let player = player_storage.create(|dst| {
                            ffi::init_player_state(dst, row.add(PAIR_SECOND_3));
                        });
                        *player.add(PLAYER_STATE_PEER_ID).cast::<u8>() = new_peer;
                        ffi::player_state_assign(
                            ffi::unordered_map_at_2(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                row.add(PAIR_FIRST_3),
                            ),
                            player,
                        );
                        if (new_peer as i32) == (ffi::online_local_peer_id(this) as i32) {
                            let state: Ptr = ffi::unordered_map_at_2(
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                row.add(PAIR_FIRST_3),
                            );
                            *state.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                ffi::input_get_local_player_input_id(
                                    ffi::input_instance(),
                                    *state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                                );
                            *state.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                (*state.add(PLAYER_STATE_SCREEN).cast::<i32>()).wrapping_sub(1i32);
                        } else {
                            ffi::online_assign_new_controller_for_player(
                                this,
                                *row.add(PAIR_FIRST_3).cast::<u32>(),
                            );
                        }
                        restored = true;
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        let leader_storage = std::pin::pin!(Storage::<8>::new(None));
        let leader = leader_storage.create(|dst| {
            ffi::map_find_6(
                dst,
                this.add(ONLINE_MIGRATION_SAVED_AUTHORITY)
                    .add(STATE_LEADERS),
                (&raw mut old_peer).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_8(
                leader,
                tmp.create(|dst| {
                    ffi::map_end_6(
                        dst,
                        this.add(ONLINE_MIGRATION_SAVED_AUTHORITY)
                            .add(STATE_LEADERS),
                    );
                }),
            )
        } {
            *(ffi::map_at_9(
                this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS),
                (&raw mut new_peer).cast::<u8>(),
            ))
            .cast::<u32>() = *ffi::rb_tree_iterator_get_3(leader)
                .add(PAIR_SECOND)
                .cast::<u32>();
        }
        if restored {
            ffi::online_broadcast_lobby(this);
        }
        restored
    }
}

// Online::SubmitLobbyRequest
pub(crate) unsafe extern "C" fn online_submit_lobby_request(this: Ptr, payload: Ptr) {
    unsafe {
        if ffi::online_is_hosting(this) {
            ffi::online_receive_lobby_control(this, 255i32 as u8, payload);
        } else {
            if ffi::online_is_client(this) {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send(
                        this,
                        tmp.create(|dst| {
                            ffi::init_basic_string_5(dst, payload);
                        }),
                    );
                }
            }
        }
    }
}

// Online::EditLobbyProfile
pub(crate) unsafe extern "C" fn online_edit_lobby_profile(
    this: Ptr,
    id: u32,
    actor: u32,
    op: Ptr,
    key_value: Ptr,
    value: Ptr,
) -> bool {
    unsafe {
        if !ffi::local_profiles_can_edit(id, actor)
            && !((ffi::std_equal(op, c_text(c"select")) && !view::characters(value).is_empty())
                && ffi::local_profiles_can_assign_guest(id, actor))
        {
            return false;
        }
        if ffi::online_is_hosting(this) {
            return ffi::local_profiles_change(id, op, key_value, value);
        }
        let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let message = message_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"profile"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"id")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, id);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"actor")),
                tmp_3.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"op")),
                tmp_4.create(|dst| {
                    ffi::init_value_6(dst, op);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"key")),
                tmp_5.create(|dst| {
                    ffi::init_value_6(dst, key_value);
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(message, c_text(c"value")),
                tmp_6.create(|dst| {
                    ffi::init_value_6(dst, value);
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_7.create(|dst| {
                    anonymous_namespace_encode(dst, message);
                }),
            );
        }
        true
    }
}

// Online::CanRenameLobbyPlayer
pub(crate) unsafe extern "C" fn online_can_rename_lobby_player(
    this: Ptr,
    id: u32,
    actor: u32,
) -> bool {
    unsafe {
        ffi::anonymous_namespace_allowed(
            RENAME_MEMBER,
            *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
            this.add(ONLINE_LOBBY_SLOTS),
            this.add(ONLINE_LOBBY_AUTHORITY),
            ffi::online_resolve_lobby_actor(this, actor),
            id,
            ffi::online_is_active(this),
            ffi::online_lobby_waiting(this),
            ffi::online_lobby_migration_busy(this),
        )
    }
}

// Online::RenameLobbyPlayer
pub(crate) unsafe extern "C" fn online_rename_lobby_player(
    this: Ptr,
    mut id: u32,
    name: Ptr,
    mut actor: u32,
) -> bool {
    unsafe {
        if !ffi::online_can_rename_lobby_player(this, id, actor)
            || !ffi::online_utility_is_valid_player_name(name)
        {
            return false;
        }
        actor = ffi::online_resolve_lobby_actor(this, actor);
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"name"));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"actor")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_3.create(|dst| {
                    ffi::init_value_3(dst, id);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"name")),
                tmp_4.create(|dst| {
                    ffi::init_value_6(dst, name);
                }),
            );
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                found,
                tmp_5.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            )
        } {
            let index: u32 = *ffi::node_iterator_get(found)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_LOCAL_INDEX)
                .cast::<u32>();
            if (!(*ffi::node_iterator_get(found)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
                && ((*ffi::node_iterator_get(found)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_PEER_ID)
                    .cast::<u8>() as i32)
                    == (ffi::online_local_peer_id(this) as i32)))
                && ((index as u64)
                    < view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len())
            {
                ffi::basic_string_assign_2(
                    (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).get(index as u64))
                        .add(LOCAL_LOBBY_PROFILE_NAME),
                    name,
                );
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_6.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}

// Online::CanSetLobbyTeam
pub(crate) unsafe extern "C" fn online_can_set_lobby_team(this: Ptr, id: u32, actor: u32) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::anonymous_namespace_allowed_2(
                SET_TEAM,
                *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                this.add(ONLINE_LOBBY_SLOTS),
                this.add(ONLINE_LOBBY_AUTHORITY),
                ffi::online_resolve_lobby_actor(this, actor),
                id,
                ffi::online_is_active(this),
                ffi::online_lobby_waiting(this),
                ffi::online_lobby_migration_busy(this),
                *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>(),
                ffi::online_uses_lobby_teams(this),
                if ffi::online_is_competitive(this) {
                    ffi::pv_p_rules_rule(tmp.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"team_change"));
                    }))
                } else {
                    1i32.wrapping_neg()
                },
            )
        }
    }
}

// Online::SetLobbyTeam
pub(crate) unsafe extern "C" fn online_set_lobby_team(
    this: Ptr,
    mut id: u32,
    team: i32,
    mut actor: u32,
    next_life: bool,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (((*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
            || !ffi::online_can_set_lobby_team(this, id, actor))
            || (team < 1i32))
            || (team > ffi::anonymous_namespace_team_choice_limit(this.add(ONLINE_LOBBY_SLOTS)))
        {
            return false;
        }
        if ((next_life && !ffi::online_lobby_waiting(this)) && ffi::online_is_free_for_all(this))
            && (ffi::unordered_map_count(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            ) != 0u64)
        {
            return false;
        }
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        if next_life {
                            c_text(c"respawn_team")
                        } else {
                            c_text(c"team")
                        },
                    );
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"actor")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_3.create(|dst| {
                    ffi::init_value_3(dst, id);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"team")),
                tmp_4.create(|dst| {
                    ffi::init_value_5(dst, team);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_5.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}

// (anonymous namespace)::TeamBody
pub(crate) unsafe extern "C" fn anonymous_namespace_team_body(graph: Ptr, id: i32) -> Ptr {
    unsafe {
        let object: Ptr = if !graph.is_null() && (id != 1i32.wrapping_neg()) {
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

// (anonymous namespace)::EndTeamLife
pub(crate) unsafe extern "C" fn anonymous_namespace_end_team_life(body: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            body.is_null()
                || !(ffi::movement_object_as_has_var(
                    body,
                    tmp.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                    }),
                ))
        } {
            return;
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_has_function(
                body,
                tmp_2.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"void SetKnockedOut(int)"));
                }),
            )
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    body,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_4(
                            dst,
                            c_text(c"if(knocked_out != _dead) SetKnockedOut(_dead);"),
                        );
                    }),
                );
            }
        } else {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_int_var(
                    body,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                    }),
                    2i32,
                );
            }
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_has_function(
                body,
                tmp_5.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"void Ragdoll(RagdollType)"));
                }),
            )
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    body,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"Ragdoll(_RGDL_LIMP);"));
                    }),
                );
            }
        }
    }
}

// Online::CommitRespawnTeam
pub(crate) unsafe extern "C" fn online_commit_respawn_team(this: Ptr, mut id: u32) -> bool {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(
                dst,
                this.add(ONLINE_LOBBY_SLOTS),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (!ffi::online_is_hosting(this)
                || ffi::std_equal_4(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_3(dst, this.add(ONLINE_LOBBY_SLOTS));
                    }),
                ))
                || !(*ffi::rb_tree_iterator_get(it)
                    .add(PAIR_SECOND_2)
                    .add(LOBBY_SLOT_NEXT_TEAM)
                    .cast::<i32>()
                    != 0i32)
        } {
            return false;
        }
        let slot_2: Ptr = ffi::rb_tree_iterator_get(it).add(PAIR_SECOND_2);
        *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() =
            *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>();
        *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>() = true;
        *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = 0i32;
        *slot_2.add(LOBBY_SLOT_SWITCHING_BODY).cast::<i32>() = 1i32.wrapping_neg();
        *slot_2.add(LOBBY_SLOT_OBSERVED_DOWN).cast::<bool>() = false;
        let seat_storage = std::pin::pin!(Storage::<8>::new(None));
        let seat = seat_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                seat,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            )
        } {
            *ffi::node_iterator_get(seat)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_TEAM)
                .cast::<i32>() = *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>();
            if *ffi::node_iterator_get(seat)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_OBJECT_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg()
            {
                ffi::online_apply_manual_team(this, id);
            }
        }
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::UpdateRespawnTeams
pub(crate) unsafe extern "C" fn online_update_respawn_teams(this: Ptr, graph: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return;
        }
        {
            let range1: Ptr = this.add(ONLINE_LOBBY_SLOTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_5(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let slot_2: Ptr = entry.add(PAIR_SECOND_2);
                        if !(*slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() != 0i32) {
                            break 'body_1;
                        }
                        let seat_storage = std::pin::pin!(Storage::<8>::new(None));
                        let seat = seat_storage.create(|dst| {
                            ffi::unordered_map_find_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                                entry.add(PAIR_FIRST_2),
                            );
                        });
                        let occupied: bool = {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_different_2(
                                seat,
                                tmp.create(|dst| {
                                    ffi::unordered_map_end_2(
                                        dst,
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_PLAYER_STATES),
                                    );
                                }),
                            )
                        };
                        let body: Ptr = if occupied && !ffi::online_lobby_waiting(this) {
                            ffi::anonymous_namespace_team_body(
                                graph,
                                *ffi::node_iterator_get(seat)
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            )
                        } else {
                            NULL
                        };
                        let ko: i32 = {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            if !body.is_null()
                                && ffi::movement_object_as_has_var(
                                    body,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                                    }),
                                )
                            {
                                ffi::movement_object_as_get_int_var(
                                    body,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                                    }),
                                )
                            } else {
                                1i32.wrapping_neg()
                            }
                        };
                        if ffi::anonymous_namespace_lich_lobby_respawn(
                            occupied,
                            ffi::online_lobby_waiting(this),
                            ko,
                            occupied
                                && (*slot_2.add(LOBBY_SLOT_SWITCHING_BODY).cast::<i32>()
                                    == *ffi::node_iterator_get(seat)
                                        .add(PAIR_SECOND_3)
                                        .add(PLAYER_STATE_OBJECT_ID)
                                        .cast::<i32>()),
                            slot_2.add(LOBBY_SLOT_OBSERVED_DOWN),
                        ) != 0i32
                        {
                            ffi::online_commit_respawn_team(
                                this,
                                *entry.add(PAIR_FIRST_2).cast::<u32>(),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// Online::SetLobbyScreen
pub(crate) unsafe extern "C" fn online_set_lobby_screen(
    this: Ptr,
    mut id: u32,
    screen: i32,
    mut actor: u32,
) -> bool {
    unsafe {
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_active(this))
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if !ffi::online_is_lobby_leader(this, actor) {
            return false;
        }
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (ffi::std_detail_equal_2(
                found,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) || *ffi::node_iterator_get(found)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
                || ((*ffi::node_iterator_get(found)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_PEER_ID)
                    .cast::<u8>() as i32)
                    != (ffi::online_local_peer_id(this) as i32))
        } {
            return false;
        }
        let count: u64 = {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            view::elements::<72>(tmp_2.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            }))
            .len()
        };
        if (screen < 1i32) || ((screen as u64) > count) {
            return false;
        }
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp_3.create(|dst| {
                    ffi::init_value_2(dst, c_text(c"screen"));
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"actor")),
                tmp_4.create(|dst| {
                    ffi::init_value_3(dst, actor);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_5.create(|dst| {
                    ffi::init_value_3(dst, id);
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"screen")),
                tmp_6.create(|dst| {
                    ffi::init_value_5(dst, screen);
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_7.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}

// Online::ApplyLocalLobbyScreens
pub(crate) unsafe extern "C" fn online_apply_local_lobby_screens(this: Ptr) {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different_2(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let player: Ptr = entry.add(PAIR_SECOND_3);
                        if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            || ((*player.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                != (ffi::online_local_peer_id(this) as i32))
                        {
                            break 'body_1;
                        }
                        {
                            *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                crate::math::scalar::maximum::<i32>(
                                    0i32,
                                    (*player.add(PLAYER_STATE_SCREEN).cast::<i32>())
                                        .wrapping_sub(1i32),
                                );
                        }
                        if (*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64)
                            < view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len()
                        {
                            *((view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).get(
                                *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64,
                            ))
                            .add(LOCAL_LOBBY_PROFILE_SCREEN))
                            .cast::<i32>() = *player.add(PLAYER_STATE_SCREEN).cast::<i32>();
                        }
                        let object: Ptr = if !graph.is_null() {
                            ffi::scene_graph_get_object_from_id(
                                graph,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            )
                        } else {
                            NULL
                        };
                        if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            *object.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() =
                                *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>();
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
    }
}

// Online::CanRemoveLobbyPlayer
pub(crate) unsafe extern "C" fn online_can_remove_lobby_player(
    this: Ptr,
    id: u32,
    actor: u32,
) -> bool {
    unsafe {
        ffi::anonymous_namespace_allowed(
            REMOVE_MEMBER,
            *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
            this.add(ONLINE_LOBBY_SLOTS),
            this.add(ONLINE_LOBBY_AUTHORITY),
            ffi::online_resolve_lobby_actor(this, actor),
            id,
            ffi::online_is_active(this),
            ffi::online_lobby_waiting(this),
            ffi::online_lobby_migration_busy(this),
        )
    }
}

// Online::RemoveLocalLobbyProfile
pub(crate) unsafe extern "C" fn online_remove_local_lobby_profile(this: Ptr, index: u32) {
    unsafe {
        if (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len() <= (1i32 as u64))
            || ((index as u64) >= view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len())
        {
            return;
        }
        ffi::local_lobby_player_removing(index);
        let screen: i32 = *((view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES))
            .get(index as u64))
        .add(LOCAL_LOBBY_PROFILE_SCREEN))
        .cast::<i32>();
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            tmp_4.create(|dst| {
                ffi::vector_erase_2(
                    dst,
                    this.add(ONLINE_LOCAL_LOBBY_PROFILES),
                    tmp_3.create(|dst| {
                        ffi::init_normal_iterator_2(
                            dst,
                            tmp_2.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::cursor(tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<40>(
                                                this.add(ONLINE_LOCAL_LOBBY_PROFILES),
                                            )
                                            .first,
                                        );
                                    }))
                                    .wrapping_offset(((index as i64) as isize).wrapping_mul(40)),
                                );
                            }),
                        );
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(ONLINE_LOCAL_LOBBY_PROFILES);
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
                    let profile: Ptr = view::cursor(begin1);
                    {
                        if *profile.add(LOCAL_LOBBY_PROFILE_SCREEN).cast::<i32>() > screen {
                            {
                                let place = profile.add(LOCAL_LOBBY_PROFILE_SCREEN);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                            };
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        ffi::input_remove_local_player_input(ffi::input_instance(), index);
    }
}

// Online::RetireSlotBot
pub(crate) unsafe extern "C" fn online_retire_slot_bot(this: Ptr, mut id: u32) {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal_2(
                found,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) || !(*ffi::node_iterator_get(found)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
        } {
            return;
        }
        let mut avatar: i32 = *ffi::node_iterator_get(found)
            .add(PAIR_SECOND_3)
            .add(PLAYER_STATE_OBJECT_ID)
            .cast::<i32>();
        ffi::map_erase(
            this.add(ONLINE_COOP_CUTSCENE_PLAYERS),
            (&raw mut avatar).cast::<u8>(),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            tmp_8.create(|dst| {
                ffi::vector_erase_3(
                    dst,
                    this.add(ONLINE_COOP_HIDDEN),
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove(
                                    dst,
                                    tmp_2.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).first,
                                        );
                                    }),
                                    tmp_3.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(ONLINE_COOP_HIDDEN)).last,
                                        );
                                    }),
                                    (&raw mut avatar).cast::<u8>(),
                                );
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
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
        {
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::unordered_map_erase_3(
                this.add(ONLINE_MODE_TEAMS),
                tmp_9.put(ffi::online_get_original_id(this, avatar)),
            );
        }
        ffi::map_erase_2(
            ffi::global_initialized_appearances(),
            (&raw mut id).cast::<u8>(),
        );
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let object: Ptr = if !graph.is_null() && (avatar != 1i32.wrapping_neg()) {
            ffi::scene_graph_get_object_from_id(graph, avatar)
        } else {
            NULL
        };
        if !object.is_null() {
            ffi::map_editor_remove_object(
                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                object,
                graph,
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
            tmp_11.create(|dst| {
                ffi::unordered_map_erase_4(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    tmp_10.create(|dst| {
                        copy_bytes(found, dst, 8);
                    }),
                );
            });
        }
        ffi::unordered_map_erase_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
            (&raw mut id).cast::<u8>(),
        );
        ffi::online_send_2(this, id);
    }
}

// Online::RemoveLobbyPlayer
pub(crate) unsafe extern "C" fn online_remove_lobby_player(
    this: Ptr,
    mut id: u32,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if !ffi::online_can_remove_lobby_player(this, id, actor) {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"remove"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"id")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, id);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        if !(ffi::unordered_map_count(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut id).cast::<u8>(),
        ) != 0u64)
        {
            ffi::map_erase_3(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id).cast::<u8>());
            ffi::friendly_progression_forget_player(id);
            ffi::online_broadcast_lobby(this);
            return true;
        }
        let removed_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let removed = removed_storage.create(|dst| {
            ffi::init_player_state(
                dst,
                ffi::unordered_map_at_3(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id).cast::<u8>(),
                ),
            );
        });
        if *removed.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
            ffi::online_retire_slot_bot(this, id);
            ffi::friendly_progression_forget_player(id);
            ffi::map_erase_3(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id).cast::<u8>());
            ffi::online_broadcast_lobby(this);
            return true;
        }
        let actor_seat_storage = std::pin::pin!(Storage::<8>::new(None));
        let actor_seat = actor_seat_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut actor).cast::<u8>(),
            );
        });
        if {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal_2(
                actor_seat,
                tmp_5.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            )
        } {
            return false;
        }
        if ((*removed.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
            != (*ffi::node_iterator_get(actor_seat)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_PEER_ID)
                .cast::<u8>() as i32))
            && ffi::online_is_lobby_leader(this, id)
        {
            // Removing a remote client's designated leader kicks that context.
            // A former primary is an ordinary removable seat after promotion.
            // The reliable request dispatcher may already hold the peer lock.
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
                            if (*peer.add(PEER_PEER_ID).cast::<u8>() as i32)
                                == (*removed.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                            {
                                ffi::online_close_connection(
                                    this,
                                    *peer.add(PEER_CONN_ID).cast::<u8>(),
                                    DISCONNECTED,
                                );
                                return true;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 152);
                }
            }
            return false;
        }
        ffi::online_release_menu_pause(this, id);
        if (*removed.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
            == (ffi::online_local_peer_id(this) as i32)
        {
            ffi::online_remove_local_lobby_profile(
                this,
                *removed.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
            );
        }
        if (*removed.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
            != (ffi::online_local_peer_id(this) as i32)
        {
            {
                let input: Ptr = ffi::input_get_controller(
                    ffi::input_instance(),
                    *removed.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>(),
                );
                if !input.is_null() {
                    *input.add(PLAYER_INPUT_ENABLED).cast::<bool>() = false;
                    ffi::map_clear_5(input.add(PLAYER_INPUT_KEY_DOWN));
                }
            }
            ffi::active_cameras_free_virtual_camera_instance(
                ffi::active_cameras_instance(),
                *removed.add(PLAYER_STATE_CAMERA_ID).cast::<i32>(),
            );
        }
        // The human leaves their persistent unit available in its original slot.
        ffi::unordered_map_erase(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut id).cast::<u8>(),
        );
        ffi::unordered_map_erase_2(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
            (&raw mut id).cast::<u8>(),
        );
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different_2(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if !(*entry
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                            && ((*entry
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>() as i32)
                                == (*removed.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32))
                        {
                            let player: Ptr = entry.add(PAIR_SECOND_3);
                            if *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                                > *removed.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                            {
                                {
                                    let place = player.add(PLAYER_STATE_LOCAL_INDEX);
                                    *place.cast::<u32>() =
                                        (*place.cast::<u32>()).wrapping_sub(1u32);
                                };
                            }
                            if *player.add(PLAYER_STATE_SCREEN).cast::<i32>()
                                > *removed.add(PLAYER_STATE_SCREEN).cast::<i32>()
                            {
                                {
                                    let place = player.add(PLAYER_STATE_SCREEN);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_sub(1i32);
                                };
                            }
                            if (*player.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                == (ffi::online_local_peer_id(this) as i32)
                            {
                                *player.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                    ffi::input_get_local_player_input_id(
                                        ffi::input_instance(),
                                        *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                                    );
                                *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                    (*player.add(PLAYER_STATE_SCREEN).cast::<i32>())
                                        .wrapping_sub(1i32);
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::PrepareReturnToLobby
pub(crate) unsafe extern "C" fn online_prepare_return_to_lobby(this: Ptr) {
    party::clear_votes();
    super::escorts::reset();
    unsafe {
        *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = true;
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = false;
        ffi::set_clear(this.add(ONLINE_MENU_PAUSERS));
        *this.add(ONLINE_LOADING).cast::<bool>() = false;
        *this.add(ONLINE_TIME_FROZEN).cast::<bool>() = false;
        *this.add(ONLINE_BUILD_SESSION).cast::<bool>() = false;
        *this.add(ONLINE_BUILD_ON_LOAD).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ONLINE_PRELOADED_LEVEL));
        *this.add(ONLINE_PRELOAD_LOADED).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ONLINE_LEVEL_NAME));
        ffi::basic_string_clear(this.add(ONLINE_CAMPAIGN_ID));
        ffi::basic_string_clear(this.add(ONLINE_OWN_CHARACTER_APPLIED));
        ffi::map_clear_4(ffi::global_initialized_appearances());
        APPEARANCE_GRAPH.set(NULL);
        ffi::basic_string_clear(ffi::global_appearance_level());
        ffi::basic_string_clear(ffi::global_natural_player_team());
        ffi::basic_string_clear(ffi::global_natural_team_level());
        NATURAL_TEAM_GRAPH.set(NULL);
        ffi::online_reset_campaign_factions(this);
        ffi::vector_clear_2(this.add(ONLINE_HELD_HITS));
        ffi::vector_clear_3(this.add(ONLINE_PENDING_REVIVES));
        ffi::vector_clear_4(this.add(ONLINE_PENDING_AVATAR_CHARACTERS));
        ffi::vector_clear_5(this.add(ONLINE_PENDING_UNSTICKS));
        ffi::vector_clear_5(this.add(ONLINE_PENDING_DROP_ORDERS));
        ffi::vector_clear_6(this.add(ONLINE_PENDING_ITEM_LAUNCHES));
        ffi::unordered_map_clear_4(this.add(ONLINE_OWNER_OVERRIDES));
        ffi::unordered_map_clear_5(this.add(ONLINE_HANDED_BACK_MS));
        ffi::unordered_map_clear_6(this.add(ONLINE_STREAM_LATEST));
        ffi::map_clear_6(this.add(ONLINE_STREAM_SENT));
        ffi::unordered_map_clear_7(this.add(ONLINE_STREAM_OWNED));
        *this.add(ONLINE_STREAM_NEXT_CAPTURE_MS).cast::<f64>() = 0.0f64;
        ffi::map_clear_7(this.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        ffi::vector_clear_6(this.add(ONLINE_COOP_HIDDEN));
        ffi::unordered_map_clear_8(this.add(ONLINE_LAST_SAFE_GROUND));
        *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>() = false;
        ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
        *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ONLINE_REMOTE_CUTSCENE_ACTIVE).cast::<bool>() = false;
        ffi::vector_clear_6(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_FREE_AVATARS),
        );
        ffi::vector_clear_6(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_TAKEN_AVATARS),
        );
        ffi::unordered_map_clear_3(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_INPUTS),
        );
        while !(ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
        )) {
            ffi::queue_pop(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES),
            );
        }
        while !(ffi::queue_empty(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
        )) {
            ffi::queue_pop(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES),
            );
        }
        {
            let guard_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard = guard_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_STATE_PACKAGES_LOCK),
                );
            });
            ffi::unordered_map_clear_9(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_STATE_PACKAGES),
            );
        }
        ffi::vector_clear_7(this.add(ONLINE_SCRIPT_API_OUTGOING));
        ffi::vector_clear_8(this.add(ONLINE_SCRIPT_API_DELIVERIES));
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different_2(begin1, end1) {
                {
                    let player: Ptr = ffi::node_iterator_star(begin1);
                    {
                        *player
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        {
            let guard_2_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
            let _guard_2 = guard_2_storage.create(|dst| {
                ffi::init_lock_guard(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_OUTGOING_MESSAGES_LOCK),
                );
            });
            let is_level_storage = std::pin::pin!(Storage::<1>::new(None));
            let is_level = is_level_storage.create(|dst| {
                {
                    zero_bytes(dst, 1);
                };
            });
            let outgoing: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_OUTGOING_MESSAGES);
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
                    ffi::vector_erase_4(
                        dst,
                        outgoing,
                        tmp_5.create(|dst| {
                            ffi::init_normal_iterator_3(
                                dst,
                                tmp_4.create(|dst| {
                                    ffi::std_remove_if(
                                        dst,
                                        tmp.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(outgoing).first,
                                            );
                                        }),
                                        tmp_2.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(outgoing).last,
                                            );
                                        }),
                                        tmp_3.create(|dst| {
                                            {
                                                zero_bytes(dst, 8);
                                                *dst.add(0).cast::<Ptr>() = is_level;
                                            };
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_7.create(|dst| {
                            ffi::init_normal_iterator_3(
                                dst,
                                tmp_6.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(outgoing).last);
                                }),
                            );
                        }),
                    );
                });
            }
            let persistent: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES);
            {
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<1>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                tmp_16.create(|dst| {
                    ffi::vector_erase_5(
                        dst,
                        persistent,
                        tmp_13.create(|dst| {
                            ffi::init_normal_iterator_4(
                                dst,
                                tmp_12.create(|dst| {
                                    ffi::std_remove_if_2(
                                        dst,
                                        tmp_9.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(persistent).first,
                                            );
                                        }),
                                        tmp_10.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(persistent).last,
                                            );
                                        }),
                                        tmp_11.create(|dst| {
                                            copy_bytes(is_level, dst, 1);
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_15.create(|dst| {
                            ffi::init_normal_iterator_4(
                                dst,
                                tmp_14.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(persistent).last);
                                }),
                            );
                        }),
                    );
                });
            }
        }
        ffi::engine_return_to_lobby(ffi::engine_instance());
    }
}
pub(crate) unsafe extern "C" fn online_prepare_return_to_lobby_is_level(
    _environment: Ptr,
    ref_value: Ptr,
) -> bool {
    unsafe {
        {
            let category: i32 = *ffi::online_message_ref_get_data(ref_value)
                .add(ONLINE_MESSAGE_BASE_CAT)
                .cast::<i32>();
            (category == LEVEL_PERSISTENT) || (category == LEVEL_TRANSIENT)
        }
    }
}
pub(crate) unsafe extern "C" fn online_prepare_return_to_lobby_callback(
    environment: Ptr,
    m: Ptr,
) -> bool {
    unsafe {
        let is_level = *environment.add(0).cast::<Ptr>();
        online_prepare_return_to_lobby_is_level(is_level, m.add(OUTGOING_MESSAGE_MESSAGE))
    }
}

// Online::EndLobbyGame
pub(crate) unsafe extern "C" fn online_end_lobby_game(this: Ptr, mut actor: u32) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ((ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || *this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"end_game"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_3.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        party::finish(this);
        if !ffi::session_saves_loading() {
            super::lobby_settings::roll_survival_seed(this, false);
        }
        ffi::session_saves_on_return_to_lobby();
        ffi::online_prepare_return_to_lobby(this);
        ffi::client_connection_manager_park_connections_in_lobby(
            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
        );
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::LobbyTeamColor
pub(crate) unsafe extern "C" fn online_lobby_team_color(team: i32) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::anonymous_namespace_lich_lobby_color(team, result_2.add(VEC3_ENTRIES));
        crate::view::Components::<3>::load(result_2)
    }
}

// Online::ApplyLobbyAppearances
pub(crate) unsafe extern "C" fn online_apply_lobby_appearances(this: Ptr, graph: Ptr) {
    unsafe {
        if (graph.is_null() || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || *this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
        {
            return;
        }
        if ((APPEARANCE_GRAPH.get() != graph)
            || ffi::std_different_3(ffi::global_appearance_level(), this.add(ONLINE_LEVEL_NAME)))
            || view::characters(this.add(ONLINE_OWN_CHARACTER_APPLIED)).is_empty()
        {
            ffi::map_clear_4(ffi::global_initialized_appearances());
            APPEARANCE_GRAPH.set(graph);
            ffi::basic_string_assign_2(ffi::global_appearance_level(), this.add(ONLINE_LEVEL_NAME));
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_OWN_CHARACTER_APPLIED),
                    tmp.create(|dst| {
                        ffi::std_add_2(dst, c_text(c"lobby:"), this.add(ONLINE_LEVEL_NAME));
                    }),
                );
            }
        }
        let turner_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let turner = turner_storage.create(|dst| {
            ffi::init_basic_string_4(dst, c_text(races::RACES[races::RABBIT].character));
        });
        let competitive: bool = ffi::pv_p_rules_active();
        let apply_palette_storage = std::pin::pin!(Storage::<8>::new(None));
        let apply_palette = apply_palette_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = this;
            };
        });
        let humans_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let humans = humans_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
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
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let avatar: Ptr = object;
                        {
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_3.create(|dst| {
                                ffi::set_insert(dst, humans, player.add(PLAYER_STATE_OBJECT_ID));
                            });
                        }
                        let preserve_authored: bool = ffi::online_is_local_only_session(this)
                            && (*player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                == *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>());
                        let first_assignment: bool = {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_6(
                                tmp_4.create(|dst| {
                                    ffi::map_find_7(
                                        dst,
                                        ffi::global_initialized_appearances(),
                                        player.add(PLAYER_STATE_PLAYER_ID),
                                    );
                                }),
                                tmp_5.create(|dst| {
                                    ffi::map_end_7(dst, ffi::global_initialized_appearances());
                                }),
                            ) || (*(ffi::map_at_5(
                                ffi::global_initialized_appearances(),
                                player.add(PLAYER_STATE_PLAYER_ID),
                            ))
                            .cast::<i32>()
                                != *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>())
                        };
                        if competitive {
                            ffi::anonymous_namespace_apply_competitive_race(player, avatar);
                        } else {
                            if (((!(ffi::friendly_progression_apply_race(
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                *player.add(PLAYER_STATE_IS_BOT).cast::<bool>(),
                                avatar,
                            )) && !(*player.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                                && !preserve_authored)
                                && first_assignment)
                                && ffi::std_different_3(
                                    avatar.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                                    turner,
                                )
                            {
                                if {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::online_is_local_avatar(
                                        this,
                                        *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    ) && ffi::movement_object_has_function(
                                        avatar,
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string_4(
                                                dst,
                                                c_text(c"void SwitchCharacter(string)"),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_execute(
                                            avatar,
                                            tmp_8.create(|dst| {
                                                ffi::std_add_3(
                                                    dst,
                                                    tmp_7.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            c_text(c"SwitchCharacter(\x22"),
                                                            turner,
                                                        );
                                                    }),
                                                    c_text(c"\x22);"),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    ffi::movement_object_apply_network_character(avatar, turner);
                                }
                            }
                        }
                        if !ffi::movement_object_rigged_object(avatar).is_null()
                            && ffi::unique_ptr_as_bool(avatar.add(MOVEMENT_OBJECT_AS_CONTEXT))
                        {
                            let outfit_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let outfit = {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                outfit_storage.create(|dst| {
                                    (if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                        ffi::init_basic_string_2(dst)
                                    } else {
                                        {
                                            ffi::local_profiles_outfit(
                                                dst,
                                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                                ffi::character_script_getter_get_tag(
                                                    avatar.add(
                                                        MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER,
                                                    ),
                                                    tmp_9.create(|dst| {
                                                        ffi::init_basic_string_4(
                                                            dst,
                                                            c_text(c"species"),
                                                        );
                                                    }),
                                                ),
                                            );
                                        }
                                    });
                                })
                            };
                            if ffi::std_different_3(
                                avatar.add(MOVEMENT_OBJECT_PROFILE_OUTFIT),
                                outfit,
                            ) {
                                let same_mesh: bool = (view::characters(outfit).is_empty()
                                    || ffi::std_equal_7(
                                        outfit,
                                        avatar.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                                    ))
                                    && (view::characters(
                                        avatar.add(MOVEMENT_OBJECT_PROFILE_OUTFIT),
                                    )
                                    .is_empty()
                                        || ffi::std_equal_7(
                                            avatar.add(MOVEMENT_OBJECT_PROFILE_OUTFIT),
                                            avatar.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                                        ));
                                ffi::basic_string_assign_2(
                                    avatar.add(MOVEMENT_OBJECT_PROFILE_OUTFIT),
                                    outfit,
                                );
                                if !same_mesh {
                                    ffi::movement_object_apply_network_character_2(
                                        avatar,
                                        avatar.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                                        true,
                                    );
                                }
                            }
                        }
                        *(ffi::map_at_5(
                            ffi::global_initialized_appearances(),
                            player.add(PLAYER_STATE_PLAYER_ID),
                        ))
                        .cast::<i32>() = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        let primary: bool = ffi::online_is_lobby_host(
                            this,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        );
                        let assigned: i32 = ffi::online_assigned_mode_team(
                            this,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        let mode_assignment_storage = std::pin::pin!(Storage::<8>::new(None));
                        let mode_assignment = {
                            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                            mode_assignment_storage.create(|dst| {
                                ffi::unordered_map_find_3(
                                    dst,
                                    this.add(ONLINE_MODE_TEAMS),
                                    tmp_10.put(ffi::online_get_original_id(
                                        this,
                                        *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    )),
                                );
                            })
                        };
                        let arena_assignment: bool = {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_different_4(
                                mode_assignment,
                                tmp_11.create(|dst| {
                                    ffi::unordered_map_end_4(dst, this.add(ONLINE_MODE_TEAMS));
                                }),
                            ) && (*ffi::node_iterator_get_2(mode_assignment)
                                .add(PAIR_SECOND_5)
                                .cast::<i32>()
                                > 0i32)
                        };
                        ffi::online_apply_assigned_team(
                            this,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if (preserve_authored && (assigned == 0i32))
                            && !ffi::online_uses_lobby_teams(this)
                        {
                            break 'body_1;
                        }
                        online_apply_lobby_appearances_apply_palette(
                            apply_palette,
                            avatar,
                            if assigned > 0i32 {
                                assigned
                            } else {
                                if ffi::online_uses_lobby_teams(this) {
                                    *player.add(PLAYER_STATE_TEAM).cast::<i32>()
                                } else {
                                    1i32
                                }
                            },
                            primary,
                            arena_assignment,
                        );
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        {
            let range1_2: Ptr = this.add(ONLINE_MODE_TEAMS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::unordered_map_begin_4(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::unordered_map_end_4(dst, range1_2);
            });
            while ffi::std_detail_different_4(begin1_2, end1_2) {
                'body_2: {
                    let assignment: Ptr = ffi::node_iterator_star_2(begin1_2);
                    {
                        let mut id: i32 = ffi::online_get_object_id(
                            this,
                            *assignment.add(PAIR_FIRST_4).cast::<i32>(),
                        );
                        if ffi::set_count(humans, (&raw mut id).cast::<u8>()) != 0u64 {
                            break 'body_2;
                        }
                        let object_2: Ptr = ffi::scene_graph_get_object_from_id(graph, id);
                        if object_2.is_null()
                            || ((ffi::object_get_type(object_2) as i32) != (MOVEMENT_OBJECT as i32))
                        {
                            break 'body_2;
                        }
                        ffi::online_apply_assigned_team(this, id);
                        online_apply_lobby_appearances_apply_palette(
                            apply_palette,
                            object_2,
                            *assignment.add(PAIR_SECOND_5).cast::<i32>(),
                            false,
                            true,
                        );
                    }
                }
                ffi::node_iterator_next_2(begin1_2);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn invoke_callback(_environment: Ptr, c: u8) -> i8 {
    unsafe { ffi::tolower(c as i32) as i8 }
}
pub(crate) unsafe extern "C" fn online_apply_lobby_appearances_apply_palette(
    environment: Ptr,
    avatar: Ptr,
    team: i32,
    primary: bool,
    arena_assigned: bool,
) {
    unsafe {
        let this = *environment.add(0).cast::<Ptr>();
        {
            let palette_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
            let palette = palette_storage.create(|dst| {
                ffi::init_vector_14(dst, ffi::movement_object_get_palette(avatar));
            });
            let mut changed: bool = false;
            {
                let range2: Ptr = palette;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let channel: Ptr = view::cursor(begin2);
                        {
                            let label_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let label = label_storage.create(|dst| {
                                ffi::init_basic_string_5(dst, channel.add(LABELED_COLOR_LABEL));
                            });
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::std_transform(
                                        dst,
                                        tmp.create(|dst| {
                                            view::set_pointer(dst, view::characters(label).first);
                                        }),
                                        tmp_2.create(|dst| {
                                            view::set_pointer(dst, view::characters(label).last);
                                        }),
                                        tmp_3.create(|dst| {
                                            view::set_pointer(dst, view::characters(label).first);
                                        }),
                                        tmp_4.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    );
                                });
                            }
                            let color_storage = std::pin::pin!(Storage::<12>::new(None));
                            let color = color_storage.create(|dst| {
                                copy_bytes(channel.add(LABELED_COLOR_COLOR), dst, 12);
                            });
                            if ffi::basic_string_find(label, c_text(c"fur"))
                                != 18446744073709551615u64
                            {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(if primary {
                                        tmp_6.create(|dst| {
                                            (view::Components::<3>([0.55_f32, 0.42_f32, 0.3_f32]))
                                                .store(dst);
                                        })
                                    } else {
                                        tmp_7.create(|dst| {
                                            ffi::online_lobby_team_color(team).store(dst);
                                        })
                                    })
                                    .store(color);
                                }
                            } else {
                                if ffi::basic_string_find(label, c_text(c"cloth"))
                                    != 18446744073709551615u64
                                {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                        view::Components::<3>::load(
                                            if primary && !arena_assigned {
                                                tmp_8.create(|dst| {
                                                    (view::Components::<3>([
                                                        0.4_f32, 0.12_f32, 0.1_f32,
                                                    ]))
                                                    .store(dst);
                                                })
                                            } else {
                                                tmp_10.create(|dst| {
                                                    ffi::star(
                                                        dst,
                                                        tmp_9.create(|dst| {
                                                            ffi::online_lobby_team_color(team)
                                                                .store(dst);
                                                        }),
                                                        0.55_f32,
                                                    );
                                                })
                                            },
                                        )
                                        .store(color);
                                    }
                                }
                            }
                            if view::Components::<3>::load(color)
                                .sub(view::Components::<3>::load(
                                    channel.add(LABELED_COLOR_COLOR),
                                ))
                                .length_squared()
                                > 1E-6_f32
                            {
                                view::Components::<3>::load(color)
                                    .store(channel.add(LABELED_COLOR_COLOR));
                                changed = true;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
            if changed {
                ffi::movement_object_apply_palette(
                    avatar,
                    palette,
                    !(ffi::online_is_local_avatar(this, ffi::object_get_id(avatar))),
                );
            }
        }
    }
}

// Online::SetLobbySelection
pub(crate) unsafe extern "C" fn online_set_lobby_selection(
    this: Ptr,
    mode: Ptr,
    campaign: Ptr,
    map: Ptr,
    build: bool,
    mut actor: u32,
    layout: i32,
) -> bool {
    unsafe {
        if !crate::xml::lobby_layouts::available(layout) {
            return false;
        }
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if ((((ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || (!(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
                && !ffi::online_single_player_setup(this)))
            || (view::characters(mode).len() > (256i32 as u64)))
            || (view::characters(campaign).len() > (256i32 as u64)))
            || (view::characters(map).len() > (4096i32 as u64))
        {
            return false;
        }
        if ffi::online_single_player_setup(this) && ffi::pv_p_rules_is_mode(mode) {
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::pv_p_rules_is_mode(mode) && ffi::std_different_4(mode, c_text(c"ctf")))
                && ((build || !view::characters(campaign).is_empty())
                    || !(ffi::mod_loading_has_session_feature(
                        ffi::mod_loading_instance(),
                        tmp.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"deathmatch"));
                        }),
                    )))
        } {
            return false;
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_equal(mode, c_text(c"ctf"))
                && ((build || !view::characters(campaign).is_empty())
                    || !(ffi::mod_loading_has_session_feature(
                        ffi::mod_loading_instance(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"ctf"));
                        }),
                    )))
        } {
            return false;
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_equal(mode, c_text(c"survival"))
                && ((build || !view::characters(campaign).is_empty())
                    || !(ffi::mod_loading_has_session_feature(
                        ffi::mod_loading_instance(),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"survival"));
                        }),
                    )))
        } {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp_4.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"selection"));
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_5.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"mode")),
                    tmp_6.create(|dst| {
                        ffi::init_value_6(dst, mode);
                    }),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"campaign")),
                    tmp_7.create(|dst| {
                        ffi::init_value_6(dst, campaign);
                    }),
                );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"map")),
                    tmp_8.create(|dst| {
                        ffi::init_value_6(dst, map);
                    }),
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"layout")),
                    tmp_9.create(|dst| {
                        ffi::init_value_5(dst, layout);
                    }),
                );
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"build")),
                    tmp_10.create(|dst| {
                        ffi::init_value_4(dst, build);
                    }),
                );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_11.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_MODE), mode);
        ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_CAMPAIGN), campaign);
        ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_MAP), map);
        *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() = build;
        *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = layout as u32;
        ffi::online_initialize_lobby_seeds(this);
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyHonourMode
pub(crate) unsafe extern "C" fn online_set_lobby_honour_mode(
    this: Ptr,
    enabled: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || (!(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
                && !ffi::online_single_player_setup(this))
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"honour_mode"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"value")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, enabled);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() = enabled;
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyAllowAllPause
pub(crate) unsafe extern "C" fn online_set_lobby_allow_all_pause(
    this: Ptr,
    allow: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"allow_pause"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"value")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, allow);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>() = allow;
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyForceTeams
pub(crate) unsafe extern "C" fn online_set_lobby_force_teams(
    this: Ptr,
    force: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"force_teams"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"value")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, force);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>() = force;
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetLobbyHostControlsTeams
pub(crate) unsafe extern "C" fn online_set_lobby_host_controls_teams(
    this: Ptr,
    controls: bool,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || !ffi::online_is_active(this)
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"host_controls_teams"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"value")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, controls);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_4.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() = controls;
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::SetCampaignMatchSetting
pub(crate) unsafe extern "C" fn online_set_campaign_match_setting(
    this: Ptr,
    key_value: Ptr,
    value: Ptr,
    mut actor: u32,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        let normalized_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let normalized = normalized_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if (((((!ffi::online_is_active(this) && !ffi::online_single_player_setup(this))
            || ffi::online_lobby_migration_busy(this))
            || !ffi::online_is_lobby_host(this, actor))
            || (((!ffi::online_is_campaign_play_mode(this)
                && !ffi::online_is_survival_mode(this))
                && ffi::std_different_4(
                    ffi::online_lobby_mode(this),
                    c_text(c"com-wolfire-arena"),
                ))
                && crate::scripting::angelscript::asfuncs::scaling_setting(crate::text::bytes(
                    key_value,
                ))))
            || !ffi::anonymous_namespace_match_setting_available(key_value))
            || !ffi::anonymous_namespace_normalize_campaign_match_setting(
                key_value, value, normalized,
            )
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"match_setting"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"key")),
                    tmp_3.create(|dst| {
                        ffi::init_value_6(dst, key_value);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"value")),
                    tmp_4.create(|dst| {
                        ffi::init_value_6(dst, normalized);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_5.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        let before_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_config)));
        let before = before_storage.create(|dst| {
            ffi::init_config(dst, ffi::global_config());
        });
        if ffi::std_equal(key_value, c_text(c"difficulty_preset")) {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_set_difficulty_preset(
                    ffi::global_config(),
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_5(dst, normalized);
                    }),
                    false,
                );
            }
        } else {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_assign(
                    ffi::config_get_ref_2(
                        ffi::global_config(),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string_5(dst, key_value);
                        }),
                    ),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string_5(dst, normalized);
                    }),
                );
            }
        }
        if ffi::config_different(ffi::global_config(), before) {
            if ffi::online_lobby_waiting(this) || ffi::online_single_player_setup(this) {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 =
                        std::pin::pin!(Storage::<64>::new(Some(ffi::drop_selected_variant)));
                    ffi::selected_variant_assign(
                        ffi::map_at_10(
                            this.add(ONLINE_LOBBY_VARIANTS),
                            tmp_9.create(|dst| {
                                ffi::online_mode_settings_key(dst, this);
                            }),
                        ),
                        tmp_10.create(|dst| {
                            {
                                zero_bytes(dst, 64);
                                ffi::init_basic_string_4(
                                    dst.add(SELECTED_VARIANT_NAME),
                                    c_text(c"Custom"),
                                );
                                ffi::init_basic_string_4(
                                    dst.add(SELECTED_VARIANT_DESCRIPTION),
                                    c_text(c""),
                                );
                            };
                        }),
                    );
                }
            }
            ffi::config_reload_dynamic_settings(ffi::global_config());
            ffi::online_broadcast_lobby(this);
        }
        true
    }
}

// Online::ApplyManualTeam
pub(crate) unsafe extern "C" fn online_apply_manual_team(this: Ptr, mut id: u32) {
    unsafe {
        if *this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return;
        }
        let player_storage = std::pin::pin!(Storage::<8>::new(None));
        let player = player_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_equal_2(
                player,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            )
        } {
            return;
        }
        let avatar: i32 = *ffi::node_iterator_get(player)
            .add(PAIR_SECOND_3)
            .add(PLAYER_STATE_OBJECT_ID)
            .cast::<i32>();
        if avatar == 1i32.wrapping_neg() {
            return;
        }
        let assigned_storage = std::pin::pin!(Storage::<8>::new(None));
        let assigned = {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            assigned_storage.create(|dst| {
                ffi::unordered_map_find_3(
                    dst,
                    this.add(ONLINE_MODE_TEAMS),
                    tmp_2.put(ffi::online_get_original_id(this, avatar)),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_4(
                assigned,
                tmp_3.create(|dst| {
                    ffi::unordered_map_end_4(dst, this.add(ONLINE_MODE_TEAMS));
                }),
            )
        } {
            *ffi::node_iterator_get_2(assigned)
                .add(PAIR_SECOND_5)
                .cast::<i32>() = if *ffi::node_iterator_get_2(assigned)
                .add(PAIR_SECOND_5)
                .cast::<i32>()
                > 0i32
            {
                *ffi::node_iterator_get(player)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_TEAM)
                    .cast::<i32>()
            } else {
                (*ffi::node_iterator_get(player)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_TEAM)
                    .cast::<i32>())
                .wrapping_neg()
            };
        } else {
            if !ffi::online_uses_lobby_teams(this) {
                {
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    *(ffi::unordered_map_at_4(
                        this.add(ONLINE_MODE_TEAMS),
                        tmp_4.put(ffi::online_get_original_id(this, avatar)),
                    ))
                    .cast::<i32>() = (*ffi::node_iterator_get(player)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_TEAM)
                        .cast::<i32>())
                    .wrapping_neg();
                }
            }
        }
        ffi::online_apply_assigned_team(this, avatar);
    }
}

// Online::UsesLobbyTeams
pub(crate) unsafe extern "C" fn online_uses_lobby_teams(this: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::anonymous_namespace_lich_lobby_teams(
                tmp.create(|dst| {
                    ffi::init_lobby_text(dst, this.add(ONLINE_LOBBY_MODE));
                }),
                tmp_2.create(|dst| {
                    ffi::init_lobby_text(dst, this.add(ONLINE_LOBBY_CAMPAIGN));
                }),
                ffi::online_is_competitive(this),
                *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>(),
                *this.add(ONLINE_LOBBY_BUILD).cast::<bool>(),
                ffi::online_is_survival_mode(this),
                !(view::characters(this.add(ONLINE_CAMPAIGN_ID)).is_empty()),
            ) != 0i32
        }
    }
}

// Online::AssignedModeTeam
pub(crate) unsafe extern "C" fn online_assigned_mode_team(this: Ptr, avatar: i32) -> i32 {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            found_storage.create(|dst| {
                ffi::unordered_map_find_4(
                    dst,
                    this.add(ONLINE_MODE_TEAMS),
                    tmp.put(ffi::online_get_original_id(this, avatar)),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_detail_equal_3(
                found,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_3(dst, this.add(ONLINE_MODE_TEAMS));
                }),
            ) {
                0i32
            } else {
                i64::wrapping_abs(
                    *ffi::node_const_iterator_get_2(found)
                        .add(PAIR_SECOND_5)
                        .cast::<i32>() as i64,
                ) as i32
            }
        }
    }
}

// Online::ApplyAssignedTeam
pub(crate) unsafe extern "C" fn online_apply_assigned_team(this: Ptr, avatar: i32) {
    unsafe {
        let assignment_storage = std::pin::pin!(Storage::<8>::new(None));
        let assignment = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            assignment_storage.create(|dst| {
                ffi::unordered_map_find_3(
                    dst,
                    this.add(ONLINE_MODE_TEAMS),
                    tmp.put(ffi::online_get_original_id(this, avatar)),
                );
            })
        };
        let assigned: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_detail_equal_4(
                assignment,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_4(dst, this.add(ONLINE_MODE_TEAMS));
                }),
            ) {
                0i32
            } else {
                *ffi::node_iterator_get_2(assignment)
                    .add(PAIR_SECOND_5)
                    .cast::<i32>()
            }
        };
        let team_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let team = team_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let mut roster: Ptr = NULL;
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2);
                });
                'cycle_1: while ffi::std_detail_different_2(begin2, end2) {
                    {
                        let player: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if *player
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == avatar
                            {
                                roster = player.add(PAIR_SECOND_3);
                                break 'cycle_1;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        if !roster.is_null() && ffi::online_is_competitive(this) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    team,
                    if ffi::online_is_free_for_all(this)
                        && !((ffi::std_equal(ffi::online_lobby_mode(this), c_text(c"juggernaut"))
                            && (ffi::pv_p_rules_rule(tmp_3.create(|dst| {
                                ffi::init_basic_string_4(dst, c_text(c"allies"));
                            })) != 0i32))
                            && (assigned != 0i32))
                    {
                        tmp_5.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"fighter_"),
                                tmp_4.create(|dst| {
                                    ffi::std_to_string(
                                        dst,
                                        *roster.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                                }),
                            );
                        })
                    } else {
                        tmp_7.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"lobby_team_"),
                                tmp_6.create(|dst| {
                                    ffi::std_to_string_2(
                                        dst,
                                        if assigned != 0i32 {
                                            i32::wrapping_abs(assigned)
                                        } else {
                                            *roster.add(PLAYER_STATE_TEAM).cast::<i32>()
                                        },
                                    );
                                }),
                            );
                        })
                    },
                );
            }
        } else {
            if !roster.is_null() && ffi::online_is_survival_mode(this) {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        team,
                        tmp_9.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"lobby_team_"),
                                tmp_8.create(|dst| {
                                    ffi::std_to_string_2(
                                        dst,
                                        *roster.add(PLAYER_STATE_TEAM).cast::<i32>(),
                                    );
                                }),
                            );
                        }),
                    );
                }
            } else {
                if !roster.is_null() && ffi::online_coop_campaign(this) {
                    let team_scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                    ffi::online_refresh_campaign_factions(
                        this,
                        ffi::global_natural_player_team(),
                        (NATURAL_TEAM_GRAPH.get() == team_scene)
                            && ffi::std_equal_7(
                                ffi::global_natural_team_level(),
                                this.add(ONLINE_LEVEL_NAME),
                            ),
                    );
                    let slot_2: Ptr = ffi::online_get_lobby_slot(
                        this,
                        *roster.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    );
                    if *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>()
                        || (!slot_2.is_null()
                            && *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>())
                    {
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                team,
                                tmp_10.create(|dst| {
                                    ffi::online_campaign_team_tags(
                                        dst,
                                        this,
                                        *roster.add(PLAYER_STATE_TEAM).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                    } else {
                        // Ignoring lobby teams preserves the mode's current story faction,
                        // including scripted allegiance changes, across the whole party.
                        let scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                        let main: Ptr = if !scene.is_null() {
                            ffi::scene_graph_get_object_from_id(
                                scene,
                                ffi::online_campaign_main_avatar_id(this),
                            )
                        } else {
                            NULL
                        };
                        let anchor: Ptr = ffi::online_get_lobby_slot(
                            this,
                            *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>(),
                        );
                        if {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (((anchor.is_null()
                                || !(*anchor.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>()))
                                && !main.is_null())
                                && ((ffi::object_get_type(main) as i32)
                                    == (MOVEMENT_OBJECT as i32)))
                                && ffi::script_params_has_param(
                                    ffi::object_get_script_params(main),
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"Teams"));
                                    }),
                                )
                        } {
                            {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    team,
                                    ffi::script_params_get_string_val(
                                        ffi::object_get_script_params(main),
                                        tmp_12.create(|dst| {
                                            ffi::init_basic_string_4(dst, c_text(c"Teams"));
                                        }),
                                    ),
                                );
                            }
                        }
                        if {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            view::characters(team).is_empty()
                                || (ffi::basic_string_find_2(
                                    team,
                                    tmp_13.create(|dst| {
                                        ffi::online_campaign_faction_prefix(dst, this);
                                    }),
                                ) != 18446744073709551615u64)
                        } {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    team,
                                    if view::characters(tmp_14.create(|dst| {
                                        ffi::online_campaign_faction_main_tags(dst, this);
                                    }))
                                    .is_empty()
                                    {
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string_5(
                                                dst,
                                                ffi::global_natural_player_team(),
                                            );
                                        })
                                    } else {
                                        tmp_16.create(|dst| {
                                            ffi::online_campaign_faction_main_tags(dst, this);
                                        })
                                    },
                                );
                            }
                        }
                        if view::characters(team).is_empty() {
                            {
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    team,
                                    tmp_17.create(|dst| {
                                        ffi::online_campaign_team_tags(
                                            dst,
                                            this,
                                            ffi::online_campaign_main_lobby_team(this),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                } else {
                    if assigned > 0i32 {
                        {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                team,
                                tmp_19.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"arena_team_"),
                                        tmp_18.create(|dst| {
                                            ffi::std_to_string_2(dst, assigned);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        if assigned < 0i32 {
                            {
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
                                ffi::basic_string_assign(
                                    team,
                                    if assigned < 1i32.wrapping_neg() {
                                        tmp_21.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"lobby_team_"),
                                                tmp_20.create(|dst| {
                                                    ffi::std_to_string_2(
                                                        dst,
                                                        assigned.wrapping_neg(),
                                                    );
                                                }),
                                            );
                                        })
                                    } else {
                                        if view::characters(ffi::global_natural_player_team())
                                            .is_empty()
                                        {
                                            tmp_22.create(|dst| {
                                                ffi::init_basic_string_4(
                                                    dst,
                                                    c_text(c"lobby_team_1"),
                                                );
                                            })
                                        } else {
                                            tmp_23.create(|dst| {
                                                ffi::init_basic_string_5(
                                                    dst,
                                                    ffi::global_natural_player_team(),
                                                );
                                            })
                                        }
                                    },
                                );
                            }
                        } else {
                            if ffi::online_uses_lobby_teams(this) && !roster.is_null() {
                                {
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
                                    ffi::basic_string_assign(
                                        team,
                                        if *roster.add(PLAYER_STATE_TEAM).cast::<i32>() > 1i32 {
                                            tmp_25.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    c_text(c"lobby_team_"),
                                                    tmp_24.create(|dst| {
                                                        ffi::std_to_string_2(
                                                            dst,
                                                            *roster
                                                                .add(PLAYER_STATE_TEAM)
                                                                .cast::<i32>(),
                                                        );
                                                    }),
                                                );
                                            })
                                        } else {
                                            if view::characters(ffi::global_natural_player_team())
                                                .is_empty()
                                            {
                                                tmp_26.create(|dst| {
                                                    ffi::init_basic_string_4(
                                                        dst,
                                                        c_text(c"lobby_team_1"),
                                                    );
                                                })
                                            } else {
                                                tmp_27.create(|dst| {
                                                    ffi::init_basic_string_5(
                                                        dst,
                                                        ffi::global_natural_player_team(),
                                                    );
                                                })
                                            }
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        if view::characters(team).is_empty() {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let object: Ptr = if !graph.is_null() {
            ffi::scene_graph_get_object_from_id(graph, avatar)
        } else {
            NULL
        };
        if object.is_null() || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32)) {
            return;
        }
        if {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                ffi::object_get_script_params(object),
                tmp_28.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"Teams"));
                }),
            ) && ffi::std_equal_7(
                ffi::script_params_get_string_val(
                    ffi::object_get_script_params(object),
                    tmp_29.create(|dst| {
                        ffi::init_basic_string_4(dst, c_text(c"Teams"));
                    }),
                ),
                team,
            )
        } {
            return;
        }
        let param_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let param = param_storage.create(|dst| {
            ffi::init_script_param(dst);
        });
        ffi::script_param_set_string(param, team);
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_31 = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            ffi::script_params_insert_script_param(
                ffi::object_get_script_params(object),
                tmp_30.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"Teams"));
                }),
                tmp_31.create(|dst| {
                    ffi::init_script_param_2(dst, param);
                }),
            );
        }
        ffi::movement_object_update_script_params(object);
    }
}

// Online::AssignModeTeams
pub(crate) unsafe extern "C" fn online_assign_mode_teams(this: Ptr, assignments: Ptr) -> bool {
    unsafe {
        if (!ffi::online_is_hosting(this) || *this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return false;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() {
            return false;
        }
        let next_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_unordered_map)));
        let next = next_storage.create(|dst| {
            ffi::init_unordered_map(dst);
        });
        {
            let range1: Ptr = assignments;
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
                    let assignment: Ptr = view::cursor(begin1);
                    {
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *assignment.add(PAIR_FIRST_5).cast::<i32>(),
                        );
                        if (object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32)))
                            || (*assignment.add(PAIR_SECOND_6).cast::<i32>() < 1i32)
                        {
                            return false;
                        }
                        let mut team: i32 = *assignment.add(PAIR_SECOND_6).cast::<i32>();
                        let player_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let player = player_storage.create(|dst| {
                            ffi::init_player_state_2(dst);
                        });
                        if ffi::online_try_get_player_state(
                            this,
                            player,
                            *assignment.add(PAIR_FIRST_5).cast::<i32>(),
                        ) {
                            let slot_2: Ptr = ffi::online_get_lobby_slot(
                                this,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            );
                            {
                                let tmp = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                team = ffi::anonymous_namespace_lich_lobby_assigned_team(
                                    tmp.create(|dst| {
                                        ffi::init_lobby_text(dst, ffi::online_lobby_mode(this));
                                    }),
                                    team,
                                    *player.add(PLAYER_STATE_TEAM).cast::<i32>(),
                                    *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>()
                                        || (!slot_2.is_null()
                                            && *slot_2
                                                .add(LOBBY_SLOT_TEAM_RESERVED)
                                                .cast::<bool>()),
                                    ffi::online_is_competitive(this),
                                    if ffi::online_is_competitive(this) {
                                        ffi::pv_p_rules_rule(tmp_2.create(|dst| {
                                            ffi::init_basic_string_4(dst, c_text(c"teams"));
                                        }))
                                    } else {
                                        0i32
                                    },
                                );
                            }
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                            *(ffi::unordered_map_at_4(
                                next,
                                tmp_3.put(ffi::online_get_original_id(
                                    this,
                                    *assignment.add(PAIR_FIRST_5).cast::<i32>(),
                                )),
                            ))
                            .cast::<i32>() = team;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::unordered_map_swap(this.add(ONLINE_MODE_TEAMS), next);
        {
            let range1_2: Ptr = assignments;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let assignment_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::online_apply_assigned_team(
                            this,
                            *assignment_2.add(PAIR_FIRST_5).cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        ffi::online_broadcast_lobby(this);
        true
    }
}

// Online::RequestPause
pub(crate) unsafe extern "C" fn online_request_pause(
    this: Ptr,
    local_index: u32,
    paused: bool,
    from_menu: bool,
) -> bool {
    if crate::timeline::views::linked() {
        return crate::timeline::views::pause(local_index, paused);
    }
    unsafe {
        if !ffi::online_is_active(this) {
            return false;
        }
        let states_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let states = states_storage.create(|dst| {
            ffi::online_get_local_player_states(dst, this);
        });
        let player_storage = std::pin::pin!(Storage::<8>::new(None));
        let player = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            player_storage.create(|dst| {
                ffi::std_find_if(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(states).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(states).last);
                    }),
                    tmp_3.create(|dst| {
                        {
                            zero_bytes(dst, 4);
                            *dst.add(0).cast::<u32>() = local_index;
                        };
                    }),
                );
            })
        };
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            (view::cursor(player)
                == view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(states).last);
                })))
                || (!(*this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>())
                    && !(ffi::online_is_lobby_host(
                        this,
                        *view::cursor(player)
                            .add(PLAYER_STATE_PLAYER_ID)
                            .cast::<u32>(),
                    )))
        } {
            return false;
        }
        let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let request = request_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"action")),
                tmp_5.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        if from_menu {
                            c_text(c"menu_pause")
                        } else {
                            c_text(c"pause")
                        },
                    );
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"id")),
                tmp_6.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        *view::cursor(player)
                            .add(PLAYER_STATE_PLAYER_ID)
                            .cast::<u32>(),
                    );
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(request, c_text(c"paused")),
                tmp_7.create(|dst| {
                    ffi::init_value_4(dst, paused);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_submit_lobby_request(
                this,
                tmp_8.create(|dst| {
                    anonymous_namespace_encode(dst, request);
                }),
            );
        }
        true
    }
}
pub(crate) unsafe extern "C" fn online_request_pause_callback(environment: Ptr, p: Ptr) -> bool {
    unsafe {
        let local_index = environment.add(0);
        *p.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() == *local_index.cast::<u32>()
    }
}

// PvPRules::CaptureMatchOptions

// A reusable ruleset includes difficulty and game rules. The host's room
// permissions, roster, profiles and save policy belong to the session.
pub(crate) unsafe extern "C" fn pv_p_rules_capture_match_options(output: Ptr) -> Ptr {
    unsafe {
        let snapshot_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let snapshot = snapshot_storage.create(|dst| {
            ffi::init_value_8(dst, OBJECT_VALUE);
        });
        {
            for key in CAMPAIGN_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_match_setting_available(tmp.create(|dst| {
                                ffi::init_basic_string_4(dst, key_value);
                            })) && ffi::config_has_key(ffi::global_config(), key_value)
                        } {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(snapshot, key_value),
                                    tmp_4.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::string_variant_str(
                                                    dst,
                                                    ffi::config_at(
                                                        ffi::global_config(),
                                                        tmp_2.create(|dst| {
                                                            ffi::init_basic_string_4(
                                                                dst, key_value,
                                                            );
                                                        }),
                                                    ),
                                                );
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
        ffi::init_value_7(output, snapshot);
        output
    }
}

// PvPRules::RestoreMatchOptions
pub(crate) unsafe extern "C" fn pv_p_rules_restore_match_options(snapshot: Ptr) -> bool {
    unsafe {
        if !ffi::value_is_object(snapshot) {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::value_get_member_names(dst, snapshot);
            });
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
                    let key_value: Ptr = view::cursor(begin1);
                    {
                        let normalized_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let normalized = normalized_storage.create(|dst| {
                            ffi::init_basic_string_2(dst);
                        });
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !(ffi::value_is_string(ffi::value_at_3(snapshot, key_value)))
                                || !(ffi::anonymous_namespace_normalize_campaign_match_setting(
                                    key_value,
                                    tmp_2.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at_3(snapshot, key_value),
                                        );
                                    }),
                                    normalized,
                                ))
                        } {
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        ffi::anonymous_namespace_apply_campaign_match_snapshot(snapshot);
        true
    }
}

// Online::SaveGameRules
pub(crate) unsafe extern "C" fn online_save_game_rules(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let rules_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let rules = rules_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"match")),
                tmp.create(|dst| {
                    ffi::init_value_8(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            for key in MIGRATION_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_match_setting_available(tmp_2.create(|dst| {
                                ffi::init_basic_string_4(dst, key_value);
                            })) && ffi::config_has_key(ffi::global_config(), key_value)
                        } {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(
                                        ffi::value_at_2(rules, c_text(c"match")),
                                        key_value,
                                    ),
                                    tmp_5.create(|dst| {
                                        ffi::init_value_6(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::string_variant_str(
                                                    dst,
                                                    ffi::config_at(
                                                        ffi::global_config(),
                                                        tmp_3.create(|dst| {
                                                            ffi::init_basic_string_4(
                                                                dst, key_value,
                                                            );
                                                        }),
                                                    ),
                                                );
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
        if !(ffi::value_is_member(
            ffi::value_at_2(rules, c_text(c"match")),
            c_text(c"oo_arena_random"),
        )) {
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(
                        ffi::value_at_2(rules, c_text(c"match")),
                        c_text(c"oo_arena_random"),
                    ),
                    tmp_6.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"0"));
                    }),
                );
            }
        }
        if !(ffi::value_is_member(
            ffi::value_at_2(rules, c_text(c"match")),
            c_text(c"oo_public_game"),
        )) {
            {
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(
                        ffi::value_at_2(rules, c_text(c"match")),
                        c_text(c"oo_public_game"),
                    ),
                    tmp_7.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"1"));
                    }),
                );
            }
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"preset")),
                tmp_9.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        tmp_8.create(|dst| {
                            ffi::config_get_difficulty_preset(dst, ffi::global_config(), false);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"join_character")),
                tmp_10.create(|dst| {
                    ffi::init_value_6(dst, this.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH));
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"allow_pause")),
                tmp_11.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>());
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"force_teams")),
                tmp_12.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>());
                }),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"host_teams")),
                tmp_13.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"build")),
                tmp_14.create(|dst| {
                    ffi::init_value_4(dst, *this.add(ONLINE_LOBBY_BUILD).cast::<bool>());
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(rules, c_text(c"mode_settings")),
                tmp_15.create(|dst| {
                    ffi::online_lobby_mode_settings(dst, this);
                }),
            );
        }
        ffi::init_value_7(output, rules);
        output
    }
}

// Online::ValidateGameRules
pub(crate) unsafe extern "C" fn online_validate_game_rules(this: Ptr, rules: Ptr) -> bool {
    unsafe {
        if ((((((!ffi::value_is_object(rules)
            || !(ffi::value_is_object(ffi::value_at(rules, c_text(c"match")))))
            || !(ffi::value_is_string(ffi::value_at(rules, c_text(c"preset")))))
            || !(ffi::value_is_bool(ffi::value_at(rules, c_text(c"allow_pause")))))
            || !(ffi::value_is_bool(ffi::value_at(rules, c_text(c"force_teams")))))
            || !(ffi::value_is_bool(ffi::value_at(rules, c_text(c"host_teams")))))
            || !(ffi::value_is_bool(ffi::value_at(rules, c_text(c"build")))))
            || !(ffi::online_receive_lobby_mode_settings(
                this,
                ffi::value_at(rules, c_text(c"mode_settings")),
                true,
            ))
        {
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::value_is_member(rules, c_text(c"join_character"))
                && (!(ffi::value_is_string(ffi::value_at(rules, c_text(c"join_character"))))
                    || !(ffi::online_utility_is_safe_character_path(tmp.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(rules, c_text(c"join_character")));
                    }))))
        } {
            return false;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp_2.create(|dst| {
                ffi::value_get_member_names(dst, ffi::value_at(rules, c_text(c"match")));
            });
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
                    let key_value: Ptr = view::cursor(begin1);
                    {
                        let entry: Ptr =
                            ffi::value_at_3(ffi::value_at(rules, c_text(c"match")), key_value);
                        if {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !ffi::value_is_string(entry)
                                || (view::characters(tmp_3.create(|dst| {
                                    ffi::value_as_string(dst, entry);
                                }))
                                .len()
                                    > (64i32 as u64))
                        } {
                            return false;
                        }
                        let value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let value = value_storage.create(|dst| {
                            ffi::value_as_string(dst, entry);
                        });
                        if ffi::std_equal(key_value, c_text(c"oo_arena_bots")) {
                            if (view::characters(value).is_empty()
                                || (view::characters(value).len() > (4i32 as u64)))
                                || (ffi::basic_string_find_first_not_of(
                                    value,
                                    c_text(c"0123456789"),
                                ) != 18446744073709551615u64)
                            {
                                return false;
                            }
                        } else {
                            if ffi::std_equal(key_value, c_text(c"oo_public_game"))
                                || ffi::std_equal(key_value, c_text(c"auto_ledge_grab"))
                            {
                                // Older cards stored ledge assist among match rules. Validate and ignore it on restore.
                                if ((ffi::std_different_4(value, c_text(c"0"))
                                    && ffi::std_different_4(value, c_text(c"1")))
                                    && ffi::std_different_4(value, c_text(c"true")))
                                    && ffi::std_different_4(value, c_text(c"false"))
                                {
                                    return false;
                                }
                            } else {
                                let normalized_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let normalized = normalized_storage.create(|dst| {
                                    ffi::init_basic_string_2(dst);
                                });
                                if !ffi::anonymous_namespace_normalize_campaign_match_setting(
                                    key_value, value, normalized,
                                ) {
                                    return false;
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        true
    }
}

// Online::RestoreGameRules
pub(crate) unsafe extern "C" fn online_restore_game_rules(this: Ptr, rules: Ptr) {
    unsafe {
        if ffi::value_is_string(ffi::value_at(rules, c_text(c"join_character"))) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_set_default_hot_join_character(
                    this,
                    tmp.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(rules, c_text(c"join_character")));
                    }),
                );
            }
        }
        let preset_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let preset = preset_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::anonymous_namespace_normalize_campaign_match_setting(
                tmp_2.create(|dst| {
                    ffi::init_basic_string_4(dst, c_text(c"difficulty_preset"));
                }),
                tmp_3.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(rules, c_text(c"preset")));
                }),
                preset,
            )
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_set_difficulty_preset(
                    ffi::global_config(),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_5(dst, preset);
                    }),
                    false,
                );
            }
        }
        {
            for key in MIGRATION_MATCH_SETTINGS
                .into_iter()
                .chain(crate::insane::keys())
            {
                {
                    let key_value = c_text(key);
                    {
                        let value: Ptr =
                            ffi::value_at(ffi::value_at(rules, c_text(c"match")), key_value);
                        if {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::anonymous_namespace_match_setting_available(tmp_5.create(|dst| {
                                ffi::init_basic_string_4(dst, key_value);
                            })) && ffi::value_is_string(value)
                        } {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::string_variant_assign(
                                    ffi::config_get_ref(ffi::global_config(), key_value),
                                    tmp_6.create(|dst| {
                                        ffi::value_as_string(dst, value);
                                    }),
                                );
                            }
                        }
                    }
                }
            }
        }
        ffi::config_reload_dynamic_settings(ffi::global_config());
        *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at(rules, c_text(c"allow_pause")));
        *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() = false;
        *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at(rules, c_text(c"force_teams")));
        *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at(rules, c_text(c"host_teams")));
        ffi::online_receive_lobby_mode_settings_2(
            this,
            ffi::value_at(rules, c_text(c"mode_settings")),
        );
    }
}

// QueueSelectedLevel

// Campaign level IDs drive story saves and chapter transitions. Arena and
// sandbox entries without an ID use their authored XML path instead.
pub(crate) unsafe extern "C" fn queue_selected_level(camp: Ptr, selected: Ptr) {
    unsafe {
        let level_id_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let level_id = level_id_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if !view::characters(camp).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::engine_scriptable_ui_callback(
                    ffi::engine_instance(),
                    tmp.create(|dst| {
                        ffi::std_add_2(dst, c_text(c"set_campaign "), camp);
                    }),
                );
            }
            let lookup_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let lookup = lookup_storage.create(|dst| {
                ffi::init_basic_string_5(dst, camp);
            });
            let authored_storage = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
            let authored = authored_storage.create(|dst| {
                ffi::mod_loading_get_campaign(dst, ffi::mod_loading_instance(), lookup);
            });
            let relative_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let relative = relative_storage.create(|dst| {
                (if ffi::basic_string_compare(
                    selected,
                    0i32 as u64,
                    12i32 as u64,
                    c_text(c"Data/Levels/"),
                ) == 0i32
                {
                    ffi::basic_string_substr(dst, selected, 12i32 as u64)
                } else {
                    ffi::init_basic_string_5(dst, selected)
                });
            });
            {
                let range2: Ptr = authored.add(CAMPAIGN_LEVELS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).last);
                });
                'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let entry: Ptr = view::cursor(begin2);
                        {
                            let path_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let path = path_storage.create(|dst| {
                                ffi::fixed_string_str(dst, entry.add(LEVEL_PATH));
                            });
                            if {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (ffi::std_equal_7(path, relative)
                                    || ffi::std_equal_7(path, selected))
                                    || ffi::std_equal_7(
                                        tmp_2.create(|dst| {
                                            ffi::fixed_string_str_2(dst, entry.add(LEVEL_ID));
                                        }),
                                        selected,
                                    )
                            } {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        level_id,
                                        tmp_3.create(|dst| {
                                            ffi::fixed_string_str_2(dst, entry.add(LEVEL_ID));
                                        }),
                                    );
                                }
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 824);
                }
            }
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::engine_scriptable_ui_callback(
                ffi::engine_instance(),
                if view::characters(level_id).is_empty() {
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_5(dst, selected);
                    })
                } else {
                    tmp_5.create(|dst| {
                        ffi::std_add_2(dst, c_text(c"load_campaign_level "), level_id);
                    })
                },
            );
        }
    }
}

// Online::StartSinglePlayer
pub(crate) unsafe extern "C" fn online_start_single_player(this: Ptr, level: Ptr) -> bool {
    unsafe {
        if ((!ffi::online_single_player_setup(this) || !ffi::online_can_adopt_local_session(this))
            || view::characters(this.add(ONLINE_LOBBY_MODE)).is_empty())
            || ffi::online_is_competitive(this)
        {
            return false;
        }
        let selected_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let selected = selected_storage.create(|dst| {
            ffi::init_basic_string_5(
                dst,
                if view::characters(level).is_empty() {
                    this.add(ONLINE_LOBBY_MAP)
                } else {
                    level
                },
            );
        });
        if !crate::generated::launch(&mut *selected.cast(), 1, 1) {
            return false;
        }
        if ((view::characters(selected).is_empty()
            || ((*(view::characters(selected).first).cast::<i8>() as i32) == (64i8 as i32)))
            || (ffi::basic_string_find(selected, c_text(c"..")) != 18446744073709551615u64))
            || !(ffi::file_exists(selected, K_ANY_PATH as i32))
        {
            return false;
        }
        *this.add(ONLINE_SINGLE_PLAYER_SETUP).cast::<bool>() = false;
        *this.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>() = true;
        ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_MAP), selected);
        if *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() {
            ffi::begin_honour_campaign_save(ffi::engine_instance().add(ENGINE_SAVE_FILE));
        }
        ffi::session_mods_clear();
        ffi::friendly_progression_new_session(true);
        ffi::online_reset_mode_challenge(this);
        ffi::queue_selected_level(this.add(ONLINE_LOBBY_CAMPAIGN), selected);
        true
    }
}

// Online::StartLobbyGame
pub(crate) unsafe extern "C" fn online_start_lobby_game(
    this: Ptr,
    level: Ptr,
    campaign: Ptr,
    build: bool,
    actor: u32,
) -> bool {
    unsafe { launch(this, level, campaign, build, actor, Launch::Play) }
}

// Command Link and the replay reader supply a complete logical roster.
// Even a one-seat recording must replay the session it actually recorded.
pub(crate) unsafe fn start_recorded_room(this: Ptr, blank: Ptr, host: u32) -> bool {
    unsafe { launch(this, blank, blank, false, host, Launch::RecordedRoom) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Launch {
    Play,
    RecordedRoom,
    Launcher,
}

// A menu may select an entry map the lobby could not have known before
// Start. Commit the roster only when the host has resolved that map.
pub(crate) unsafe fn begin_launcher_level(this: Ptr, path: Ptr) -> bool {
    unsafe {
        if !*this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
            || !crate::text::bytes(this.add(ONLINE_LOBBY_MAP)).starts_with(b"@launcher:")
        {
            return true;
        }
        // Command Link returns to the lobby to invite peers to this map.
        if ffi::online_is_local_only_session(this)
            && crate::timeline::defer_launcher(
                crate::text::bytes(this.add(ONLINE_LOBBY_MAP)),
                crate::text::bytes(path),
            )
        {
            return false;
        }
        launch(
            this,
            path,
            this.add(ONLINE_LOBBY_CAMPAIGN),
            false,
            u32::MAX,
            Launch::Launcher,
        )
    }
}

unsafe fn launch(
    this: Ptr,
    level: Ptr,
    campaign: Ptr,
    build: bool,
    mut actor: u32,
    source: Launch,
) -> bool {
    unsafe {
        actor = ffi::online_resolve_lobby_actor(this, actor);
        if (ffi::online_lobby_migration_busy(this) || !ffi::online_is_lobby_host(this, actor))
            || !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
        {
            return false;
        }
        if ffi::online_is_client(this) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"start"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_submit_lobby_request(
                    this,
                    tmp_3.create(|dst| {
                        anonymous_namespace_encode(dst, request);
                    }),
                );
            }
            return true;
        }
        if !party::can_start() {
            return false;
        }
        let selected_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let selected = selected_storage.create(|dst| {
            ffi::init_basic_string_5(
                dst,
                if view::characters(level).is_empty() {
                    this.add(ONLINE_LOBBY_MAP)
                } else {
                    level
                },
            );
        });
        let camp_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let camp = camp_storage.create(|dst| {
            ffi::init_basic_string_5(
                dst,
                if view::characters(campaign).is_empty() {
                    this.add(ONLINE_LOBBY_CAMPAIGN)
                } else {
                    campaign
                },
            );
        });
        if crate::text::bytes(selected).starts_with(b"@generate:") {
            // Only a new host selection can draw a seed. Recorded sessions
            // always carry the complete path fixed by the original owner.
            if source == Launch::RecordedRoom {
                return false;
            }
            let seats = super::roster::seats(this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read());
            let teams = seats
                .iter()
                .map(|seat| seat.team)
                .collect::<std::collections::BTreeSet<_>>();
            if !crate::generated::launch(&mut *selected.cast(), seats.len(), teams.len()) {
                return false;
            }
        } else if crate::generated::level(crate::text::bytes(selected))
            && !crate::generated::launch(&mut *selected.cast(), 0, 0)
        {
            return false;
        }
        if (view::characters(selected).is_empty()
            || ((*(view::characters(selected).first).cast::<i8>() as i32) == (64i8 as i32)))
            || (ffi::basic_string_find(selected, c_text(c"..")) != 18446744073709551615u64)
        {
            return false;
        }
        let building: bool = if view::characters(level).is_empty() {
            *this.add(ONLINE_LOBBY_BUILD).cast::<bool>()
        } else {
            build
        };
        let restoring =
            ffi::session_saves_lobby_slot(this.add(ONLINE_LOBBY_MODE), camp, selected, building)
                >= 0;
        if !super::online::session_storage::prepare_launch(this, restoring) {
            return false;
        }
        // A plain solo level can run its original campaign or arena script,
        // without copying the lobby's player, inventory and avatar state every
        // frame. A reserved seat, build session or gameplay mod keeps the party.
        if source == Launch::Play
            && !restoring
            && !building
            && ffi::online_is_local_only_session(this)
            && !ffi::online_is_competitive(this)
            && ffi::map_size(this.add(ONLINE_LOBBY_SLOTS)) == 1
            && ffi::unordered_map_size(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
            ) == 1
            && online_lobby_player_id_for_local_index(this, 0) == 255
            && !needs_local_seats(this)
        {
            if view::characters(this.add(ONLINE_LOBBY_MODE)).is_empty()
                || !ffi::file_exists(selected, K_ANY_PATH as i32)
            {
                return false;
            }
            crate::profiles::remember_solo(255);
            super::online::stop_multiplayer(this, false);
            this.add(ONLINE_SINGLE_PLAYER_SETUP)
                .cast::<bool>()
                .write(true);
            ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_CAMPAIGN), camp);
            this.add(ONLINE_LOBBY_BUILD).cast::<bool>().write(false);
            return online_start_single_player(this, selected);
        }
        if source == Launch::Launcher {
            ffi::basic_string_assign_2(this.add(ONLINE_LOBBY_MAP), selected);
        }
        *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() = false;
        if *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() {
            ffi::begin_honour_campaign_save(ffi::engine_instance().add(ENGINE_SAVE_FILE));
        }
        ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
        if !(ffi::session_saves_resume_lobby(this.add(ONLINE_LOBBY_MODE), camp, selected, building))
        {
            ffi::friendly_progression_new_session(true);
            ffi::online_reset_mode_challenge(this);
            if ffi::online_is_survival_mode(this) {
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::session_mods_set_data(
                        tmp_4.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"og-online-survival"));
                        }),
                        tmp_5.create(|dst| {
                            ffi::init_basic_string_4(dst, c_text(c"{}"));
                        }),
                    );
                }
            }
        }
        *this.add(ONLINE_LOBBY_START_PENDING).cast::<bool>() = true;
        if building {
            ffi::online_build_on_load(this);
        }
        ffi::online_set_build_session(this, building);
        ffi::online_broadcast_lobby(this);
        if source != Launch::Launcher {
            ffi::queue_selected_level(camp, selected);
        }
        true
    }
}

// Online::ReceiveLobbyControl
pub(crate) unsafe extern "C" fn online_receive_lobby_control(
    this: Ptr,
    mut from: u8,
    payload: Ptr,
) {
    unsafe {
        if (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return;
        }
        let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let message = message_storage.create(|dst| {
            ffi::init_value(dst);
        });
        if !ffi::reader_parse(payload, message, false) || !ffi::value_is_object(message) {
            return;
        }
        if ffi::online_handle_lobby_migration_control(this, from, payload) {
            return;
        }
        let action_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let action = {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            action_storage.create(|dst| {
                ffi::value_as_string(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"action"),
                            tmp.create(|dst| {
                                ffi::init_value_2(dst, c_text(c""));
                            }),
                        );
                    }),
                );
            })
        };
        if (ffi::online_lobby_migration_busy(this)
            && ffi::std_different_4(action, c_text(c"snapshot")))
            && ffi::std_different_4(action, c_text(c"device"))
        {
            return;
        }
        if (ffi::std_equal(action, c_text(c"match_defeat"))
            || ffi::std_equal(action, c_text(c"match_scores")))
            || ffi::std_equal(action, c_text(c"match_recover"))
        {
            ffi::match_score_receive(from as u32, message);
            return;
        }
        if ffi::online_is_client(this) {
            if ((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"pvp_traits")) {
                ffi::pv_p_rules_receive(ffi::value_at_2(message, c_text(c"actors")));
                return;
            }
            if ((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"vampirism")) {
                ffi::player_sight_receive_healing(message);
                return;
            }
            if ((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"player_sight")) {
                ffi::player_sight_receive(ffi::value_at_2(message, c_text(c"rows")));
                return;
            }
            if ((((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"team_death")))
                && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id"))))
                && ffi::value_is_int(ffi::value_at_2(message, c_text(c"avatar")))
            {
                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                let it = {
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    it_storage.create(|dst| {
                        ffi::unordered_map_find_2(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                            tmp_3.put(ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id")))),
                        );
                    })
                };
                if {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    (ffi::std_detail_different_2(
                        it,
                        tmp_4.create(|dst| {
                            ffi::unordered_map_end_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                            );
                        }),
                    ) && ((*ffi::node_iterator_get(it)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_PEER_ID)
                        .cast::<u8>() as i32)
                        == (ffi::online_local_peer_id(this) as i32)))
                        && (ffi::online_get_original_id(
                            this,
                            *ffi::node_iterator_get(it)
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>(),
                        ) == ffi::value_as_int(ffi::value_at_2(message, c_text(c"avatar"))))
                } {
                    ffi::anonymous_namespace_end_team_life(ffi::anonymous_namespace_team_body(
                        ffi::engine_get_scene_graph(ffi::engine_instance()),
                        *ffi::node_iterator_get(it)
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>(),
                    ));
                }
                return;
            }
            if (((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"profile_declined")))
                && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id")))
            {
                ffi::local_profiles_rejected(ffi::value_as_u_int(ffi::value_at_2(
                    message,
                    c_text(c"id"),
                )));
                return;
            }
            if ((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"join_denied")) {
                let index: u32 = {
                    let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_as_u_int(tmp_6.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"local_index"),
                            tmp_5.create(|dst| {
                                ffi::init_value_3(dst, 4294967295u32);
                            }),
                        );
                    }))
                };
                if {
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    ((index as u64)
                        < view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len())
                        && ((index as u64)
                            >= view::elements::<72>(tmp_7.create(|dst| {
                                ffi::online_get_local_player_states(dst, this);
                            }))
                            .len())
                } {
                    ffi::online_remove_local_lobby_profile(this, index);
                }
                return;
            }
            if ((from as i32) == 0i32) && ffi::std_equal(action, c_text(c"mod_state")) {
                ffi::session_mods_receive_update(ffi::value_at_2(message, c_text(c"session_mods")));
                return;
            }
            if (((from as i32) != 0i32) || ffi::std_different_4(action, c_text(c"snapshot")))
                || !(ffi::value_is_array(ffi::value_at_2(message, c_text(c"players"))))
            {
                return;
            }
            let mod_error_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let mod_error = mod_error_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            if !(ffi::online_receive_lobby_mode_settings(
                this,
                ffi::value_at_2(message, c_text(c"mode_settings")),
                true,
            )) || !(ffi::session_mods_validate(
                ffi::value_at_2(message, c_text(c"session_mods")),
                NETWORK,
                mod_error,
            )) {
                return;
            }
            let returning: bool = {
                let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>())
                    && ffi::value_as_bool(tmp_9.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"waiting"),
                            tmp_8.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }))
            };
            if returning {
                ffi::session_mods_clear();
                ffi::online_prepare_return_to_lobby(this);
            }
            let incoming_local_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
            let incoming_local = incoming_local_storage.create(|dst| {
                ffi::init_set_2(dst);
            });
            {
                let range2: Ptr = ffi::value_at_2(message, c_text(c"players"));
                let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::value_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::value_end(dst, range2);
                });
                while ffi::value_iterator_base_different(begin2, end2) {
                    {
                        let row: Ptr = ffi::value_iterator_star(begin2);
                        {
                            if {
                                let tmp_10 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_11 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_12 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_13 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                !(ffi::value_as_bool(tmp_11.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"bot"),
                                        tmp_10.create(|dst| {
                                            ffi::init_value_4(dst, false);
                                        }),
                                    );
                                }))) && (ffi::value_as_u_int(tmp_13.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        row,
                                        c_text(c"peer"),
                                        tmp_12.create(|dst| {
                                            ffi::init_value_5(dst, 0i32);
                                        }),
                                    );
                                })) == (ffi::online_local_peer_id(this) as u32))
                            } {
                                {
                                    let tmp_14 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    let tmp_15 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_17.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            incoming_local,
                                            tmp_16.put(ffi::value_as_u_int(tmp_15.create(|dst| {
                                                ffi::value_get(
                                                    dst,
                                                    row,
                                                    c_text(c"id"),
                                                    tmp_14.create(|dst| {
                                                        ffi::init_value_5(dst, 0i32);
                                                    }),
                                                );
                                            }))),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    ffi::value_iterator_next(begin2);
                }
            }
            if !ffi::set_empty(incoming_local)
                && !(view::characters(this.add(ONLINE_DIRECT_ADDRESS)).is_empty())
            {
                ffi::host_directory_remember(this.add(ONLINE_DIRECT_ADDRESS));
                ffi::basic_string_clear(this.add(ONLINE_DIRECT_ADDRESS));
            }
            let removed_local_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
            let removed_local = removed_local_storage.create(|dst| {
                ffi::init_vector_11(dst);
            });
            let previous_local_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let previous_local = previous_local_storage.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let previous_ids_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
            let previous_ids = previous_ids_storage.create(|dst| {
                ffi::init_set_2(dst);
            });
            {
                let range2_2: Ptr = previous_local;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let previous_value: Ptr = view::cursor(begin2_2);
                        {
                            {
                                let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_18.create(|dst| {
                                    ffi::set_insert_3(
                                        dst,
                                        previous_ids,
                                        previous_value.add(PLAYER_STATE_PLAYER_ID),
                                    );
                                });
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 72);
                }
            }
            {
                let range2_3: Ptr = previous_local;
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
                        let previous_value_2: Ptr = view::cursor(begin2_3);
                        {
                            if !(ffi::set_count_2(
                                incoming_local,
                                previous_value_2.add(PLAYER_STATE_PLAYER_ID),
                            ) != 0u64)
                            {
                                let mut rebound: bool = false;
                                {
                                    let range4: Ptr = ffi::value_at_2(message, c_text(c"players"));
                                    let begin4_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        ffi::value_begin(dst, range4);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        ffi::value_end(dst, range4);
                                    });
                                    while ffi::value_iterator_base_different(begin4, end4) {
                                        {
                                            let row_2: Ptr = ffi::value_iterator_star(begin4);
                                            {
                                                if {
                                                    let tmp_19 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_20 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_21 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_22 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_23 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_24 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_25 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_26 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_27 =
                                                        std::pin::pin!(Storage::<4>::new(None));
                                                    ((!(ffi::value_as_bool(tmp_20.create(
                                                        |dst| {
                                                            ffi::value_get(
                                                                dst,
                                                                row_2,
                                                                c_text(c"bot"),
                                                                tmp_19.create(|dst| {
                                                                    ffi::init_value_4(dst, false);
                                                                }),
                                                            );
                                                        },
                                                    ))) && (ffi::value_as_u_int(tmp_22.create(
                                                        |dst| {
                                                            ffi::value_get(
                                                                dst,
                                                                row_2,
                                                                c_text(c"peer"),
                                                                tmp_21.create(|dst| {
                                                                    ffi::init_value_5(dst, 0i32);
                                                                }),
                                                            );
                                                        },
                                                    )) == (ffi::online_local_peer_id(this)
                                                        as u32)))
                                                        && (ffi::value_as_u_int(tmp_24.create(
                                                            |dst| {
                                                                ffi::value_get(
                                                                    dst,
                                                                    row_2,
                                                                    c_text(c"local_index"),
                                                                    tmp_23.create(|dst| {
                                                                        ffi::init_value_3(
                                                                            dst,
                                                                            4294967295u32,
                                                                        );
                                                                    }),
                                                                );
                                                            },
                                                        )) == *previous_value_2
                                                            .add(PLAYER_STATE_LOCAL_INDEX)
                                                            .cast::<u32>()))
                                                        && !(ffi::set_count_2(
                                                            previous_ids,
                                                            tmp_27.put(ffi::value_as_u_int(
                                                                tmp_26.create(|dst| {
                                                                    ffi::value_get(
                                                                        dst,
                                                                        row_2,
                                                                        c_text(c"id"),
                                                                        tmp_25.create(|dst| {
                                                                            ffi::init_value_5(
                                                                                dst, 0i32,
                                                                            );
                                                                        }),
                                                                    );
                                                                }),
                                                            )),
                                                        ) != 0u64)
                                                } {
                                                    rebound = true;
                                                }
                                            }
                                        }
                                        ffi::value_iterator_next(begin4);
                                    }
                                }
                                if !rebound {
                                    ffi::vector_push_back_10(
                                        removed_local,
                                        previous_value_2.add(PLAYER_STATE_LOCAL_INDEX),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 72);
                }
            }
            {
                let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_3(
                    tmp_28.create(|dst| {
                        ffi::vector_rbegin(dst, removed_local);
                    }),
                    tmp_29.create(|dst| {
                        ffi::vector_rend(dst, removed_local);
                    }),
                );
            }
            {
                let range2_4: Ptr = removed_local;
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let index_2: u32 = *view::cursor(begin2_4).cast::<u32>();
                        {
                            ffi::online_remove_local_lobby_profile(this, index_2);
                        }
                    }
                    view::advance_cursor(begin2_4, 4);
                }
            }
            party::receive(&*message.cast());
            ffi::local_profiles_receive(ffi::value_at_2(message, c_text(c"profiles")));
            if {
                let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                (*this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
                    && !(ffi::value_as_bool(tmp_31.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"waiting"),
                            tmp_30.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }))))
                    && ffi::value_as_bool(tmp_33.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"honour_mode"),
                            tmp_32.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }))
            } {
                ffi::begin_honour_campaign_save(ffi::engine_instance().add(ENGINE_SAVE_FILE));
            }
            {
                let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_WAITING).cast::<bool>() =
                    ffi::value_as_bool(tmp_35.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"waiting"),
                            tmp_34.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            let save_slot: Ptr = ffi::value_at_2(message, c_text(c"save_slot"));
            *this.add(ONLINE_REMOTE_LOBBY_SAVE_SLOT).cast::<i32>() =
                if (ffi::value_is_int(save_slot) && (ffi::value_as_int(save_slot) >= 0i32))
                    && (ffi::value_as_int(save_slot) < 7i32)
                {
                    ffi::value_as_int(save_slot)
                } else {
                    1i32.wrapping_neg()
                };
            {
                let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_LOBBY_MODE),
                    tmp_38.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            tmp_37.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"mode"),
                                    tmp_36.create(|dst| {
                                        ffi::init_value_2(dst, c_text(c""));
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_39 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_LOBBY_CAMPAIGN),
                    tmp_41.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            tmp_40.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"campaign"),
                                    tmp_39.create(|dst| {
                                        ffi::init_value_2(dst, c_text(c""));
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    this.add(ONLINE_LOBBY_MAP),
                    tmp_44.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            tmp_43.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"map"),
                                    tmp_42.create(|dst| {
                                        ffi::init_value_2(dst, c_text(c""));
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            *this.add(ONLINE_LOBBY_LAYOUT).cast::<u32>() = ffi::read_layout(message);
            {
                let tmp_45 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_46 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_BUILD).cast::<bool>() =
                    ffi::value_as_bool(tmp_46.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"build"),
                            tmp_45.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            {
                let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_48 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>() =
                    ffi::value_as_bool(tmp_48.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"allow_all_pause"),
                            tmp_47.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            {
                let tmp_49 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_50 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() =
                    ffi::value_as_bool(tmp_50.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"honour_mode"),
                            tmp_49.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            {
                let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>() =
                    ffi::value_as_bool(tmp_52.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"force_teams"),
                            tmp_51.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            {
                let tmp_53 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_54 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS).cast::<bool>() =
                    ffi::value_as_bool(tmp_54.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"host_controls_teams"),
                            tmp_53.create(|dst| {
                                ffi::init_value_4(dst, true);
                            }),
                        );
                    }));
            }
            let definitions_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
            let definitions = definitions_storage.create(|dst| {
                ffi::init_map(dst);
            });
            let mut next_slot: u32 = 0u32;
            if ffi::anonymous_namespace_decode_slot_definitions(
                ffi::value_at_2(message, c_text(c"slot_definitions")),
                definitions,
                (&raw mut next_slot).cast::<u8>(),
            ) {
                ffi::map_assign(this.add(ONLINE_LOBBY_SLOTS), ffi::std_move_3(definitions));
                {
                    let tmp_55 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_56 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    *this.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>() =
                        ffi::value_as_int(tmp_56.create(|dst| {
                            ffi::value_get(
                                dst,
                                ffi::value_at_2(message, c_text(c"slot_definitions")),
                                c_text(c"ai_style"),
                                tmp_55.create(|dst| {
                                    ffi::init_value_5(dst, MODE);
                                }),
                            );
                        }));
                }
                *this.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>() =
                    ffi::value_as_bool(ffi::value_at_2(
                        ffi::value_at_2(message, c_text(c"slot_definitions")),
                        c_text(c"auto_admit"),
                    ));
                {
                    let tmp_57 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_58 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    *this.add(ONLINE_LOBBY_ALLOW_LATECOMERS).cast::<bool>() =
                        ffi::value_as_bool(tmp_58.create(|dst| {
                            ffi::value_get(
                                dst,
                                ffi::value_at_2(message, c_text(c"slot_definitions")),
                                c_text(c"allow_latecomers"),
                                tmp_57.create(|dst| {
                                    ffi::init_value_4(dst, true);
                                }),
                            );
                        }));
                }
                *this.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>() = next_slot;
            }
            ffi::online_receive_lobby_mode_settings_2(
                this,
                ffi::value_at_2(message, c_text(c"mode_settings")),
            );
            ffi::session_mods_restore(ffi::value_at_2(message, c_text(c"session_mods")), NETWORK);
            ffi::anonymous_namespace_apply_campaign_match_snapshot(ffi::value_at_2(
                message,
                c_text(c"match_settings"),
            ));
            {
                let tmp_59 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_60 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this
                    .add(ONLINE_LOBBY_AUTHORITY)
                    .add(STATE_HOST)
                    .cast::<u32>() = ffi::value_as_u_int(tmp_60.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"decision_host"),
                        tmp_59.create(|dst| {
                            ffi::init_value_5(dst, 255i32);
                        }),
                    );
                }));
            }
            {
                let tmp_61 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_62 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_REMOTE_CUTSCENE_ACTIVE).cast::<bool>() =
                    ffi::value_as_bool(tmp_62.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"cutscene"),
                            tmp_61.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            {
                let tmp_63 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_64 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>() =
                    ffi::value_as_u_int(tmp_64.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"campaign_main_player"),
                            tmp_63.create(|dst| {
                                ffi::init_value_5(dst, 255i32);
                            }),
                        );
                    }));
            }
            {
                let tmp_65 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_66 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_CAMPAIGN_MAIN_AVATAR_ID).cast::<i32>() =
                    if *this.add(ONLINE_LOADING).cast::<bool>() {
                        1i32.wrapping_neg()
                    } else {
                        ffi::online_get_object_id(
                            this,
                            ffi::value_as_int(tmp_66.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"campaign_main_object"),
                                    tmp_65.create(|dst| {
                                        ffi::init_value_5(dst, 1i32.wrapping_neg());
                                    }),
                                );
                            })),
                        )
                    };
            }
            ffi::map_clear(this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS));
            {
                let range2_5: Ptr = ffi::value_at_2(message, c_text(c"leaders"));
                let begin2_5_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    ffi::value_begin(dst, range2_5);
                });
                let end2_5_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    ffi::value_end(dst, range2_5);
                });
                while ffi::value_iterator_base_different(begin2_5, end2_5) {
                    {
                        let leader: Ptr = ffi::value_iterator_star(begin2_5);
                        {
                            {
                                let tmp_67 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_68 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_69 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_70 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_71 = std::pin::pin!(Storage::<1>::new(None));
                                *(ffi::map_at(
                                    this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS),
                                    tmp_71.put(ffi::value_as_u_int(tmp_70.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            leader,
                                            c_text(c"peer"),
                                            tmp_69.create(|dst| {
                                                ffi::init_value_5(dst, 255i32);
                                            }),
                                        );
                                    })) as u8),
                                ))
                                .cast::<u32>() = ffi::value_as_u_int(tmp_68.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        leader,
                                        c_text(c"player"),
                                        tmp_67.create(|dst| {
                                            ffi::init_value_5(dst, 255i32);
                                        }),
                                    );
                                }));
                            }
                        }
                    }
                    ffi::value_iterator_next(begin2_5);
                }
            }
            {
                let tmp_72 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_73 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    ffi::global_natural_player_team(),
                    tmp_74.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            tmp_73.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"natural_team"),
                                    tmp_72.create(|dst| {
                                        ffi::init_value_2(dst, c_text(c""));
                                    }),
                                );
                            }),
                        );
                    }),
                );
            }
            let faction_data: Ptr = ffi::value_at_2(message, c_text(c"campaign_factions"));
            if (((ffi::value_is_object(faction_data)
                && ffi::value_is_string(ffi::value_at(faction_data, c_text(c"level"))))
                && ffi::value_is_string(ffi::value_at(faction_data, c_text(c"main_tags"))))
                && ffi::value_is_string(ffi::value_at(faction_data, c_text(c"prefix"))))
                && ffi::value_is_array(ffi::value_at(faction_data, c_text(c"enemies")))
            {
                let profiles_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let profiles = profiles_storage.create(|dst| {
                    ffi::init_vector_3(dst);
                });
                {
                    let range3: Ptr = ffi::value_at(faction_data, c_text(c"enemies"));
                    let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::value_begin_2(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::value_end_2(dst, range3);
                    });
                    while ffi::value_iterator_base_different(begin3, end3) {
                        {
                            let profile: Ptr = ffi::value_const_iterator_star(begin3);
                            {
                                if ffi::value_is_string(profile) {
                                    {
                                        let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::vector_push_back_5(
                                            profiles,
                                            tmp_75.create(|dst| {
                                                ffi::value_as_string(dst, profile);
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                        ffi::value_const_iterator_next(begin3);
                    }
                }
                {
                    let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_77 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_78 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_79 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_80 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_81 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_82 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::online_receive_campaign_factions(
                        this,
                        tmp_76.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at(faction_data, c_text(c"level")),
                            );
                        }),
                        tmp_77.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at(faction_data, c_text(c"main_tags")),
                            );
                        }),
                        profiles,
                        tmp_78.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at(faction_data, c_text(c"prefix")),
                            );
                        }),
                        ffi::value_as_int(tmp_80.create(|dst| {
                            ffi::value_get(
                                dst,
                                faction_data,
                                c_text(c"main_team"),
                                tmp_79.create(|dst| {
                                    ffi::init_value_5(dst, 1i32);
                                }),
                            );
                        })),
                        ffi::value_as_u_int(tmp_82.create(|dst| {
                            ffi::value_get(
                                dst,
                                faction_data,
                                c_text(c"anchor_player"),
                                tmp_81.create(|dst| {
                                    ffi::init_value_3(
                                        dst,
                                        *this.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>(),
                                    );
                                }),
                            );
                        })),
                    );
                }
            }
            ffi::unordered_map_clear(this.add(ONLINE_MODE_TEAMS));
            {
                let range2_6: Ptr = ffi::value_at_2(message, c_text(c"mode_teams"));
                let begin2_6_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    ffi::value_begin(dst, range2_6);
                });
                let end2_6_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    ffi::value_end(dst, range2_6);
                });
                while ffi::value_iterator_base_different(begin2_6, end2_6) {
                    {
                        let assignment: Ptr = ffi::value_iterator_star(begin2_6);
                        {
                            let team: i32 = {
                                let tmp_83 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_84 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_as_int(tmp_84.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        assignment,
                                        c_text(c"team"),
                                        tmp_83.create(|dst| {
                                            ffi::init_value_5(dst, 0i32);
                                        }),
                                    );
                                }))
                            };
                            if (team != 0i32) && (team != i32::MIN) {
                                {
                                    let tmp_85 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    let tmp_86 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    let tmp_87 = std::pin::pin!(Storage::<4>::new(None));
                                    *(ffi::unordered_map_at_4(
                                        this.add(ONLINE_MODE_TEAMS),
                                        tmp_87.put(ffi::value_as_int(tmp_86.create(|dst| {
                                            ffi::value_get(
                                                dst,
                                                assignment,
                                                c_text(c"object"),
                                                tmp_85.create(|dst| {
                                                    ffi::init_value_5(dst, 1i32.wrapping_neg());
                                                }),
                                            );
                                        }))),
                                    ))
                                    .cast::<i32>() = team;
                                }
                            }
                        }
                    }
                    ffi::value_iterator_next(begin2_6);
                }
            }
            {
                let tmp_88 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_89 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                *this.add(ONLINE_TIME_FROZEN).cast::<bool>() =
                    ffi::value_as_bool(tmp_89.create(|dst| {
                        ffi::value_get(
                            dst,
                            message,
                            c_text(c"frozen"),
                            tmp_88.create(|dst| {
                                ffi::init_value_4(dst, false);
                            }),
                        );
                    }));
            }
            ffi::engine_commit_pause(ffi::engine_instance());
            let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
            let present = present_storage.create(|dst| {
                ffi::init_set_2(dst);
            });
            {
                let range2_7: Ptr = ffi::value_at_2(message, c_text(c"players"));
                let begin2_7_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_7 = begin2_7_storage.create(|dst| {
                    ffi::value_begin(dst, range2_7);
                });
                let end2_7_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_7 = end2_7_storage.create(|dst| {
                    ffi::value_end(dst, range2_7);
                });
                while ffi::value_iterator_base_different(begin2_7, end2_7) {
                    {
                        let row_3: Ptr = ffi::value_iterator_star(begin2_7);
                        {
                            let state_storage =
                                std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                            let state = state_storage.create(|dst| {
                                ffi::init_player_state_2(dst);
                            });
                            {
                                let tmp_90 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_91 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() =
                                    ffi::value_as_u_int(tmp_91.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"id"),
                                            tmp_90.create(|dst| {
                                                ffi::init_value_5(dst, 0i32);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_92 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_93 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_PEER_ID).cast::<u8>() =
                                    ffi::value_as_u_int(tmp_93.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"peer"),
                                            tmp_92.create(|dst| {
                                                ffi::init_value_5(dst, 0i32);
                                            }),
                                        );
                                    })) as u8;
                            }
                            {
                                let tmp_94 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_95 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() =
                                    ffi::value_as_u_int(tmp_95.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"local_index"),
                                            tmp_94.create(|dst| {
                                                ffi::init_value_5(dst, 0i32);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_96 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_97 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_98 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    state.add(PLAYER_STATE_PLAYERNAME),
                                    tmp_98.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            tmp_97.create(|dst| {
                                                ffi::value_get(
                                                    dst,
                                                    row_3,
                                                    c_text(c"name"),
                                                    tmp_96.create(|dst| {
                                                        ffi::init_value_2(dst, c_text(c"UNKNOWN"));
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_99 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_100 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_TEAM).cast::<i32>() =
                                    ffi::value_as_int(tmp_100.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"team"),
                                            tmp_99.create(|dst| {
                                                ffi::init_value_5(dst, 1i32);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_101 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_102 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_SCREEN).cast::<i32>() =
                                    ffi::value_as_int(tmp_102.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"screen"),
                                            tmp_101.create(|dst| {
                                                ffi::init_value_5(dst, 1i32);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_103 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_104 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_CONNECTED).cast::<bool>() =
                                    ffi::value_as_bool(tmp_104.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"connected"),
                                            tmp_103.create(|dst| {
                                                ffi::init_value_4(dst, true);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_105 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_106 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_IS_BOT).cast::<bool>() =
                                    ffi::value_as_bool(tmp_106.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"bot"),
                                            tmp_105.create(|dst| {
                                                ffi::init_value_4(dst, false);
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_107 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_108 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() =
                                    if *this.add(ONLINE_LOADING).cast::<bool>() {
                                        1i32.wrapping_neg()
                                    } else {
                                        ffi::online_get_object_id(
                                            this,
                                            ffi::value_as_int(tmp_108.create(|dst| {
                                                ffi::value_get(
                                                    dst,
                                                    row_3,
                                                    c_text(c"object"),
                                                    tmp_107.create(|dst| {
                                                        ffi::init_value_5(dst, 1i32.wrapping_neg());
                                                    }),
                                                );
                                            })),
                                        )
                                    };
                            }
                            {
                                let tmp_109 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_110 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                    ffi::value_as_int(tmp_110.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"controller"),
                                            tmp_109.create(|dst| {
                                                ffi::init_value_5(dst, 1i32.wrapping_neg());
                                            }),
                                        );
                                    }));
                            }
                            {
                                let tmp_111 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_112 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                *state.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                    ffi::value_as_int(tmp_112.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            row_3,
                                            c_text(c"camera"),
                                            tmp_111.create(|dst| {
                                                ffi::init_value_5(dst, 1i32.wrapping_neg());
                                            }),
                                        );
                                    }));
                            }
                            if *state.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                *state.add(PLAYER_STATE_PEER_ID).cast::<u8>() = 255i32 as u8;
                                *state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() = u32::MAX;
                                *state.add(PLAYER_STATE_SCREEN).cast::<i32>() = 0i32;
                                *state.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>() =
                                    1i32.wrapping_neg();
                                *state.add(PLAYER_STATE_CAMERA_ID).cast::<i32>() =
                                    1i32.wrapping_neg();
                                let graph: Ptr =
                                    ffi::engine_get_scene_graph(ffi::engine_instance());
                                let object: Ptr = if !graph.is_null()
                                    && (*state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                        != 1i32.wrapping_neg())
                                {
                                    ffi::scene_graph_get_object_from_id(
                                        graph,
                                        *state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    )
                                } else {
                                    NULL
                                };
                                if !object.is_null()
                                    && ((ffi::object_get_type(object) as i32)
                                        == (MOVEMENT_OBJECT as i32))
                                {
                                    let bot: Ptr = object;
                                    *bot.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = false;
                                    *bot.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() = false;
                                    *bot.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>() =
                                        1i32.wrapping_neg();
                                    *bot.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = 0i32;
                                }
                            }
                            if (!(*state.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                && ((*state.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                                    == (ffi::online_local_peer_id(this) as i32)))
                                && ((*state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64)
                                    < view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES))
                                        .len())
                            {
                                ffi::basic_string_assign_2(
                                    (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES))
                                        .get(*state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                                            as u64))
                                    .add(LOCAL_LOBBY_PROFILE_NAME),
                                    state.add(PLAYER_STATE_PLAYERNAME),
                                );
                                *((view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES))
                                    .get(
                                        *state.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as u64
                                    ))
                                .add(LOCAL_LOBBY_PROFILE_SCREEN))
                                .cast::<i32>() = *state.add(PLAYER_STATE_SCREEN).cast::<i32>();
                            }
                            {
                                let tmp_113 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_113.create(|dst| {
                                    ffi::set_insert_3(
                                        dst,
                                        present,
                                        state.add(PLAYER_STATE_PLAYER_ID),
                                    );
                                });
                            }
                            ffi::player_state_assign(
                                ffi::unordered_map_at_2(
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_PLAYER_STATES),
                                    state.add(PLAYER_STATE_PLAYER_ID),
                                ),
                                state,
                            );
                        }
                    }
                    ffi::value_iterator_next(begin2_7);
                }
            }
            {
                let it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let it_2 = it_2_storage.create(|dst| {
                    ffi::unordered_map_begin_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                });
                while {
                    let tmp_114 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_detail_different_2(
                        it_2,
                        tmp_114.create(|dst| {
                            ffi::unordered_map_end_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                            );
                        }),
                    )
                } {
                    if !(ffi::set_count_2(present, ffi::node_iterator_get(it_2).add(PAIR_FIRST_3))
                        != 0u64)
                    {
                        {
                            let tmp_115 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_116 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::node_iterator_assign(
                                it_2,
                                tmp_116.create(|dst| {
                                    ffi::unordered_map_erase_4(
                                        dst,
                                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                            .add(ONLINE_SESSION_PLAYER_STATES),
                                        tmp_115.create(|dst| {
                                            copy_bytes(it_2, dst, 8);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        ffi::node_iterator_next(it_2);
                    }
                }
            }
            ffi::input_set_up_for_x_players(
                ffi::input_instance(),
                ffi::online_local_lobby_player_count(this),
                true,
            );
            ffi::online_apply_local_lobby_screens(this);
            // A device can join while the initial handshake is in flight. Submit
            // the next unacknowledged seat after each authoritative roster update.
            {
                let mut acknowledged: u64 = 0i32 as u64;
                {
                    let range2_8: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2_8 = begin2_8_storage.create(|dst| {
                        ffi::unordered_map_begin_2(dst, range2_8);
                    });
                    let end2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2_8 = end2_8_storage.create(|dst| {
                        ffi::unordered_map_end_2(dst, range2_8);
                    });
                    while ffi::std_detail_different_2(begin2_8, end2_8) {
                        {
                            let entry: Ptr = ffi::node_iterator_star(begin2_8);
                            {
                                if !(*entry
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_IS_BOT)
                                    .cast::<bool>())
                                    && ((*entry
                                        .add(PAIR_SECOND_3)
                                        .add(PLAYER_STATE_PEER_ID)
                                        .cast::<u8>()
                                        as i32)
                                        == (ffi::online_local_peer_id(this) as i32))
                                {
                                    acknowledged = acknowledged.wrapping_add(1u64);
                                }
                            }
                        }
                        ffi::node_iterator_next(begin2_8);
                    }
                }
                if (acknowledged > (0i32 as u64))
                    && (acknowledged
                        < view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES)).len())
                {
                    let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let request = request_storage.create(|dst| {
                        ffi::init_value(dst);
                    });
                    {
                        let tmp_117 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(request, c_text(c"action")),
                            tmp_117.create(|dst| {
                                ffi::init_value_2(dst, c_text(c"join"));
                            }),
                        );
                    }
                    {
                        let tmp_118 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(request, c_text(c"local_index")),
                            tmp_118.create(|dst| {
                                ffi::init_value_3(dst, acknowledged as u32);
                            }),
                        );
                    }
                    {
                        let tmp_119 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(request, c_text(c"name")),
                            tmp_119.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    (view::elements::<40>(this.add(ONLINE_LOCAL_LOBBY_PROFILES))
                                        .get(acknowledged))
                                    .add(LOCAL_LOBBY_PROFILE_NAME),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_120 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_submit_lobby_request(
                            this,
                            tmp_120.create(|dst| {
                                anonymous_namespace_encode(dst, request);
                            }),
                        );
                    }
                }
            }
            return;
        }
        if !ffi::online_is_hosting(this) {
            return;
        }
        if ffi::std_equal(action, c_text(c"device")) {
            let mut id: u32 = {
                let tmp_121 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_122 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_122.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_121.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            let player_storage = std::pin::pin!(Storage::<8>::new(None));
            let player = player_storage.create(|dst| {
                ffi::unordered_map_find_2(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id).cast::<u8>(),
                );
            });
            if {
                let tmp_123 = std::pin::pin!(Storage::<8>::new(None));
                (ffi::std_detail_equal_2(
                    player,
                    tmp_123.create(|dst| {
                        ffi::unordered_map_end_2(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                        );
                    }),
                ) || *ffi::node_iterator_get(player)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_IS_BOT)
                    .cast::<bool>())
                    || ((*ffi::node_iterator_get(player)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_PEER_ID)
                        .cast::<u8>() as i32)
                        != (from as i32))
            } {
                return;
            }
            let connected: bool = {
                let tmp_124 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_125 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_bool(tmp_125.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"connected"),
                        tmp_124.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }))
            };
            if (*ffi::node_iterator_get(player)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_CONNECTED)
                .cast::<bool>() as i32)
                != (connected as i32)
            {
                *ffi::node_iterator_get(player)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_CONNECTED)
                    .cast::<bool>() = connected;
                ffi::online_broadcast_lobby(this);
            }
            return;
        }
        let mut actor: u32 = {
            let tmp_126 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_127 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_as_u_int(tmp_127.create(|dst| {
                ffi::value_get(
                    dst,
                    message,
                    c_text(c"actor"),
                    tmp_126.create(|dst| {
                        ffi::init_value_3(dst, 4294967295u32);
                    }),
                );
            }))
        };
        let acting_player_storage = std::pin::pin!(Storage::<8>::new(None));
        let acting_player = acting_player_storage.create(|dst| {
            ffi::unordered_map_find_2(
                dst,
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut actor).cast::<u8>(),
            );
        });
        // A reliable control message may act only for a logical player owned by
        // its sending machine. No role grant or fabricated ID bypasses this gate.
        let valid_actor: bool = {
            let tmp_128 = std::pin::pin!(Storage::<8>::new(None));
            (ffi::std_detail_different_2(
                acting_player,
                tmp_128.create(|dst| {
                    ffi::unordered_map_end_2(
                        dst,
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_PLAYER_STATES),
                    );
                }),
            ) && !(*ffi::node_iterator_get(acting_player)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>()))
                && ((*ffi::node_iterator_get(acting_player)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_PEER_ID)
                    .cast::<u8>() as i32)
                    == (from as i32))
        };
        if ffi::std_equal(action, c_text(c"party")) {
            if valid_actor {
                party::request(this, actor, &*message.cast());
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"profile")) {
            if (((!valid_actor || !(ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id")))))
                || !(ffi::value_is_string(ffi::value_at_2(message, c_text(c"op")))))
                || !(ffi::value_is_string(ffi::value_at_2(message, c_text(c"key")))))
                || !(ffi::value_is_string(ffi::value_at_2(message, c_text(c"value"))))
            {
                return;
            }
            let id_2: u32 = ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id")));
            let assign_guest: bool = {
                let tmp_129 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_130 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (ffi::value_equal(
                    ffi::value_at_2(message, c_text(c"op")),
                    tmp_129.create(|dst| {
                        ffi::init_value_2(dst, c_text(c"select"));
                    }),
                ) && !(view::characters(tmp_130.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"value")));
                }))
                .is_empty()))
                    && ffi::local_profiles_can_assign_guest(id_2, actor)
            };
            if {
                let tmp_131 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_132 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_133 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (!ffi::local_profiles_can_edit(id_2, actor) && !assign_guest)
                    || !(ffi::local_profiles_change(
                        id_2,
                        tmp_131.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"op")));
                        }),
                        tmp_132.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"key")));
                        }),
                        tmp_133.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"value")));
                        }),
                    ))
            } {
                {
                    let peer: Ptr = ffi::online_get_peer_from_id(this, from);
                    if !peer.is_null() {
                        let denied_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let denied = denied_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_134 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(denied, c_text(c"action")),
                                tmp_134.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c"profile_declined"));
                                }),
                            );
                        }
                        {
                            let tmp_135 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(denied, c_text(c"id")),
                                tmp_135.create(|dst| {
                                    ffi::init_value_3(dst, id_2);
                                }),
                            );
                        }
                        {
                            let tmp_136 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_send_to(
                                this,
                                *peer.add(PEER_CONN_ID).cast::<u8>(),
                                tmp_136.create(|dst| {
                                    anonymous_namespace_encode(dst, denied);
                                }),
                            );
                        }
                    }
                }
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"open_slot")) {
            if valid_actor {
                ffi::online_open_lobby_slot(this, actor);
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"latecomers")) {
            if valid_actor && ffi::value_is_bool(ffi::value_at_2(message, c_text(c"allow"))) {
                ffi::online_set_lobby_allow_latecomers(
                    this,
                    ffi::value_as_bool(ffi::value_at_2(message, c_text(c"allow"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"slot_admission")) {
            if valid_actor && ffi::value_is_bool(ffi::value_at_2(message, c_text(c"automatic"))) {
                ffi::online_set_lobby_auto_admission(
                    this,
                    ffi::value_as_bool(ffi::value_at_2(message, c_text(c"automatic"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"slot_kind")) {
            if (valid_actor && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id"))))
                && ffi::value_is_bool(ffi::value_at_2(message, c_text(c"player")))
            {
                ffi::online_set_lobby_slot_player(
                    this,
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id"))),
                    ffi::value_as_bool(ffi::value_at_2(message, c_text(c"player"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"ai_style")) {
            if (valid_actor && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id"))))
                && ffi::value_is_int(ffi::value_at_2(message, c_text(c"choice")))
            {
                ffi::online_set_lobby_ai_style(
                    this,
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id"))),
                    ffi::value_as_int(ffi::value_at_2(message, c_text(c"choice"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"bot_difficulty")) {
            if (valid_actor && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id"))))
                && ffi::value_is_int(ffi::value_at_2(message, c_text(c"choice")))
            {
                ffi::online_set_lobby_bot_difficulty(
                    this,
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id"))),
                    ffi::value_as_int(ffi::value_at_2(message, c_text(c"choice"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"slot_swap")) {
            if (valid_actor && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"first"))))
                && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"second")))
            {
                ffi::online_swap_lobby_slots(
                    this,
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"first"))),
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"second"))),
                    actor,
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"progress_handicap")) {
            if (valid_actor && ffi::value_is_u_int(ffi::value_at_2(message, c_text(c"id"))))
                && ffi::value_is_bool(ffi::value_at_2(message, c_text(c"enabled")))
            {
                ffi::friendly_progression_set_handicap(
                    actor,
                    ffi::value_as_u_int(ffi::value_at_2(message, c_text(c"id"))),
                    ffi::value_as_bool(ffi::value_at_2(message, c_text(c"enabled"))),
                );
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"progress_hit"))
            || ffi::std_equal(action, c_text(c"progress_recover"))
        {
            ffi::friendly_progression_receive_event(from, message);
            return;
        }
        if ffi::std_equal(action, c_text(c"progress_action")) {
            if valid_actor {
                ffi::friendly_progression_receive_action(actor, message);
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"match_setting")) {
            if (valid_actor && ffi::value_is_string(ffi::value_at_2(message, c_text(c"key"))))
                && ffi::value_is_string(ffi::value_at_2(message, c_text(c"value")))
            {
                {
                    let tmp_137 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_138 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_set_campaign_match_setting(
                        this,
                        tmp_137.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"key")));
                        }),
                        tmp_138.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(message, c_text(c"value")));
                        }),
                        actor,
                    );
                }
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"pause")) || ffi::std_equal(action, c_text(c"menu_pause"))
        {
            let mut id_3: u32 = {
                let tmp_139 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_140 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_140.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_139.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            let player_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let player_2 = player_2_storage.create(|dst| {
                ffi::unordered_map_find_2(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id_3).cast::<u8>(),
                );
            });
            if {
                let tmp_141 = std::pin::pin!(Storage::<8>::new(None));
                ((ffi::std_detail_equal_2(
                    player_2,
                    tmp_141.create(|dst| {
                        ffi::unordered_map_end_2(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                        );
                    }),
                ) || *ffi::node_iterator_get(player_2)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_IS_BOT)
                    .cast::<bool>())
                    || ((*ffi::node_iterator_get(player_2)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_PEER_ID)
                        .cast::<u8>() as i32)
                        != (from as i32)))
                    || (!(*this.add(ONLINE_LOBBY_ALLOW_ALL_PAUSE).cast::<bool>())
                        && !ffi::online_is_lobby_host(this, id_3))
            } {
                return;
            }
            let pause: bool = {
                let tmp_142 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_143 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_bool(tmp_143.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"paused"),
                        tmp_142.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }))
            };
            if ffi::std_equal(action, c_text(c"menu_pause")) {
                if *this.add(ONLINE_LOBBY_WAITING).cast::<bool>()
                    || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>())
                {
                    return;
                }
                if pause {
                    // A menu may join another shortcut pause. Explicit freezes
                    // belong to the host and survive the closing of every menu.
                    if !(*this.add(ONLINE_TIME_FROZEN).cast::<bool>())
                        || !(ffi::set_empty(this.add(ONLINE_MENU_PAUSERS)))
                    {
                        if !(*this.add(ONLINE_TIME_FROZEN).cast::<bool>()) {
                            ffi::online_set_time_frozen(this, true);
                        }
                        {
                            let tmp_144 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_144.create(|dst| {
                                ffi::set_insert_3(
                                    dst,
                                    this.add(ONLINE_MENU_PAUSERS),
                                    (&raw mut id_3).cast::<u8>(),
                                );
                            });
                        }
                    }
                } else {
                    ffi::online_release_menu_pause(this, id_3);
                }
            } else {
                ffi::online_set_time_frozen(this, pause);
            }
            ffi::online_broadcast_lobby(this);
            return;
        }
        if ffi::std_equal(action, c_text(c"team"))
            || ffi::std_equal(action, c_text(c"respawn_team"))
        {
            let mut id_4: u32 = {
                let tmp_145 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_146 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_146.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_145.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            let team_2: i32 = {
                let tmp_147 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_148 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_int(tmp_148.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"team"),
                        tmp_147.create(|dst| {
                            ffi::init_value_5(dst, 0i32);
                        }),
                    );
                }))
            };
            if ((!valid_actor || !ffi::online_can_set_lobby_team(this, id_4, actor))
                || (team_2 < 1i32))
                || (team_2
                    > ffi::anonymous_namespace_team_choice_limit(this.add(ONLINE_LOBBY_SLOTS)))
            {
                return;
            }
            let slot_2: Ptr =
                ffi::map_at_6(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id_4).cast::<u8>());
            let seat_storage = std::pin::pin!(Storage::<8>::new(None));
            let seat = seat_storage.create(|dst| {
                ffi::unordered_map_find_2(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id_4).cast::<u8>(),
                );
            });
            if {
                let tmp_149 = std::pin::pin!(Storage::<8>::new(None));
                (ffi::std_equal(action, c_text(c"respawn_team"))
                    && !ffi::online_lobby_waiting(this))
                    && ffi::std_detail_different_2(
                        seat,
                        tmp_149.create(|dst| {
                            ffi::unordered_map_end_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                            );
                        }),
                    )
            } {
                if ffi::online_is_free_for_all(this) {
                    return;
                }
                let body: Ptr = ffi::anonymous_namespace_team_body(
                    ffi::engine_get_scene_graph(ffi::engine_instance()),
                    *ffi::node_iterator_get(seat)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_OBJECT_ID)
                        .cast::<i32>(),
                );
                if {
                    let tmp_150 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    !body.is_null()
                        && ffi::movement_object_as_has_var(
                            body,
                            tmp_150.create(|dst| {
                                ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                            }),
                        )
                } {
                    let mut current: i32 = ffi::online_assigned_mode_team(
                        this,
                        *ffi::node_iterator_get(seat)
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>(),
                    );
                    if !(current != 0i32) {
                        current = if ffi::online_uses_lobby_teams(this) {
                            *ffi::node_iterator_get(seat)
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_TEAM)
                                .cast::<i32>()
                        } else {
                            1i32
                        };
                    }
                    if *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() != 0i32 {
                        *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() =
                            if team_2 == current { 0i32 } else { team_2 };
                        ffi::online_broadcast_lobby(this);
                        return;
                    }
                    if team_2 == current {
                        return;
                    }
                    *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = team_2;
                    *slot_2.add(LOBBY_SLOT_SWITCHING_BODY).cast::<i32>() =
                        *ffi::node_iterator_get(seat)
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>();
                    {
                        let tmp_151 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        *slot_2.add(LOBBY_SLOT_OBSERVED_DOWN).cast::<bool>() =
                            ffi::movement_object_as_get_int_var(
                                body,
                                tmp_151.create(|dst| {
                                    ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                                }),
                            ) != 0i32;
                    }
                    if (*ffi::node_iterator_get(seat)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_PEER_ID)
                        .cast::<u8>() as i32)
                        == (ffi::online_local_peer_id(this) as i32)
                    {
                        ffi::anonymous_namespace_end_team_life(body);
                        {
                            let tmp_152 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *slot_2.add(LOBBY_SLOT_OBSERVED_DOWN).cast::<bool>() =
                                ffi::movement_object_as_get_int_var(
                                    body,
                                    tmp_152.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c"knocked_out"));
                                    }),
                                ) != 0i32;
                        }
                    } else {
                        let owner: Ptr = ffi::online_get_peer_from_id(
                            this,
                            *ffi::node_iterator_get(seat)
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_PEER_ID)
                                .cast::<u8>(),
                        );
                        if !owner.is_null() {
                            let death_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let death = death_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_153 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(death, c_text(c"action")),
                                    tmp_153.create(|dst| {
                                        ffi::init_value_2(dst, c_text(c"team_death"));
                                    }),
                                );
                            }
                            {
                                let tmp_154 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(death, c_text(c"id")),
                                    tmp_154.create(|dst| {
                                        ffi::init_value_3(dst, id_4);
                                    }),
                                );
                            }
                            {
                                let tmp_155 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(death, c_text(c"avatar")),
                                    tmp_155.create(|dst| {
                                        ffi::init_value_5(
                                            dst,
                                            ffi::online_get_original_id(
                                                this,
                                                *ffi::node_iterator_get(seat)
                                                    .add(PAIR_SECOND_3)
                                                    .add(PLAYER_STATE_OBJECT_ID)
                                                    .cast::<i32>(),
                                            ),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_156 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_send_to(
                                    this,
                                    *owner.add(PEER_CONN_ID).cast::<u8>(),
                                    tmp_156.create(|dst| {
                                        anonymous_namespace_encode(dst, death);
                                    }),
                                );
                            }
                        }
                    }
                    ffi::online_broadcast_lobby(this);
                    return;
                }
            }
            if {
                let tmp_157 = std::pin::pin!(Storage::<8>::new(None));
                (ffi::std_equal(action, c_text(c"respawn_team"))
                    || ffi::std_detail_equal_2(
                        seat,
                        tmp_157.create(|dst| {
                            ffi::unordered_map_end_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                            );
                        }),
                    ))
                    || ffi::online_is_competitive(this)
            } {
                *slot_2.add(LOBBY_SLOT_TEAM_RESERVED).cast::<bool>() = true;
            }
            *slot_2.add(LOBBY_SLOT_NEXT_TEAM).cast::<i32>() = 0i32;
            *slot_2.add(LOBBY_SLOT_TEAM).cast::<i32>() = team_2;
            if ffi::unordered_map_count(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut id_4).cast::<u8>(),
            ) != 0u64
            {
                *((ffi::unordered_map_at_3(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id_4).cast::<u8>(),
                ))
                .add(PLAYER_STATE_TEAM))
                .cast::<i32>() = team_2;
                ffi::online_apply_manual_team(this, id_4);
            }
            ffi::online_broadcast_lobby(this);
            return;
        }
        if ffi::std_equal(action, c_text(c"screen")) {
            let mut id_5: u32 = {
                let tmp_158 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_159 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_159.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_158.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            let found_storage = std::pin::pin!(Storage::<8>::new(None));
            let found = found_storage.create(|dst| {
                ffi::unordered_map_find_2(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id_5).cast::<u8>(),
                );
            });
            if {
                let tmp_160 = std::pin::pin!(Storage::<8>::new(None));
                (((!valid_actor || !ffi::online_is_lobby_leader(this, actor))
                    || ffi::std_detail_equal_2(
                        found,
                        tmp_160.create(|dst| {
                            ffi::unordered_map_end_2(
                                dst,
                                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                    .add(ONLINE_SESSION_PLAYER_STATES),
                            );
                        }),
                    ))
                    || *ffi::node_iterator_get(found)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_IS_BOT)
                        .cast::<bool>())
                    || ((*ffi::node_iterator_get(found)
                        .add(PAIR_SECOND_3)
                        .add(PLAYER_STATE_PEER_ID)
                        .cast::<u8>() as i32)
                        != (from as i32))
            } {
                return;
            }
            let screen: i32 = {
                let tmp_161 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_162 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_int(tmp_162.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"screen"),
                        tmp_161.create(|dst| {
                            ffi::init_value_5(dst, 0i32);
                        }),
                    );
                }))
            };
            let mut other: u32 = 0u32;
            let mut old: i32 = 0i32;
            if {
                let tmp_163 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_roster_snapshot)));
                let tmp_164 = std::pin::pin!(Storage::<16>::new(None));
                !(ffi::anonymous_namespace_lich_lobby_screen(
                    tmp_164.create(|dst| {
                        ffi::init_lobby_span_2(
                            dst,
                            (tmp_163.create(|dst| {
                                ffi::init_roster_snapshot_2(
                                    dst,
                                    *this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>(),
                                );
                            }))
                            .add(ROSTER_SNAPSHOT_PLAYERS),
                        );
                    }),
                    id_5,
                    from,
                    screen,
                    (&raw mut other).cast::<u8>(),
                    (&raw mut old).cast::<u8>(),
                ) != 0i32)
            } {
                return;
            }
            if other != 4294967295u32 {
                *((ffi::unordered_map_at_3(
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut other).cast::<u8>(),
                ))
                .add(PLAYER_STATE_SCREEN))
                .cast::<i32>() = old;
            }
            *ffi::node_iterator_get(found)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_SCREEN)
                .cast::<i32>() = screen;
            if (from as i32) == (ffi::online_local_peer_id(this) as i32) {
                ffi::online_apply_local_lobby_screens(this);
            }
            ffi::online_broadcast_lobby(this);
            return;
        }
        if ffi::std_equal(action, c_text(c"host_controls_teams")) {
            if valid_actor {
                {
                    let tmp_165 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_166 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::online_set_lobby_host_controls_teams(
                        this,
                        ffi::value_as_bool(tmp_166.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"value"),
                                tmp_165.create(|dst| {
                                    ffi::init_value_4(dst, true);
                                }),
                            );
                        })),
                        actor,
                    );
                }
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"end_game")) {
            if valid_actor {
                ffi::online_end_lobby_game(this, actor);
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"name")) {
            let mut id_6: u32 = {
                let tmp_167 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_168 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_168.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_167.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            let found_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let found_2 = found_2_storage.create(|dst| {
                ffi::unordered_map_find_2(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut id_6).cast::<u8>(),
                );
            });
            let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let name = {
                let tmp_169 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_170 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                name_storage.create(|dst| {
                    ffi::value_as_string(
                        dst,
                        tmp_170.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"name"),
                                tmp_169.create(|dst| {
                                    ffi::init_value_2(dst, c_text(c""));
                                }),
                            );
                        }),
                    );
                })
            };
            if (!valid_actor || !ffi::online_can_rename_lobby_player(this, id_6, actor))
                || !ffi::online_utility_is_valid_player_name(name)
            {
                return;
            }
            if {
                let tmp_171 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_equal_2(
                    found_2,
                    tmp_171.create(|dst| {
                        ffi::unordered_map_end_2(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                        );
                    }),
                )
            } {
                ffi::basic_string_assign_2(
                    (ffi::map_at_6(this.add(ONLINE_LOBBY_SLOTS), (&raw mut id_6).cast::<u8>()))
                        .add(LOBBY_SLOT_NAME),
                    name,
                );
                ffi::online_broadcast_lobby(this);
                return;
            }
            ffi::basic_string_assign_2(
                ffi::node_iterator_get(found_2)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_PLAYERNAME),
                name,
            );
            if !(*ffi::node_iterator_get(found_2)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>())
            {
                ffi::local_profiles_set_guest_name(id_6, name);
            }
            if *ffi::node_iterator_get(found_2)
                .add(PAIR_SECOND_3)
                .add(PLAYER_STATE_IS_BOT)
                .cast::<bool>()
                && (*ffi::node_iterator_get(found_2)
                    .add(PAIR_SECOND_3)
                    .add(PLAYER_STATE_OBJECT_ID)
                    .cast::<i32>()
                    != 1i32.wrapping_neg())
            {
                let graph_2: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                let object_2: Ptr = if !graph_2.is_null() {
                    ffi::scene_graph_get_object_from_id(
                        graph_2,
                        *ffi::node_iterator_get(found_2)
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>(),
                    )
                } else {
                    NULL
                };
                if !object_2.is_null() {
                    {
                        let tmp_172 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::script_params_as_set_string(
                            ffi::object_get_script_params(object_2),
                            tmp_172.create(|dst| {
                                ffi::init_basic_string_4(dst, c_text(c"Bot Name"));
                            }),
                            name,
                        );
                    }
                    if (ffi::object_get_type(object_2) as i32) == (MOVEMENT_OBJECT as i32) {
                        ffi::movement_object_update_script_params(object_2);
                    }
                }
            }
            ffi::online_broadcast_lobby(this);
            return;
        }
        if ffi::std_equal(action, c_text(c"join")) {
            let mut admitted: bool = false;
            let owned_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let owned = owned_storage.create(|dst| {
                ffi::init_vector_7(dst);
            });
            {
                let range2_9: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_9 = begin2_9_storage.create(|dst| {
                    ffi::unordered_map_begin_2(dst, range2_9);
                });
                let end2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_9 = end2_9_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2_9);
                });
                while ffi::std_detail_different_2(begin2_9, end2_9) {
                    {
                        let seat_2: Ptr = ffi::node_iterator_star(begin2_9);
                        {
                            if !(*seat_2
                                .add(PAIR_SECOND_3)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>())
                                && ((*seat_2
                                    .add(PAIR_SECOND_3)
                                    .add(PLAYER_STATE_PEER_ID)
                                    .cast::<u8>() as i32)
                                    == (from as i32))
                            {
                                admitted = true;
                                ffi::vector_push_back_9(owned, seat_2.add(PAIR_SECOND_3));
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_9);
                }
            }
            if !admitted {
                return;
            }
            let index_3: u32 = {
                let tmp_173 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_174 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_174.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"local_index"),
                        tmp_173.create(|dst| {
                            ffi::init_value_5(dst, 0i32);
                        }),
                    );
                }))
            };
            if (index_3 as u64) != view::elements::<72>(owned).len() {
                return;
            }
            {
                let tmp_175 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_176 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_177 = std::pin::pin!(Storage::<1>::new(None));
                ffi::std_sort_4(
                    tmp_175.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(owned).first);
                    }),
                    tmp_176.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(owned).last);
                    }),
                    tmp_177.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                );
            }
            let names_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let names = names_storage.create(|dst| {
                ffi::init_vector_3(dst);
            });
            {
                let range2_10: Ptr = owned;
                let begin2_10_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_10 = begin2_10_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_10).first);
                });
                let end2_10_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_10 = end2_10_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_10).last);
                });
                while view::cursor(begin2_10) != view::cursor(end2_10) {
                    {
                        let seat_3: Ptr = view::cursor(begin2_10);
                        {
                            ffi::vector_push_back_4(names, seat_3.add(PLAYER_STATE_PLAYERNAME));
                        }
                    }
                    view::advance_cursor(begin2_10, 72);
                }
            }
            {
                let tmp_178 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_179 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_180 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_181 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_5(
                    names,
                    tmp_181.create(|dst| {
                        anonymous_namespace_name_or_default(
                            dst,
                            tmp_180.create(|dst| {
                                ffi::value_as_string(
                                    dst,
                                    tmp_179.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            message,
                                            c_text(c"name"),
                                            tmp_178.create(|dst| {
                                                ffi::init_value_2(dst, c_text(c""));
                                            }),
                                        );
                                    }),
                                );
                            }),
                            index_3,
                        );
                    }),
                );
            }
            if !ffi::online_establish_peer_players(this, from, names) {
                let denied_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let denied_2 = denied_2_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                {
                    let tmp_182 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(denied_2, c_text(c"action")),
                        tmp_182.create(|dst| {
                            ffi::init_value_2(dst, c_text(c"join_denied"));
                        }),
                    );
                }
                {
                    let tmp_183 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(denied_2, c_text(c"local_index")),
                        tmp_183.create(|dst| {
                            ffi::init_value_3(dst, index_3);
                        }),
                    );
                }
                let peer_2: Ptr = ffi::online_get_peer_from_id(this, from);
                if !peer_2.is_null() {
                    {
                        let tmp_184 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_send_to(
                            this,
                            *peer_2.add(PEER_CONN_ID).cast::<u8>(),
                            tmp_184.create(|dst| {
                                anonymous_namespace_encode(dst, denied_2);
                            }),
                        );
                    }
                }
                return;
            }
            if !(*this.add(ONLINE_LOADING).cast::<bool>())
                && (((from as i32) == (ffi::online_local_peer_id(this) as i32))
                    || ffi::client_connection_manager_is_client_loaded(
                        (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                            .add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                        from,
                    ))
            {
                ffi::online_assign_peer_avatars(this, from);
            }
            ffi::online_broadcast_lobby(this);
            return;
        }
        if ffi::std_equal(action, c_text(c"remove")) {
            let id_7: u32 = {
                let tmp_185 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_186 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_186.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_185.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            if valid_actor {
                ffi::online_remove_lobby_player(this, id_7, actor);
            }
            return;
        }
        if !(*this.add(ONLINE_LOBBY_WAITING).cast::<bool>()) {
            return;
        }
        if ffi::std_equal(action, c_text(c"mode_setting")) {
            if (valid_actor && ffi::value_is_int(ffi::value_at_2(message, c_text(c"value"))))
                && ffi::value_is_string(ffi::value_at_2(message, c_text(c"key")))
            {
                {
                    let tmp_187 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_188 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_189 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_set_mode_setting(
                        this,
                        tmp_189.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                tmp_188.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        message,
                                        c_text(c"key"),
                                        tmp_187.create(|dst| {
                                            ffi::init_value_2(dst, c_text(c""));
                                        }),
                                    );
                                }),
                            );
                        }),
                        ffi::value_as_int(ffi::value_at_2(message, c_text(c"value"))),
                        actor,
                    );
                }
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"promote_host")) {
            let mut target: u32 = {
                let tmp_190 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_191 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_191.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_190.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            if !valid_actor || !ffi::online_can_promote_lobby_host(this, target, actor) {
                return;
            }
            if (*((ffi::unordered_map_at_3(
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES),
                (&raw mut target).cast::<u8>(),
            ))
            .add(PLAYER_STATE_PEER_ID))
            .cast::<u8>() as i32)
                != (ffi::online_local_peer_id(this) as i32)
            {
                ffi::online_begin_lobby_host_migration(this, target, actor);
            } else {
                *this
                    .add(ONLINE_LOBBY_AUTHORITY)
                    .add(STATE_HOST)
                    .cast::<u32>() = target;
                ffi::online_broadcast_lobby(this);
            }
            return;
        }
        if ffi::std_equal(action, c_text(c"promote_leader")) {
            let target_2: u32 = {
                let tmp_192 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let tmp_193 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_as_u_int(tmp_193.create(|dst| {
                    ffi::value_get(
                        dst,
                        message,
                        c_text(c"id"),
                        tmp_192.create(|dst| {
                            ffi::init_value_3(dst, 1i32.wrapping_neg() as u32);
                        }),
                    );
                }))
            };
            if !valid_actor || !ffi::online_can_promote_lobby_leader(this, target_2, actor) {
                return;
            }
            *(ffi::map_at_9(
                this.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS),
                (&raw mut from).cast::<u8>(),
            ))
            .cast::<u32>() = target_2;
            ffi::online_broadcast_lobby(this);
            return;
        }
        if (((ffi::std_equal(action, c_text(c"selection"))
            || ffi::std_equal(action, c_text(c"allow_pause")))
            || ffi::std_equal(action, c_text(c"honour_mode")))
            || ffi::std_equal(action, c_text(c"force_teams")))
            || ffi::std_equal(action, c_text(c"start"))
        {
            if !valid_actor || !ffi::online_is_lobby_host(this, actor) {
                return;
            }
            if ffi::std_equal(action, c_text(c"selection")) {
                {
                    let tmp_194 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_195 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_196 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_197 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_198 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_199 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_200 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_201 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_202 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_203 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let tmp_204 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::online_set_lobby_selection(
                        this,
                        tmp_196.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                tmp_195.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        message,
                                        c_text(c"mode"),
                                        tmp_194.create(|dst| {
                                            ffi::init_value_2(dst, c_text(c""));
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_199.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                tmp_198.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        message,
                                        c_text(c"campaign"),
                                        tmp_197.create(|dst| {
                                            ffi::init_value_2(dst, c_text(c""));
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_202.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                tmp_201.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        message,
                                        c_text(c"map"),
                                        tmp_200.create(|dst| {
                                            ffi::init_value_2(dst, c_text(c""));
                                        }),
                                    );
                                }),
                            );
                        }),
                        ffi::value_as_bool(tmp_204.create(|dst| {
                            ffi::value_get(
                                dst,
                                message,
                                c_text(c"build"),
                                tmp_203.create(|dst| {
                                    ffi::init_value_4(dst, false);
                                }),
                            );
                        })),
                        actor,
                        ffi::read_layout(message) as i32,
                    );
                }
            } else {
                if ffi::std_equal(action, c_text(c"allow_pause")) {
                    {
                        let tmp_205 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let tmp_206 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::online_set_lobby_allow_all_pause(
                            this,
                            ffi::value_as_bool(tmp_206.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    message,
                                    c_text(c"value"),
                                    tmp_205.create(|dst| {
                                        ffi::init_value_4(dst, false);
                                    }),
                                );
                            })),
                            actor,
                        );
                    }
                } else {
                    if ffi::std_equal(action, c_text(c"honour_mode")) {
                        {
                            let tmp_207 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_208 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::online_set_lobby_honour_mode(
                                this,
                                ffi::value_as_bool(tmp_208.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        message,
                                        c_text(c"value"),
                                        tmp_207.create(|dst| {
                                            ffi::init_value_4(dst, false);
                                        }),
                                    );
                                })),
                                actor,
                            );
                        }
                    } else {
                        if ffi::std_equal(action, c_text(c"force_teams")) {
                            {
                                let tmp_209 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_210 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::online_set_lobby_force_teams(
                                    this,
                                    ffi::value_as_bool(tmp_210.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            message,
                                            c_text(c"value"),
                                            tmp_209.create(|dst| {
                                                ffi::init_value_4(dst, false);
                                            }),
                                        );
                                    })),
                                    actor,
                                );
                            }
                        } else {
                            {
                                let tmp_211 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_212 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::online_start_lobby_game(
                                    this,
                                    tmp_211.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c""));
                                    }),
                                    tmp_212.create(|dst| {
                                        ffi::init_basic_string_4(dst, c_text(c""));
                                    }),
                                    false,
                                    actor,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn online_receive_lobby_control_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        {
            *a.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
                < *b.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>()
        }
    }
}

// A mode can convert a fighter without editing their original lobby seat.
// Preserve signed assignments, including the negative team reservation sentinel.
// Never copy routing, controllers, peer handles or input queues on rollback.
pub(crate) unsafe fn mode_teams(
    restore: Option<&std::collections::BTreeMap<i32, i32>>,
) -> std::collections::BTreeMap<i32, i32> {
    unsafe {
        let map = super::online::checkpoint_session().add(ONLINE_MODE_TEAMS);
        let mut result = std::collections::BTreeMap::new();
        if let Some(wanted) = restore {
            ffi::unordered_map_clear(map);
            for (&id, &team) in wanted {
                let slot = std::pin::pin!(Storage::<4>::new(None));
                ffi::unordered_map_at_4(map, slot.put(id))
                    .cast::<i32>()
                    .write(team);
            }
        } else {
            let first = std::pin::pin!(Storage::<8>::new(None));
            let last = std::pin::pin!(Storage::<8>::new(None));
            let iter = first.create(|dst| ffi::unordered_map_begin_3(dst, map));
            let end = last.create(|dst| ffi::unordered_map_end_3(dst, map));
            while ffi::std_detail_different_3(iter, end) {
                let pair = ffi::node_const_iterator_star_2(iter);
                result.insert(
                    pair.add(PAIR_FIRST_4).cast::<i32>().read(),
                    pair.add(PAIR_SECOND_5).cast::<i32>().read(),
                );
                ffi::node_const_iterator_next_2(iter);
            }
        }
        result
    }
}

// Single-player setup uses the same lobby rules before and after boot.
pub(crate) unsafe fn honour_mode(online: Ptr) -> bool {
    unsafe {
        (super::online::online_is_active(online)
            || online.add(ONLINE_SINGLE_PLAYER_SETUP).cast::<bool>().read()
            || online.add(ONLINE_SINGLE_PLAYER_RUN).cast::<bool>().read())
            && online.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>().read()
    }
}

// Script API identifiers are logical player IDs with zero reserved for
// the current host, including after migration. Each connected peer can
// drive several players. Its public sender is the current local leader.
pub(crate) unsafe fn api_player(online: Ptr, id: u32) -> i32 {
    unsafe {
        if id
            == online
                .add(ONLINE_LOBBY_AUTHORITY)
                .add(STATE_HOST)
                .cast::<u32>()
                .read()
        {
            0
        } else {
            id as i32
        }
    }
}

pub(crate) unsafe fn api_peer(online: Ptr, mut peer: u8) -> i32 {
    unsafe {
        let leaders = online.add(ONLINE_LOBBY_AUTHORITY).add(STATE_LEADERS);
        let mut row = NULL;
        let mut end = NULL;
        let it = (&raw mut row).cast();
        view::tree::lookup::find_byte(it, leaders, &raw mut peer);
        view::tree::end((&raw mut end).cast(), leaders);
        if row == end {
            -1
        } else {
            let id = view::tree::value(it).add(PAIR_SECOND).cast::<u32>().read();
            api_player(online, id)
        }
    }
}

// Parse the entire wire value in the classic locale, including leading
// and trailing whitespace. A prefix, infinity or NaN cannot change settings.
fn lobby_number(raw: &[u8], difficulty: bool) -> Option<f32> {
    lobby_range(raw, if difficulty { 0.0..=1.0 } else { 0.1..=2.0 })
}
fn lobby_range(raw: &[u8], range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    let text = std::str::from_utf8(raw)
        .ok()?
        .trim_matches(|c: char| matches!(c, ' ' | '\t'..='\r'));
    let value = text.parse::<f32>().ok()?;
    range.contains(&value).then_some(value)
}

#[cfg(test)]
mod number_tests {
    use super::lobby_number;
    #[test]
    fn complete_ascii_decimal_and_setting_limits() {
        for (text, difficulty, want) in [
            ("\t.375 \r\n", true, Some(0.375)),
            ("+1.00e0", true, Some(1.0)),
            ("2", true, None),
            ("2", false, Some(2.0)),
            ("0", true, Some(0.0)),
            ("0", false, None),
            ("1e-1", false, Some(0.1)),
            ("1.2.3", false, None),
            ("1 0", true, None),
            ("\u{a0}1", true, None),
            ("1\0", true, None),
            ("-inf", false, None),
            ("NaN", true, None),
            ("+0x1", true, None),
            ("", true, None),
            ("1.e2", false, None),
            ("\u{b}1.\u{c}", true, Some(1.0)),
        ] {
            assert_eq!(lobby_number(text.as_bytes(), difficulty), want, "{text:?}");
        }
        assert_eq!(lobby_number(b"0.3\xFF", true), None);
    }
}
