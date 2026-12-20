//! Online/challenge_runtime from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[path = "challenge_runtime/checkpoint.rs"]
pub(crate) mod checkpoint;
#[rustfmt::skip]
#[path = "bindings/challenge_runtime.rs"]
mod ffi;
mod encounters;
mod hud;
mod sampling;
mod session;
mod tick;
use crate::{NULL, Ptr, Storage, view};
use crate::{director::Sample, internal::modloading, text};

const SETTINGS_FIVE_MINUTE_GAIN: usize = 0;
const SETTINGS_COMPLETION_GAIN: usize = 8;
const SETTINGS_WIN_GAIN: usize = 16;
const SETTINGS_WIPE_GAIN: usize = 24;
const SETTINGS_FORCED_WIN_GAIN: usize = 32;
const SETTINGS_RETRY_RELIEF: usize = 40;
const SETTINGS_TIME_RATE: usize = 48;
const SETTINGS_ROUND_RATE: usize = 52;
const SETTINGS_PERFORMANCE_MODE: usize = 56;
const SETTINGS_PERFORMANCE_RATE: usize = 60;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const ONLINE_MODE_CHALLENGE_STATE: usize = 5816;
const CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP: usize = 400;
const ONLINE_LEVEL_NAME: usize = 2624;
const PLAYER_STATE_IS_BOT: usize = 21;
const OBJECT_ENABLED: usize = 45;
const CHALLENGE_RUNTIME_STATE_WIPE_TRACKER: usize = 408;
const CHALLENGE_RUNTIME_STATE_ENCOUNTER: usize = 256;
const CHALLENGE_RUNTIME_STATE_PROGRESS: usize = 0;
const CHALLENGE_RUNTIME_STATE_WIPE_SERIAL: usize = 384;
const CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL: usize = 184;
const CHALLENGE_RUNTIME_STATE_ENEMY: usize = 160;
const SAMPLE_HUMANS: usize = 0;
const SAMPLE_BOTS: usize = 4;
const SAMPLE_PRESSURE: usize = 8;
const SAMPLE_BASE: usize = 12;
const SAMPLE_STATS: usize = 16;
const SAMPLE_AI: usize = 17;
const SAMPLE_ARMOR: usize = 18;
const SAMPLE_WEAPONS: usize = 19;
const SAMPLE_AI_RATE: usize = 20;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND: usize = 8;
const PLAYER_STATE_CONNECTED: usize = 20;
const PAIR_FIRST: usize = 0;
const CHALLENGE_RUNTIME_STATE_GRAPH: usize = 216;
const CHALLENGE_RUNTIME_STATE_LAST_TICK: usize = 424;
const WIPE_TRACKER_ALL_AWAKE_SINCE: usize = 8;
const CHALLENGE_RUNTIME_STATE_FOES: usize = 288;
const CHALLENGE_RUNTIME_STATE_RESTORED_FOES: usize = 336;
const SNAPSHOT_PRESSURE: usize = 8;
const CHALLENGE_RUNTIME_STATE_LEVEL: usize = 224;
const SNAPSHOT_ENCOUNTERS: usize = 112;
const PAIR_SECOND_2: usize = 32;
const ENCOUNTER_RECORD_WON: usize = 16;
const WIN_PREVIEW_PRESSURE: usize = 0;
const WIN_PREVIEW_NEXT_PRESSURE: usize = 24;
const WIN_PREVIEW_GENERAL_PRESSURE: usize = 8;
const WIN_PREVIEW_ENCOUNTER_RELIEF: usize = 16;
const SNAPSHOT_ACTIVE_SECONDS: usize = 0;
const SNAPSHOT_COMPLETIONS: usize = 16;
const SNAPSHOT_WIPES: usize = 64;
const WIN_PREVIEW_ENCOUNTER_WIPES: usize = 64;
const WIN_PREVIEW_PENDING: usize = 68;
const WIN_PREVIEW_AWARD: usize = 32;
const WIN_PREVIEW_TIME_PER_SECOND: usize = 40;
const WIN_PREVIEW_COMPLETION_AWARD: usize = 48;
const WIN_PREVIEW_WIPE_AWARD: usize = 56;
const ONLINE_LOBBY_MODE: usize = 6824;
const ENGINE_PAUSED: usize = 47;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ONLINE_LOADING: usize = 4036;
const WIPE_TRACKER_LATCHED: usize = 0;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL: usize = 392;
const CHALLENGE_RUNTIME_STATE_LAST_PUBLISH: usize = 432;
const PAIR_FIRST_2: usize = 0;
const ENCOUNTER_RECORD_WIPES: usize = 0;
const ENCOUNTER_RECORD_RELIEF: usize = 8;
const ENCOUNTER_RECORD_WIN_AWARD: usize = 24;
const MOVEMENT_OBJECT: u32 = 21u32;
const K_IN_GAME: u32 = 0u32;

unsafe fn actor(graph: Ptr, id: i32) -> Ptr {
    unsafe {
        if graph.is_null() {
            return NULL;
        }
        let object = ffi::scene_graph_get_object_from_id(graph, id);
        if !object.is_null() && ffi::object_get_type(object) == MOVEMENT_OBJECT {
            object
        } else {
            NULL
        }
    }
}

