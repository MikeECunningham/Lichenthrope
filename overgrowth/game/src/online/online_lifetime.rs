//! The process-wide Online instance. Construct its locks, queue sentinels
//! and inline strings in the final allocation. Only the socket session
//! is replaced on reconnect. All transport workers join before teardown.
use super::{MODE, initialize_online_online};
use crate::{
    OnceValue, Ptr, c_text,
    network::lobby as net,
    online::{edit_sync, message::ownership, stream_values},
    text,
    view::{
        nodes::{Byte, Field, Int, KeyDepth, Ordered, Pair, Plain, Point, Text, Word, elements},
        owners,
        records::{self, online},
        shared, sync,
    },
};

const BYTES: usize = 7072;
pub(crate) unsafe fn instance() -> Ptr {
    if super::screening::isolated() {
        static FILM: OnceValue<BYTES> = OnceValue::new(Some(release));
        return unsafe { FILM.get(|p| initialize(p)) };
    }
    unsafe { lobby() }
}

pub(super) unsafe fn lobby() -> Ptr {
    static ONLINE: OnceValue<BYTES> = OnceValue::new(Some(release));
    unsafe { ONLINE.get(|p| initialize(p)) }
}
use super::ONLINE_CAMPAIGN_ID;
use super::ONLINE_CLOSE_QUEUE_LOCK;
use super::ONLINE_COMPRESSED_SERIALIZATION_BUFFER;
use super::ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH;
use super::ONLINE_HANDED_BACK_MS;
use super::ONLINE_LEVEL_NAME;
use super::ONLINE_LISTEN_SOCKETS;
use super::ONLINE_NET;
use super::ONLINE_NO_DATA_INTERPSTEP_OVERRIDE;
use super::ONLINE_OWNER_OVERRIDES;
use super::ONLINE_PRELOADED_LEVEL;
use super::ONLINE_STATES;
use super::ONLINE_STREAM_LATEST;
use super::ONLINE_STREAM_OWNED;
use super::ONLINE_STREAM_SENT;
use super::ONLINE_TO_COMMON_ID;
use super::ONLINE_TO_OBJECT_ID;
use super::ONLINE_TRACK_SAMPLES;
const ONLINE_CLIENT_KEY_DOWN_MAP_STATE: usize = 4168;
use super::ONLINE_AUTO_BUILDERS;
use super::ONLINE_AUTOSAVED_MS;
use super::ONLINE_BUILDERS;
use super::ONLINE_CHAT_LOG;
use super::ONLINE_CLAIMS;
use super::ONLINE_CLIENT_PLAYER_KEY_STATES;
use super::ONLINE_EDIT_CAUGHT_UP;
use super::ONLINE_EDIT_CHAT;
use super::ONLINE_EDIT_SYNC;
use super::ONLINE_EDIT_TALLIES;
use super::ONLINE_GUEST_AUTOSAVED_AGO;
use super::ONLINE_GUEST_SAVED_AGO;
use super::ONLINE_INCOMING_LEVEL;
use super::ONLINE_INCOMING_PARTS;
use super::ONLINE_ITEM_STREAM_SENT;
use super::ONLINE_LAST_BUILD_STATE_MS;
use super::ONLINE_LAST_HINT_MS;
use super::ONLINE_LAST_PRESENCE_MS;
use super::ONLINE_LAST_ROLE_MESSAGE_MS;
use super::ONLINE_LAST_SAVE_REQUEST_MS;
use super::ONLINE_LEVEL_FILE_BROADCAST;
use super::ONLINE_LEVEL_FILE_BROADCAST_TO;
use super::ONLINE_MENU_PAUSERS;
use super::ONLINE_PENDING_DROP_ORDERS;
use super::ONLINE_PENDING_HIT_REQUESTS;
use super::ONLINE_PENDING_ITEM_LAUNCHES;
use super::ONLINE_PENDING_UNSTICKS;
use super::ONLINE_PRESENCE;
use super::ONLINE_REBASELINE_AT_MS;
use super::ONLINE_RECEIVED_LEVELS;
use super::ONLINE_SAVE_REQUEST_FROM;
use super::ONLINE_SAVED_MS;
use super::ONLINE_SCRIPT_API_DELIVERIES;
use super::ONLINE_SCRIPT_API_OUTGOING;
use super::ONLINE_SCRIPT_API_PLAYERS;
use super::ONLINE_SCRIPT_API_RATE;
const ONLINE_CAMPAIGN_DIFFICULTY_STATE: usize = 5800;
const ONLINE_MODE_CHALLENGE_STATE: usize = 5816;
const ONLINE_MODE_SETTINGS: usize = 5832;
const ONLINE_LOBBY_VARIANTS: usize = 5880;
use super::ONLINE_PROGRESSION_EQUIPMENT;
const ONLINE_DIFFICULTY_HUD_STATE: usize = 5944;
use super::ONLINE_COOP_RESTART_AVATAR;
const ONLINE_COOP_REGROUP_ANCHOR: usize = 5968;
const ONLINE_COOP_REGROUP_WAITING: usize = 5976;
use super::ONLINE_COOP_CUTSCENE_PLAYERS;
use super::ONLINE_COOP_HIDDEN;
use super::ONLINE_COOP_LOST_SINCE_MS;
use super::ONLINE_LAST_SAFE_GROUND;
use super::ONLINE_LAST_SAFE_GROUND_MS;
use super::ONLINE_SPECTATE_DISTANCE;
use super::ONLINE_SPECTATE_NAME;
use super::ONLINE_SPECTATE_TARGET;
const ONLINE_DIRECT_LOOKUP: usize = 6256;
use super::ONLINE_DIRECT_ADDRESS;
const ONLINE_DIRECT_CANDIDATES: usize = 6304;
use super::ONLINE_COOP_ALL_DOWN_MS;
use super::ONLINE_COOP_CAMPAIGN_FOR;
use super::ONLINE_HELD_HITS;
use super::ONLINE_LAST_SAFE_LEVEL;
use super::ONLINE_OWN_CHARACTER_APPLIED;
use super::ONLINE_PENDING_AVATAR_CHARACTERS;
use super::ONLINE_PENDING_REVIVES;
const ONLINE_CAMPAIGN_FACTION_STATE: usize = 6536;
use super::ONLINE_CAMPAIGN_MAIN_PLAYER_ID;
use super::ONLINE_LOBBY_AI_STYLE;
use super::ONLINE_LOCAL_LOBBY_PROFILES;
const ONLINE_LOBBY_HOST_CONTROLS_TEAMS: usize = 6598;
const ONLINE_LOBBY_AUTHORITY: usize = 6600;
const ONLINE_MIGRATION_SAVED_PLAYERS: usize = 6656;
const ONLINE_MIGRATION_SAVED_AUTHORITY: usize = 6704;
use super::ONLINE_LOBBY_CAMPAIGN;
use super::ONLINE_LOBBY_MODE;
use super::ONLINE_MODE_TEAMS;
const ONLINE_LOBBY_MAP: usize = 6888;
use super::ONLINE_LOBBY_ALLOW_LATECOMERS;
use super::ONLINE_LOBBY_AUTO_ADMISSION;
use super::ONLINE_LOBBY_SLOTS;
use super::ONLINE_NET_SIM_QUEUE;
use super::ONLINE_NEXT_LOCAL_PLAYER_ID;
use super::ONLINE_REMOTE_LOBBY_SAVE_SLOT;