unsafe fn playable(online: Ptr) -> bool {
    unsafe {
        let engine = ffi::engine_instance();
        let graph = ffi::engine_get_scene_graph(engine);
        if !ffi::online_is_hosting(online)
            || !modloading::enabled("scaling")
            || ffi::online_lobby_waiting(online)
            || ffi::online_lobby_build(online)
            || ffi::online_build_session(online)
            || !online.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>().read()
            || !ffi::engine_is_level_loaded(engine)
            || graph.is_null()
            || graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read().is_null()
        {
            return false;
        }
        let editor = graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read();
        !editor.is_null() && editor.add(MAP_EDITOR_STATE).cast::<u32>().read() == K_IN_GAME
    }
}

// Online::BeforeChallengeRateChange
pub(crate) unsafe extern "C" fn online_before_challenge_rate_change(this: Ptr) {
    unsafe {
        // Count a completed attempt under the previous rates before the host edits them.
        if playable(this) {
            encounters::sample(this, encounters::ensure(this));
        }
    }
}

// Online::ResetModeChallenge
pub(crate) unsafe extern "C" fn online_reset_mode_challenge(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::shared_ptr_assign(
                this.add(ONLINE_MODE_CHALLENGE_STATE),
                tmp.create(|dst| {
                    ffi::std_make_shared(dst);
                }),
            );
        }
    }
}

// Online::EnemyDifficulty
pub(crate) unsafe extern "C" fn online_enemy_difficulty(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let state = ffi::shared_ptr_access_get(this.add(ONLINE_MODE_CHALLENGE_STATE));
        let current = !state.is_null()
            && modloading::enabled("scaling")
            && text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL))
                == text::bytes(this.add(ONLINE_LEVEL_NAME));
        let snapshot = if current {
            state
                .add(CHALLENGE_RUNTIME_STATE_ENEMY)
                .cast::<Sample>()
                .read()
        } else {
            Sample::default()
        };
        output.cast::<Sample>().write(snapshot);
    }
    output
}

// Online::CaptureEnemyDifficulty
pub(crate) unsafe extern "C" fn online_capture_enemy_difficulty(this: Ptr, new_match: bool) {
    unsafe {
        let session = this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if !ffi::online_is_hosting(this)
            || !modloading::enabled("scaling")
            || ffi::online_lobby_waiting(this)
            || session.is_null()
            || text::bytes(this.add(ONLINE_LEVEL_NAME)).is_empty()
        {
            return;
        }
        let state = encounters::ensure(this);
        // A manual restart may precede the ordinary party-wipe poll.
        if playable(this) {
            encounters::sample(this, state);
        }
        let snapshot = sampling::capture(this, session, new_match);
        state
            .add(CHALLENGE_RUNTIME_STATE_ENEMY)
            .cast::<Sample>()
            .write(snapshot);
        text::assign(
            state.add(CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL),
            this.add(ONLINE_LEVEL_NAME),
        );
        ffi::online_broadcast_lobby(this);
    }
}

// Online::BeginChallengeCampaignLoop
pub(crate) unsafe extern "C" fn online_begin_challenge_campaign_loop(this: Ptr) {
    unsafe {
        let state = ffi::shared_ptr_access_get(this.add(ONLINE_MODE_CHALLENGE_STATE));
        if !ffi::online_is_hosting(this) || !modloading::enabled("scaling") || state.is_null() {
            return;
        }
        let lap = state
            .add(CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP)
            .cast::<u32>();
        lap.write(lap.read().wrapping_add(1));
        ffi::basic_string_clear(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER));
        ffi::online_broadcast_lobby(this);
    }
}

// Online::ChallengeSceneChanged
pub(crate) unsafe extern "C" fn online_challenge_scene_changed(this: Ptr) {
    unsafe {
        let state = ffi::shared_ptr_access_get(this.add(ONLINE_MODE_CHALLENGE_STATE));
        if state.is_null() {
            return;
        }
        if ffi::online_is_hosting(this) {
            ffi::basic_string_clear(state.add(CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL));
        }
        state
            .add(CHALLENGE_RUNTIME_STATE_GRAPH)
            .cast::<Ptr>()
            .write(NULL);
        state
            .add(CHALLENGE_RUNTIME_STATE_LAST_TICK)
            .cast::<f64>()
            .write(0.);
        // A new chapter starts its command clock at zero. The previous
        // scene's HUD publication timestamp would suppress the next update
        // and contaminate the new scene's very first replay checksum.
        state
            .add(CHALLENGE_RUNTIME_STATE_LAST_PUBLISH)
            .cast::<f64>()
            .write(0.);
        state
            .add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER)
            .add(WIPE_TRACKER_ALL_AWAKE_SINCE)
            .cast::<f64>()
            .write(0.);
        ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_FOES));
        ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES));
    }
}