/// Static storage is already zeroed. Preserve non-zero in-class defaults
/// including the editor clock sentinels, host ID and next local ID.
unsafe fn initialize(p: Ptr) {
    unsafe {
        sync::init_mutex(p.add(ONLINE_CLOSE_QUEUE_LOCK));
        owners::chain(p.add(ONLINE_STREAM_LATEST));
        owners::tree(p.add(ONLINE_STREAM_SENT));
        owners::chain(p.add(ONLINE_STREAM_OWNED));
        owners::chain(p.add(ONLINE_OWNER_OVERRIDES));
        owners::chain(p.add(ONLINE_HANDED_BACK_MS));
        owners::chain(p.add(ONLINE_TRACK_SAMPLES));
        text::empty(p.add(ONLINE_LEVEL_NAME));
        text::empty(p.add(ONLINE_PRELOADED_LEVEL));
        text::empty(p.add(ONLINE_CAMPAIGN_ID));
        net::construct(p.add(ONLINE_NET), p);
        owners::chain(p.add(ONLINE_STATES));
        owners::chain(p.add(ONLINE_TO_OBJECT_ID));
        owners::chain(p.add(ONLINE_TO_COMMON_ID));
        owners::chain(p.add(ONLINE_LISTEN_SOCKETS));
        text::from_c(
            p.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH),
            c_text(c"Data/Objects/IGF_Characters/IGF_TurnerActor.xml"),
        );
        owners::tree(p.add(ONLINE_CLIENT_KEY_DOWN_MAP_STATE));
        owners::tree(p.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        owners::tree(p.add(ONLINE_SCRIPT_API_PLAYERS));
        owners::tree(p.add(ONLINE_SCRIPT_API_RATE));
        owners::tree(p.add(ONLINE_MENU_PAUSERS));
        owners::tree(p.add(ONLINE_EDIT_CAUGHT_UP));
        owners::tree(p.add(ONLINE_EDIT_TALLIES));
        owners::tree(p.add(ONLINE_AUTO_BUILDERS));
        text::empty(p.add(ONLINE_INCOMING_LEVEL));
        owners::tree(p.add(ONLINE_RECEIVED_LEVELS));
        text::empty(p.add(ONLINE_LEVEL_FILE_BROADCAST));
        owners::tree(p.add(ONLINE_LEVEL_FILE_BROADCAST_TO));
        edit_sync::init_history(p.add(ONLINE_EDIT_SYNC));
        owners::tree(p.add(ONLINE_PRESENCE));
        owners::tree(p.add(ONLINE_CLAIMS));
        owners::tree(p.add(ONLINE_ITEM_STREAM_SENT));
        owners::tree(p.add(ONLINE_PENDING_HIT_REQUESTS));
        owners::tree(p.add(ONLINE_MODE_SETTINGS));
        owners::tree(p.add(ONLINE_LOBBY_VARIANTS));
        owners::tree(p.add(ONLINE_COOP_REGROUP_WAITING));
        owners::tree(p.add(ONLINE_COOP_CUTSCENE_PLAYERS));
        text::empty(p.add(ONLINE_SPECTATE_NAME));
        owners::chain(p.add(ONLINE_LAST_SAFE_GROUND));
        text::empty(p.add(ONLINE_DIRECT_ADDRESS));
        text::empty(p.add(ONLINE_LAST_SAFE_LEVEL));
        text::empty(p.add(ONLINE_COOP_CAMPAIGN_FOR));
        text::empty(p.add(ONLINE_OWN_CHARACTER_APPLIED));
        p.add(ONLINE_LOBBY_AUTHORITY).cast::<u32>().write(255);
        owners::tree(p.add(ONLINE_LOBBY_AUTHORITY).add(8));
        owners::tree(p.add(ONLINE_MIGRATION_SAVED_PLAYERS));
        p.add(ONLINE_MIGRATION_SAVED_AUTHORITY)
            .cast::<u32>()
            .write(255);
        owners::tree(p.add(ONLINE_MIGRATION_SAVED_AUTHORITY).add(8));
        owners::chain(p.add(ONLINE_MODE_TEAMS));
        text::empty(p.add(ONLINE_LOBBY_MODE));
        text::empty(p.add(ONLINE_LOBBY_CAMPAIGN));
        text::empty(p.add(ONLINE_LOBBY_MAP));
        owners::tree(p.add(ONLINE_LOBBY_SLOTS));
        online::DELAYED.deque_init(p.add(ONLINE_NET_SIM_QUEUE));

        p.add(ONLINE_NO_DATA_INTERPSTEP_OVERRIDE)
            .cast::<f32>()
            .write(0.5);
        p.add(ONLINE_LAST_ROLE_MESSAGE_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_LAST_BUILD_STATE_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_LAST_PRESENCE_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_SAVED_MS).cast::<f64>().write(-1.0);
        p.add(ONLINE_AUTOSAVED_MS).cast::<f64>().write(-1.0);
        p.add(ONLINE_GUEST_SAVED_AGO).cast::<i32>().write(-1);
        p.add(ONLINE_GUEST_AUTOSAVED_AGO).cast::<i32>().write(-1);
        p.add(ONLINE_SAVE_REQUEST_FROM).cast::<i32>().write(-1);
        p.add(ONLINE_LAST_SAVE_REQUEST_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_REBASELINE_AT_MS).cast::<f64>().write(-1.0);
        p.add(ONLINE_LAST_HINT_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_EDIT_CHAT).cast::<bool>().write(true);
        p.add(ONLINE_COOP_RESTART_AVATAR).cast::<i32>().write(-1);
        p.add(ONLINE_COOP_REGROUP_ANCHOR).cast::<i32>().write(-1);
        p.add(ONLINE_COOP_LOST_SINCE_MS).cast::<f64>().write(-1.0);
        p.add(ONLINE_SPECTATE_TARGET).cast::<i32>().write(-1);
        p.add(ONLINE_SPECTATE_DISTANCE).cast::<f32>().write(3.0);
        p.add(ONLINE_LAST_SAFE_GROUND_MS).cast::<f64>().write(-1e9);
        p.add(ONLINE_COOP_ALL_DOWN_MS).cast::<f64>().write(-1.0);
        p.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID)
            .cast::<u32>()
            .write(u32::MAX);
        p.add(ONLINE_LOBBY_AI_STYLE).cast::<i32>().write(MODE);
        p.add(ONLINE_LOBBY_HOST_CONTROLS_TEAMS)
            .cast::<bool>()
            .write(true);
        p.add(ONLINE_REMOTE_LOBBY_SAVE_SLOT).cast::<i32>().write(-1);
        p.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>().write(256);
        p.add(ONLINE_LOBBY_AUTO_ADMISSION)
            .cast::<bool>()
            .write(true);
        p.add(ONLINE_LOBBY_ALLOW_LATECOMERS)
            .cast::<bool>()
            .write(true);
        initialize_online_online(p);
    }
}

unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        online::DELAYED.deque_release(p.add(ONLINE_NET_SIM_QUEUE));
        Ordered::<Int, online::Slot>::release(p.add(ONLINE_LOBBY_SLOTS));
        text::destroy(p.add(ONLINE_LOBBY_MAP));
        text::destroy(p.add(ONLINE_LOBBY_CAMPAIGN));
        text::destroy(p.add(ONLINE_LOBBY_MODE));
        Pair::<Int, Int>::HASH_COPY.release(p.add(ONLINE_MODE_TEAMS));
        Ordered::<Byte, Int>::release(p.add(ONLINE_MIGRATION_SAVED_AUTHORITY).add(8));
        Ordered::<Int, online::Player>::release(p.add(ONLINE_MIGRATION_SAVED_PLAYERS));
        Ordered::<Byte, Int>::release(p.add(ONLINE_LOBBY_AUTHORITY).add(8));
        online::LOCAL.free(p.add(ONLINE_LOCAL_LOBBY_PROFILES));
        shared::destroy(p.add(ONLINE_CAMPAIGN_FACTION_STATE));
        text::destroy(p.add(ONLINE_OWN_CHARACTER_APPLIED));
        elements::<Pair<Int, Text>>().free(p.add(ONLINE_PENDING_AVATAR_CHARACTERS));
        ownership::HITS.free(p.add(ONLINE_HELD_HITS));
        text::destroy(p.add(ONLINE_COOP_CAMPAIGN_FOR));
        online::REVIVES.free(p.add(ONLINE_PENDING_REVIVES));
        text::destroy(p.add(ONLINE_LAST_SAFE_LEVEL));
        records::TEXT.free(p.add(ONLINE_DIRECT_CANDIDATES));
        text::destroy(p.add(ONLINE_DIRECT_ADDRESS));
        shared::destroy(p.add(ONLINE_DIRECT_LOOKUP));
        Pair::<Int, Point>::HASH_COPY.release(p.add(ONLINE_LAST_SAFE_GROUND));
        text::destroy(p.add(ONLINE_SPECTATE_NAME));
        Ordered::<Int, online::Cutscene>::release(p.add(ONLINE_COOP_CUTSCENE_PLAYERS));
        records::WORD.free(p.add(ONLINE_COOP_HIDDEN));
        Ordered::<Int>::release(p.add(ONLINE_COOP_REGROUP_WAITING));
        shared::destroy(p.add(ONLINE_DIFFICULTY_HUD_STATE));
        shared::destroy(p.add(ONLINE_PROGRESSION_EQUIPMENT));
        Ordered::<Text, online::Variant>::release(p.add(ONLINE_LOBBY_VARIANTS));
        Ordered::<Text, Ordered<Text, Int>>::release(p.add(ONLINE_MODE_SETTINGS));
        shared::destroy(p.add(ONLINE_MODE_CHALLENGE_STATE));
        shared::destroy(p.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE));
        records::WIDE.free(p.add(ONLINE_PENDING_UNSTICKS));
        records::WIDE.free(p.add(ONLINE_PENDING_DROP_ORDERS));
        records::WORD.free(p.add(ONLINE_PENDING_ITEM_LAUNCHES));
        online::REQUESTS.clear(p.add(ONLINE_PENDING_HIT_REQUESTS));
        Ordered::<Int, Plain<[u64; 9]>>::release(p.add(ONLINE_ITEM_STREAM_SENT));
        records::TEXT.free(p.add(ONLINE_CHAT_LOG));
        Ordered::<Int, Int>::release(p.add(ONLINE_CLAIMS));
        Ordered::<Int, online::Presence>::release(p.add(ONLINE_PRESENCE));
        edit_sync::release_history(p.add(ONLINE_EDIT_SYNC));
        Ordered::<Byte>::release(p.add(ONLINE_LEVEL_FILE_BROADCAST_TO));
        text::destroy(p.add(ONLINE_LEVEL_FILE_BROADCAST));
        Ordered::<Text, Text>::release(p.add(ONLINE_RECEIVED_LEVELS));
        records::TEXT.free(p.add(ONLINE_INCOMING_PARTS));
        text::destroy(p.add(ONLINE_INCOMING_LEVEL));
        Ordered::<Int>::release(p.add(ONLINE_AUTO_BUILDERS));
        Ordered::<Int, online::Changes>::release(p.add(ONLINE_EDIT_TALLIES));
        Ordered::<Byte>::release(p.add(ONLINE_EDIT_CAUGHT_UP));
        records::WORD.free(p.add(ONLINE_BUILDERS));
        Ordered::<Int>::release(p.add(ONLINE_MENU_PAUSERS));
        Ordered::<Byte, Plain<[u64; 2]>>::release(p.add(ONLINE_SCRIPT_API_RATE));
        Ordered::<Int, Text>::release(p.add(ONLINE_SCRIPT_API_PLAYERS));
        online::MESSAGES.free(p.add(ONLINE_SCRIPT_API_DELIVERIES));
        online::MESSAGES.free(p.add(ONLINE_SCRIPT_API_OUTGOING));
        Ordered::<Int, Ordered<Text, KeyDepth>>::release(p.add(ONLINE_CLIENT_PLAYER_KEY_STATES));
        Ordered::<Text, KeyDepth>::release(p.add(ONLINE_CLIENT_KEY_DOWN_MAP_STATE));
        text::destroy(p.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH));
        Pair::<Byte, Plain<()>>::HASH_COPY.release(p.add(ONLINE_LISTEN_SOCKETS));
        Pair::<Int, Int>::HASH_COPY.release(p.add(ONLINE_TO_COMMON_ID));
        Pair::<Int, Int>::HASH_COPY.release(p.add(ONLINE_TO_OBJECT_ID));
        Pair::<Text, Int>::HASH_COPY.release(p.add(ONLINE_STATES));
        records::BYTE.free(p.add(ONLINE_COMPRESSED_SERIALIZATION_BUFFER));
        net::release_framework(p.add(ONLINE_NET));
        text::destroy(p.add(ONLINE_CAMPAIGN_ID));
        text::destroy(p.add(ONLINE_PRELOADED_LEVEL));
        text::destroy(p.add(ONLINE_LEVEL_NAME));
        Pair::<Int, online::Samples>::HASH_COPY.release(p.add(ONLINE_TRACK_SAMPLES));
        Pair::<Int, Word>::HASH_COPY.release(p.add(ONLINE_HANDED_BACK_MS));
        Pair::<Int, online::Override>::HASH_COPY.release(p.add(ONLINE_OWNER_OVERRIDES));
        stream_values::HISTORY.release(p.add(ONLINE_STREAM_OWNED));
        stream_values::CURSORS.clear(p.add(ONLINE_STREAM_SENT));
        stream_values::ENCODED.release(p.add(ONLINE_STREAM_LATEST));
        sync::destroy_mutex(p.add(ONLINE_CLOSE_QUEUE_LOCK));
    }
}

/// Run against the linked transport and packet library. This deliberately
/// uses private storage and never binds a port or changes the real lobby.
pub(crate) fn repeated_startup_releases_shared_packets() {
    use super::{
        ONLINE_SESSION_INCOMING_MESSAGES, ONLINE_SESSION_OUTGOING_MESSAGES,
        ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES, ONLINE_SESSION_PLAYER_INPUTS, session_storage,
    };
    use crate::{
        Storage,
        online::message::handler,
        view::{self, hash, tree},
    };
    for _ in 0..16 {
        let memory = std::pin::pin!(Storage::<BYTES>::new(Some(release)));
        unsafe {
            let p = memory.create(|dst| {
                dst.write_bytes(0, BYTES);
                initialize(dst);
            });
            assert_eq!(
                text::bytes(p.add(ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH)),
                b"Data/Objects/IGF_Characters/IGF_TurnerActor.xml"
            );
            assert_eq!(p.add(ONLINE_REBASELINE_AT_MS).cast::<f64>().read(), -1.0);
            assert_eq!(
                p.add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID).cast::<u32>().read(),
                u32::MAX
            );
            assert_eq!(p.add(ONLINE_SPECTATE_DISTANCE).cast::<f32>().read(), 3.0);
            assert_eq!(p.add(ONLINE_NEXT_LOCAL_PLAYER_ID).cast::<u32>().read(), 256);
            assert!(p.add(ONLINE_LOBBY_AUTO_ADMISSION).cast::<bool>().read());
            let slots = p.add(ONLINE_LOBBY_SLOTS);
            assert_eq!(tree::size(slots), 0);
            for mut id in 256..272_u32 {
                Pair::<Int, online::Slot>::ACCESS.access(
                    tree::lookup::Key::Unsigned,
                    slots,
                    (&raw mut id).cast(),
                );
            }
            assert_eq!(view::tree::size(slots), 16);
            handler::verify_references(|id| {
                let s = session_storage::new_online_session(false);
                let mut envelope = [0u32, id];
                let packet = envelope.as_mut_ptr().cast::<u8>();
                for mut player in 1..=32u32 {
                    ownership::ENVELOPES.push(s.add(ONLINE_SESSION_INCOMING_MESSAGES), packet);
                    ownership::ENVELOPES.push(s.add(ONLINE_SESSION_OUTGOING_MESSAGES), packet);
                    ownership::REFS.push(
                        s.add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES),
                        packet.add(4),
                    );
                    let pending = Pair::<Int, ownership::Pending>::HASH_ACCESS.access(
                        hash::Key::Unsigned,
                        s.add(ONLINE_SESSION_PLAYER_INPUTS),
                        (&raw mut player).cast(),
                    );
                    ownership::REFS.list_push(pending, packet.add(4), false, false);
                }
                session_storage::delete_online_session(s);
            });
        }
    }
}