// Online::ChallengeReferenceAvatar
pub(crate) unsafe extern "C" fn online_challenge_reference_avatar(this: Ptr) -> i32 {
    unsafe {
        let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
        let main = ffi::online_campaign_main_avatar_id(this);
        if !actor(graph, main).is_null() {
            return main;
        }
        let host = ffi::online_host_avatar_id(this);
        if !actor(graph, host).is_null() {
            return host;
        }

        // Without a main avatar select the first logical human.
        encounters::party(this)
            .into_iter()
            .find(|row| !row.bot && !actor(graph, row.actor).is_null())
            .map_or(-1, |row| row.actor)
    }
}

// Online::DifficultyScalingEnabled
pub(crate) unsafe extern "C" fn online_difficulty_scaling_enabled(this: Ptr) -> bool {
    unsafe {
        let supported = (!ffi::online_is_active(this) && !ffi::online_single_player_run(this))
            || ffi::online_is_survival_mode(this)
            || ffi::online_is_campaign_play_mode(this)
            || text::bytes(ffi::online_lobby_mode(this)) == b"com-wolfire-arena";
        supported
            && crate::internal::config::lookup::boolean("difficulty_scaling")
            && modloading::enabled("scaling")
    }
}

// Online::ModeChallengeGeneralPressure
pub(crate) unsafe extern "C" fn online_mode_challenge_general_pressure(this: Ptr) -> f32 {
    unsafe { hud::pressure(this, true) }
}

// Online::ModeChallengePressure
pub(crate) unsafe extern "C" fn online_mode_challenge_pressure(this: Ptr) -> f32 {
    unsafe { hud::pressure(this, false) }
}

// Online::DescribeChallengeHUD
pub(crate) unsafe extern "C" fn online_describe_challenge_hud(this: Ptr, result_2: Ptr) {
    unsafe {
        *result_2.cast::<crate::json::jsoncpp::Value>() = hud::render(this);
    }
}

// Online::ChallengeEncounterBegin
pub(crate) unsafe extern "C" fn online_challenge_encounter_begin(this: Ptr, key_value: Ptr) {
    unsafe { encounters::apply(this, key_value, encounters::Event::Begin) }
}

// Online::ChallengeEncounterWipe
pub(crate) unsafe extern "C" fn online_challenge_encounter_wipe(this: Ptr, key_value: Ptr) {
    unsafe { encounters::apply(this, key_value, encounters::Event::Wipe) }
}

// Online::ChallengeEncounterWin
pub(crate) unsafe extern "C" fn online_challenge_encounter_win(this: Ptr, key_value: Ptr) {
    unsafe { encounters::apply(this, key_value, encounters::Event::Win) }
}

// Online::ChallengeCompletion
pub(crate) unsafe extern "C" fn online_challenge_completion(this: Ptr, key_value: Ptr) {
    unsafe { encounters::apply(this, key_value, encounters::Event::Completion) }
}

// Online::UpdateModeChallenge
pub(crate) unsafe extern "C" fn online_update_mode_challenge(this: Ptr, graph: Ptr) {
    unsafe { tick::update(this, graph) }
}

// Online::ModeChallengePayload
pub(crate) unsafe extern "C" fn online_mode_challenge_payload(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let bytes = session::save(this);
        text::from_bytes(output, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
    output
}

// Online::ReceiveModeChallenge
pub(crate) unsafe extern "C" fn online_receive_mode_challenge(
    this: Ptr,
    payload: Ptr,
    validate_only: bool,
) -> bool {
    unsafe { session::receive(this, payload, validate_only) }
}

// The session holds shared ownership across lobby, saves, challenge events
// and HUD publication. Both the ledger and its indices live at stable addresses.
pub(crate) unsafe fn init_run(owner: Ptr) {
    use crate::online::challenge_scaling;
    unsafe fn initialize(data: Ptr) {
        unsafe {
            challenge_scaling::init_empty(data.add(CHALLENGE_RUNTIME_STATE_PROGRESS));
            data.add(CHALLENGE_RUNTIME_STATE_ENEMY)
                .cast::<Sample>()
                .write(Sample::default());
            for field in [
                CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL,
                CHALLENGE_RUNTIME_STATE_LEVEL,
                CHALLENGE_RUNTIME_STATE_ENCOUNTER,
            ] {
                text::empty(data.add(field));
            }
            for field in [
                CHALLENGE_RUNTIME_STATE_FOES,
                CHALLENGE_RUNTIME_STATE_RESTORED_FOES,
            ] {
                view::owners::tree(data.add(field));
            }
        }
    }
    unsafe fn release(data: Ptr) {
        unsafe {
            for field in [
                CHALLENGE_RUNTIME_STATE_RESTORED_FOES,
                CHALLENGE_RUNTIME_STATE_FOES,
            ] {
                view::tree::mutation::Ops::free_words(data.add(field));
            }
            for field in [
                CHALLENGE_RUNTIME_STATE_ENCOUNTER,
                CHALLENGE_RUNTIME_STATE_LEVEL,
                CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL,
            ] {
                text::destroy(data.add(field));
            }
            challenge_scaling::state_clear(data.add(CHALLENGE_RUNTIME_STATE_PROGRESS));
        }
    }
    unsafe { view::shared::record::<440>(owner, initialize, release) }
}
