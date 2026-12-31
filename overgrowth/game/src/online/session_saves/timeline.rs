//! Capture the pre-level state, before the scene scripts create any actors.
//! A replay queues the same campaign transition as the original Play button.
//! Never keep a JsonCpp value or engine reference across an update boundary.
use super::{Ptr, SAVE, Storage, c_text, ffi, view};
use crate::online::escorts;
pub use crate::online::friendly_progression::PROGRESSION_RUN_VERSION;
use std::cell::RefCell;

/// Include command diagnostics in the same logfile as the rest of the game.
/// Windows release builds do not necessarily have a visible console.
pub fn log(warning: bool, message: &str) {
    use crate::logging::logdata;
    let level = if warning {
        logdata::WARNING
    } else {
        logdata::INFO
    };
    logdata::record(
        level,
        b"mp",
        b"timeline.rs",
        line!() as i32,
        format!("{message}\n").as_bytes(),
    );
}

pub use crate::online::lobby::arrival::Arrival;
pub mod accumulators;
pub mod events;
pub mod slot;
pub use crate::internal::{
    config::lookup::rule_number,
    modloading::{Provider, Sources},
};

/// The map contains logical player slots. Scene ids are recreated on load.
pub type Escorts = std::collections::BTreeMap<u32, u32>;

pub fn companions() -> Escorts {
    escorts::snapshot()
}

pub fn valid_companions(pairs: &Escorts) -> bool {
    pairs.len() <= 256
        && pairs.iter().all(|(&bot, &human)| {
            bot != escorts::NONE && human != escorts::NONE && !pairs.contains_key(&human)
        })
}

pub fn restore_companions(pairs: Escorts) -> Result<(), &'static str> {
    if !valid_companions(&pairs) {
        return Err("invalid escort assignments");
    }
    escorts::publish(pairs);
    Ok(())
}

pub struct Entry {
    pub companions: Escorts,
    pub campaign: String,
    pub mode: Option<String>,
    pub layout: u32,
    pub rules: Vec<u8>,
    pub mods: Vec<u8>,
    pub history: Vec<u8>,
    pub roster: Option<(u32, Vec<u8>)>,
    pub upgrades: Option<crate::profiles::UpgradePool>,
    // Transient lookup context for a plain Single Player load. A private
    // lobby already publishes its looks, even with a roster of one.
    pub solo_profile: Option<(u32, serde_json::Value)>,
}

pub struct Room {
    pub honour: bool,
    pub profile_run: Option<std::ffi::CString>,
    pub humans: u32,
    pub layout: i32,
    pub teams: bool,
    pub options: Vec<(std::ffi::CString, i32)>,
}

struct Stage {
    mods: Option<Vec<u8>>,
    companions: Escorts,
}
struct Transition {
    companions: Escorts,
    room: Option<Room>,
    level: String,
    data: Vec<u8>,
    history: Vec<u8>,
}

// A private command invitation needs a concrete map. Only the host runs
// the mod's front end. A cancelled menu, another card or an ordinary party
// must never inherit the result of a previous selection.
#[derive(Default)]
struct Launcher {
    card: String,
    level: String,
    shown: bool,
}
thread_local! {
    static LAUNCHER: RefCell<Launcher> = RefCell::default();
    static SETUP_SLOTS:RefCell<Option<Vec<u8>>>=const{RefCell::new(None)};
    static QUEUED: RefCell<Option<Transition>> = const { RefCell::new(None) };
    static STAGED:RefCell<Option<Stage>>=const {RefCell::new(None)};
    static FAILURE:RefCell<Option<String>>=const {RefCell::new(None)};
    static ENTRY: RefCell<Option<Result<Option<Entry>,String>>> = const { RefCell::new(None) };
}

pub fn prepare_launcher(card: &str) {
    LAUNCHER.set(Launcher {
        card: card.to_owned(),
        ..Default::default()
    });
}

pub(crate) fn defer_launcher(card: &[u8], level: &[u8]) -> bool {
    LAUNCHER.with_borrow_mut(|pending| {
        if !card.starts_with(b"@launcher:") || card != pending.card.as_bytes() || pending.shown {
            return false;
        }
        let Ok(path) = std::str::from_utf8(level) else {
            return false;
        };
        if path.is_empty() || !pending.level.is_empty() {
            return false;
        }
        pending.level = path.to_owned();
        true
    })
}

pub fn resume_launcher(card: &str) -> String {
    LAUNCHER.with_borrow_mut(|pending| {
        if card != pending.card || pending.level.is_empty() || pending.shown {
            *pending = Launcher::default();
            return String::new();
        }
        pending.shown = true;
        pending.level.clone()
    })
}

unsafe fn text(value: Ptr) -> Result<String, String> {
    unsafe {
        let v = view::characters(value);
        let bytes = std::slice::from_raw_parts(v.first, v.len() as usize);
        String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
    }
}

/// The writer returns a complete document including its terminal newline.
/// Preserve the old rejection of invalid UTF-8 without copying through
/// an engine string or an uninitialized output slot.
fn encode(value: super::Value) -> Result<Vec<u8>, String> {
    let bytes = super::writer::encode(&value, false);
    std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub(crate) unsafe fn stage() {
    unsafe {
        // The entry was captured *after* ClearLoadedLevel -> NewWorld.
        // Applying it during lobby setup would advance the attempt twice,
        // clear sold items and discard delayed loadout/restoration state.
        if let Some(stage) = STAGED.take() {
            if let Some(bytes) = stage.mods
                && let Err(err) = read(&bytes, |root| {
                    ffi::session_mods_restore(ffi::value_at(root, c_text(c"session_mods")), SAVE);
                    Ok(())
                })
            {
                FAILURE.set(Some(err));
                return;
            }
            escorts::publish(stage.companions);
        }
        // Some providers mutate their state while running Init(). The tape
        // must contain exactly the state they saw, not those side effects.
        let net = ffi::online_instance();
        ENTRY.set(
            if !access().isolated()
                && !ffi::online_lobby_honour_mode(net)
                && !ffi::session_saves_loading()
                && (!ffi::online_is_active(net) || ffi::online_is_local_only_session(net))
                && !ffi::online_lobby_build(net)
            {
                Some(capture())
            } else {
                None
            },
        );
    }
}
pub fn take_entry() -> Result<Option<Entry>, String> {
    ENTRY.take().unwrap_or(Ok(None))
}

/// Called by a command host after all controllers have seats. Only the
/// resulting immutable level path is sent to the other computers.
pub fn generate_map(card: &str, players: usize, teams: usize) -> Result<String, String> {
    crate::generated::roll(card, players, teams)
}

/// Bind a generated terrain, including the actual collision triangles,
/// without making unrelated levels in the profile part of the rules digest.
pub fn generated_input(name: &str) -> std::io::Result<std::path::PathBuf> {
    crate::generated::terrain_asset(name).map_err(std::io::Error::other)
}

unsafe fn save_file() -> Ptr {
    unsafe { ffi::engine_instance().add(crate::main::engine::ENGINE_SAVE_FILE) }
}
/// Snapshot only public pregame choices while the private lobby owns them.
/// Command peers never receive history or live mod state through this route.
///
/// # Safety
/// Call on the game thread while the lobby menu is active.
pub unsafe fn invite(selected: &str) -> Result<(String, Entry, bool), String> {
    unsafe {
        let net = ffi::online_instance();
        if !ffi::online_is_local_only_session(net)
            || !ffi::online_lobby_waiting(net)
            || super::session_saves_loading()
            || ffi::online_lobby_build(net)
            || ffi::online_single_player_run(net)
        {
            return Err("Start a new game from the private multiplayer lobby.".into());
        }
        let level = text(ffi::online_lobby_map(net))?;
        let chosen = LAUNCHER.with_borrow(|pending| {
            pending.shown && pending.card == level && pending.level == selected
        });
        if level != selected && !level.starts_with("@random:") && !chosen {
            return Err("The map selection changed. Choose the map again.".into());
        }
        let (entry, honour) = public_room(net, text(ffi::online_lobby_campaign(net))?)?;
        Ok((selected.into(), entry, honour))
    }
}

unsafe fn public_room(net: Ptr, campaign: String) -> Result<(Entry, bool), String> {
    unsafe {
        Ok((
            Entry {
                solo_profile: None,
                upgrades: None,
                companions: Escorts::default(),
                campaign,
                mode: Some(text(ffi::online_lobby_mode(net))?),
                layout: ffi::online_lobby_layout(net),
                rules: encode(ffi::online_save_game_rules(net))?,
                mods: Vec::new(),
                history: Vec::new(),
                roster: Some((
                    ffi::online_local_lobby_player_count(net),
                    encode(ffi::online_save_lobby_slots(net))?,
                )),
            },
            ffi::online_lobby_honour_mode(net),
        ))
    }
}

/// A concrete host choice, after voting, launcher redirects and random map
/// selection. The socket service never borrows any of these engine objects.
pub struct Match {
    pub upgrades: crate::profiles::UpgradePool,
    pub level: String,
    pub entry: Entry,
    pub honour: bool,
    pub slot: Option<i32>,
}
thread_local! {
    static START: RefCell<Option<Result<Match, String>>> = const {RefCell::new(None)};
    static OPEN_GAME: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}
pub(crate) unsafe fn start_party(net: Ptr, level: Ptr, campaign: Ptr, slot: i32) -> bool {
    if START.with_borrow(Option::is_some) {
        return true;
    }
    // Old snapshot-only saves still load through the world loader.
    if slot >= 0
        && super::archive::recording(&unsafe { crate::online::host_values::write_path() }, slot)
            .is_none()
    {
        log(
            true,
            "Loading a legacy multiplayer snapshot without replay history.",
        );
        return false;
    }
    let draft = || unsafe {
        let (entry, honour) = public_room(net, text(campaign)?)?;
        let upgrades = crate::online::local_profiles::match_upgrades(net)?;
        Ok(Match {
            upgrades,
            level: text(level)?,
            entry,
            honour,
            slot: (slot >= 0).then_some(slot),
        })
    };
    START.set(Some(draft()));
    true
}

pub fn mode_title(mode: &str) -> Option<&'static str> {
    crate::online::pvp_settings::title(mode).or(match mode {
        "survival" => Some("Survival"),
        "wolfire_survivors" => Some("Wolfire Survivors"),
        "sandbox" => Some("Sandbox"),
        "arena" => Some("Arena"),
        "freeplay" => Some("Freeplay"),
        _ => None,
    })
}

/// A pause-menu callback can still own script references into the running
/// scene. Only the driver may close that scene, at the following boundary.
pub(crate) fn request_online() -> bool {
    if !matches!(access(), Access::Live | Access::Branch) {
        return false;
    }
    OPEN_GAME.set(true);
    true
}

pub fn take_online_request() -> bool {
    OPEN_GAME.take()
}

/// # Safety
/// The frame driver owns the current local game and has just sealed a
/// verified command prefix. Keep the lobby and do not report a match end.
pub unsafe fn leave_for_online(
    players: u32,
) -> Result<crate::screening::Reservation, &'static str> {
    unsafe {
        let net = ffi::online_instance();
        if !ffi::online_is_local_only_session(net)
            || ffi::online_lobby_waiting(net)
            || ffi::online_lobby_build(net)
            || ffi::online_lobby_honour_mode(net)
            || ffi::online_local_lobby_player_count(net) != players
        {
            return Err("The local party changed while opening this game.");
        }
        let port = crate::screening::Reservation::bind(net)?;
        super::session_saves_on_return_to_lobby();
        crate::online::lobby::online_prepare_return_to_lobby(net);
        Ok(port)
    }
}

pub fn take_match() -> Option<Result<Match, String>> {
    START.take()
}

/// # Safety
/// The driver must own the idle menu and have queued the validated
/// transition before switching simulations.
pub unsafe fn run_party() -> bool {
    unsafe {
        super::session_saves_leave_lobby();
        launch(None)
    }
}

unsafe fn capture() -> Result<Option<Entry>, String> {
    unsafe {
        let net = ffi::online_instance();
        let story = ffi::engine_get_current_campaign(ffi::engine_instance());
        let solo = ffi::online_single_player_run(net);
        let room = ffi::online_is_local_only_session(net) && !solo;
        if !solo && !room && story.is_null() {
            return Ok(None);
        }
        let roster = if room {
            Some((
                ffi::online_local_lobby_player_count(net),
                encode(ffi::online_save_lobby_slots(net))?,
            ))
        } else {
            None
        };
        let id = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let campaign = if story.is_null() {
            text(ffi::online_lobby_campaign(net))?
        } else {
            text(id.create(|p| ffi::scriptable_campaign_get_campaign_id(p, story)))?
        };
        let solo_profile = if solo && !ffi::online_is_active(net) {
            use crate::online::{lobby, local_profiles};
            let slot = lobby::online_lobby_player_id_for_local_index(net, 0);
            let args = local_profiles::context(false, false).ok_or("Invalid profile context")?;
            Some((slot, args))
        } else {
            None
        };
        Ok(Some(Entry {
            upgrades: if (room || solo) && access() == Access::Live {
                Some(crate::online::local_profiles::match_upgrades(net)?)
            } else {
                None
            },
            solo_profile,
            companions: if room {
                companions()
            } else {
                Escorts::default()
            },
            history: crate::game::savefile::campaign_records(save_file(), &campaign)?,
            campaign,
            roster,
            mode: if solo || room {
                Some(text(ffi::online_lobby_mode(net))?)
            } else {
                None
            },
            layout: ffi::online_lobby_layout(net),
            rules: encode(ffi::online_save_game_rules(net))?,
            mods: encode(ffi::session_mods_snapshot(SAVE))?,
        }))
    }
}

unsafe fn read<T>(bytes: &[u8], f: impl FnOnce(Ptr) -> Result<T, String>) -> Result<T, String> {
    let mut value = super::Value::default();
    super::reader::decode(bytes, &mut value, false)
        .map_err(|_| "Invalid start of recording".to_owned())?;
    f(std::ptr::from_mut(&mut value).cast())
}

unsafe fn paths<T>(root: Ptr, f: impl FnOnce(Ptr, Ptr) -> Result<T, String>) -> Result<T, String> {
    unsafe {
        let id = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let map = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let campaign =
            id.create(|p| ffi::value_as_string(p, ffi::value_at(root, c_text(c"campaign"))));
        let level = map.create(|p| ffi::value_as_string(p, ffi::value_at(root, c_text(c"map"))));
        f(campaign, level)
    }
}

/// # Safety
/// Only accepts the typed data re-encoded by Chronicle on the engine thread.
/// The mod registry and the session settings registry must be initialized.
pub unsafe fn prepare(
    level: &str,
    bytes: Vec<u8>,
    history: &[u8],
    room: Option<Room>,
    companions: Escorts,
) -> Result<(), String> {
    if !valid_companions(&companions) || (room.is_none() && !companions.is_empty()) {
        return Err("Invalid recorded escort assignments".into());
    }
    unsafe {
        read(&bytes, |root| {
            paths(root, |campaign, map| {
                if text(map)? != level {
                    return Err("Timeline map mismatch".into());
                }
                let id = text(campaign)?;
                if !id.is_empty() && !crate::internal::modloading::campaign_declares_map(&id, level)
                {
                    return Err("Map is not declared by the mounted campaign or its mod".into());
                }
                Ok(())
            })?;
            let rules = ffi::value_at(root, c_text(c"rules"));
            if !ffi::value_is_null(rules)
                && !ffi::online_validate_game_rules(ffi::online_instance(), rules)
            {
                return Err("Unavailable campaign rules".into());
            }
            if let Some(room) = &room
                && (!(1..=32).contains(&room.humans)
                    || !crate::online::lobby::online_validate_lobby_slots(
                        ffi::online_instance(),
                        ffi::value_at(root, c_text(c"slots")),
                    ))
            {
                return Err("Invalid recorded match roster".into());
            }
            let mods = ffi::value_at(root, c_text(c"session_mods"));
            let error = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let msg = error.create(|p| ffi::init_basic_string_2(p));
            if !ffi::value_is_null(mods) && !ffi::session_mods_validate(mods, SAVE, msg) {
                return Err(format!("Unavailable session mod data: {}", text(msg)?));
            }
            Ok(())
        })?;
        QUEUED.set(Some(Transition {
            companions,
            level: level.to_string(),
            data: bytes,
            history: history.to_vec(),
            room,
        }));
        Ok(())
    }
}

pub fn cancel() {
    STAGED.set(None);
    QUEUED.set(None)
}

/// Called by engine startup or the replay menu. Take the request out first,
/// since QueueSelectedLevel re-enters the UI callback for each queued state.
pub(crate) unsafe fn launch(request: Option<Ptr>) -> bool {
    unsafe {
        let Some(transition) = QUEUED.with_borrow_mut(|slot| {
            let level = &slot.as_ref()?.level;
            if let Some(name) = request
                && text(name).ok()?.as_str() != level
            {
                return None;
            }
            slot.take()
        }) else {
            return false;
        };
        STAGED.set(None);
        let result = read(&transition.data, |root| {
            paths(root, |id, map| {
                let net = ffi::online_instance();
                if !transition.history.is_empty()
                    && (!access().isolated()
                        || !crate::game::savefile::replace_levels(save_file(), &transition.history))
                {
                    return Err("Unable to restore campaign data".to_string());
                }
                let mods = ffi::value_at(root, c_text(c"session_mods"));
                // Retain logical links even for a transition without any mods.
                // ClearLoadedLevel and lobby setup run before this barrier.
                STAGED.set(Some(Stage {
                    mods: (!ffi::value_is_null(mods)).then(|| transition.data.clone()),
                    companions: transition.companions.clone(),
                }));
                if let Some(room) = &transition.room {
                    // A new command party owns its temporary campaign records.
                    // Never feed independently accumulated local histories to
                    // a fresh campaign simulation. The menu restores the backup
                    // on exit. Manual and automatic cards remain host-owned.
                    if room.profile_run.is_some()
                        && matches!(access(), Access::Host | Access::Guest)
                        && !view::characters(id).is_empty()
                    {
                        crate::game::savefile::save_file_clear(save_file());
                    }
                    let result = room.start(root, id, map);
                    if result.is_err() && ffi::online_is_local_only_session(net) {
                        crate::online::online::online_stop_multiplayer(net);
                    }
                    return result;
                }
                ffi::online_restore_single_player(net, root);
                let rules = ffi::value_at(root, c_text(c"rules"));
                if !ffi::value_is_null(rules) {
                    ffi::online_restore_game_rules(net, rules)
                }
                ffi::session_mods_clear();
                crate::online::lobby::queue_selected_level(id, map);
                Ok(())
            })
        });
        if let Err(e) = result {
            STAGED.set(None);
            eprintln!("Error applying recorded game: {e}");
            FAILURE.set(Some(e));
        }
        true
    }
}

// The loader can execute campaign scripts on a worker. Its thread has no
// Chronicle session of its own, but must respect the same persistence rules.
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

// Workers cannot borrow the scene owner's thread-local session. Give them
// a single publication point for simulation math, script timing, actor
// budgets and level loading, independent of who can control playback.
static ACTIVE: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// Called on the scene owner after installing the first session and before
/// removing the last. A seek or takeover does not start a second simulation.
pub fn set_active(value: bool) {
    ACTIVE.store(value, Ordering::Release);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Access {
    Live,
    Playback,
    Branch,
    Guest,
    Host,
}
impl Access {
    pub const fn read_only(self) -> bool {
        matches!(self, Self::Playback | Self::Guest)
    }
    pub const fn isolated(self) -> bool {
        // A taken-over branch may make new session cards, but must not
        // replace the player's story with that of the recording.
        matches!(self, Self::Playback | Self::Branch)
    }
}

// Map loaders on other threads need the same playback policy as the
// simulation. Keep the atomic representation separate from session setup.
struct AccessPolicy(AtomicU8);

impl AccessPolicy {
    const fn live() -> Self {
        Self(AtomicU8::new(Access::Live as u8))
    }

    fn set(&self, access: Access) {
        self.0.store(access as u8, Ordering::Release);
    }

    fn get(&self) -> Access {
        match self.0.load(Ordering::Acquire) {
            0 => Access::Live,
            2 => Access::Branch,
            3 => Access::Guest,
            4 => Access::Host,
            _ => Access::Playback,
        }
    }
}

static ACCESS: AccessPolicy = AccessPolicy::live();
pub fn set_access(access: Access) {
    if access == Access::Live {
        retry::prepare(None);
    }
    ACCESS.set(access);
}
pub fn access() -> Access {
    ACCESS.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_command_launcher_belongs_to_one_card_and_one_invitation() {
        let card = "@launcher:new_world.as";
        let level = b"Data/Levels/story/intro.xml";
        prepare_launcher(card);
        assert!(!defer_launcher(b"@launcher:other.as", level));
        assert!(!defer_launcher(card.as_bytes(), b""));
        assert!(defer_launcher(card.as_bytes(), level));
        assert!(!defer_launcher(card.as_bytes(), b"other.xml"));
        assert_eq!(resume_launcher(card).as_bytes(), level);
        assert_eq!(resume_launcher(card), "");
        prepare_launcher(card);
        assert!(defer_launcher(card.as_bytes(), level));
        assert_eq!(resume_launcher("another mode"), "");
        assert_eq!(resume_launcher(card), "");
    }

    #[test]
    fn loader_workers_respect_playback_and_takeover() {
        // A private policy keeps unrelated concurrent save tests live.
        let current = AccessPolicy::live();
        assert_eq!(current.get(), Access::Live);
        for (mode, ro, isolated) in [
            (Access::Playback, true, true),
            (Access::Branch, false, true),
            (Access::Guest, true, false),
            (Access::Host, false, false),
            (Access::Live, false, false),
        ] {
            current.set(mode);
            let policy = std::thread::scope(|scope| scope.spawn(|| current.get()).join().unwrap());
            assert_eq!(policy, mode);
            assert_eq!((policy.read_only(), policy.isolated()), (ro, isolated));
        }
    }
}

// The script strings are checkpointed but the text textures remain on the
// render thread. Recreate them once per seek, even when paused on the exact
// checkpoint tick. This flag is consumed exclusively by Survival's DrawGUI.
thread_local! {
    static REFRESH_SURVIVAL_HUD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) extern "C" fn refresh_survival_hud() -> bool {
    REFRESH_SURVIVAL_HUD.take()
}

/// Discard view-dependent samples after a discontinuous camera change.
pub fn cut_camera() {
    crate::graphics::temporal::temporal_reset();
    crate::globals::LAST_SHADOW_UPDATE.set(f32::NEG_INFINITY);
}

/// Refresh view caches after a checkpoint replaces the world. Merely
/// switching cameras should not recreate any HUD textures.
pub fn seek_complete() {
    crate::spectator::seek();
    REFRESH_SURVIVAL_HUD.set(true);
    cut_camera();
}

/// A failed rules or content check must not fall through to the engine's
/// direct level loader. The frame driver reports the reason after startup.
pub fn reject_start(error: String) {
    QUEUED.set(None);
    FAILURE.set(Some(error));
}

pub(crate) fn rejected() -> bool {
    FAILURE.with_borrow(Option::is_some)
}

pub fn take_error() -> Option<String> {
    FAILURE.take()
}

impl Room {
    /// Build the match with local logical seats on each simulator. Only the
    /// command transport owns network endpoints. No GNS server is started.
    unsafe fn start(&self, root: Ptr, story: Ptr, level: Ptr) -> Result<(), String> {
        use crate::online::{lobby, lobby_settings};
        unsafe {
            let net = ffi::online_instance();
            SETUP_SLOTS.set(None);
            if ffi::online_is_active(net) {
                // A command host already has a private setup screen. A
                // replay must never adopt or replace a running lobby.
                if self.profile_run.is_none()
                    || !ffi::online_is_local_only_session(net)
                    || !ffi::online_lobby_waiting(net)
                {
                    return Err("A session is already running".into());
                }
                SETUP_SLOTS.set(Some(encode(ffi::online_save_lobby_slots(net))?));
            } else if !lobby::online_begin_lobby(net, true) {
                return Err("Unable to start a local simulation".into());
            }
            let empty = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let blank = empty.create(|p| ffi::init_basic_string_2(p));
            let local = lobby::online_local_lobby_player_count(net);
            if local > self.humans {
                return Err("Too many controllers for this recording".into());
            }
            for _ in local..self.humans {
                if lobby::online_add_local_lobby_player(net, blank) == u32::MAX {
                    return Err("Could not bind local seat".into());
                }
            }
            let value = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let mode =
                value.create(|p| ffi::value_as_string(p, ffi::value_at(root, c_text(c"mode"))));
            let slots = ffi::value_at(root, c_text(c"slots"));
            if !lobby::online_restore_lobby_slots(net, slots) {
                return Err("Could not recreate match slots".into());
            }
            let host = ffi::online_lobby_host_player_id(net);
            if !lobby::online_set_lobby_selection(net, mode, story, level, false, host, self.layout)
            {
                return Err("This game mode is not available".into());
            }
            let rules = ffi::value_at(root, c_text(c"rules"));
            if !ffi::value_is_null(rules) {
                ffi::online_restore_game_rules(net, rules);
            } else {
                if self.teams && !lobby::online_set_lobby_force_teams(net, true, host) {
                    return Err("This mode cannot assign teams".into());
                }
                for (name, value) in &self.options {
                    let key = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let ptr = key
                        .create(|p| ffi::init_basic_string_3(p, name.as_ptr().cast_mut().cast()));
                    if !lobby_settings::online_set_mode_setting(net, ptr, *value, host) {
                        return Err(format!("Mode rejected {}={value}", name.to_string_lossy()));
                    }
                }
            }
            if self.honour && !lobby::online_set_lobby_honour_mode(net, true, host) {
                return Err("Unable to apply Honour mode".into());
            }
            if !lobby::start_recorded_room(net, blank, host) {
                return Err("Could not launch match".into());
            }
            if let Some(run) = &self.profile_run {
                // StartLobbyGame resets progression. Assign a common completion ID
                // after that reset and before capturing the entry for the tape.
                let id = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let ptr =
                    id.create(|p| ffi::init_basic_string_3(p, run.as_ptr().cast_mut().cast()));
                crate::online::friendly_progression::friendly_progression_set_saved_profile_run(
                    ptr,
                );
            }
            eprintln!("Started {} with {} command seats", text(mode)?, self.humans);
            Ok(())
        }
    }
}

// Local lobbies have no remote wall clock to follow. Use the command tick
// for the host's mode logic even when the renderer batches several ticks.
// Other threads (including the network worker) always see the real clock.
thread_local! {
    static SIM:std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}
pub(crate) fn local_world(enabled: bool) {
    let _ = orders::sample();
    SIM.set(enabled.then_some(0));
}
pub fn advance(tick: u64) {
    if SIM.get().is_some() {
        SIM.set(Some(tick))
    }
}
pub fn clock_ms() -> Option<f64> {
    SIM.get().map(|tick| tick as f64 * (1000.0 / 120.0))
}
pub(crate) fn current_tick() -> Option<u64> {
    SIM.get()
}

pub mod orders;
pub mod persistence;
pub mod retry;
pub mod views;
pub mod watch;

pub use crate::online::lobby::team_changes::Changes as TeamChanges;

/// # Safety
/// Only read the lobby under the main-thread simulation barrier.
pub unsafe fn team_changes() -> TeamChanges {
    unsafe { TeamChanges::snapshot() }
}

/// Player assignments used by infection, team changes and mode logic.
/// # Safety
/// The caller holds the game's main-thread simulation barrier.
pub unsafe fn assignments() -> std::collections::BTreeMap<i32, i32> {
    unsafe { crate::online::lobby::mode_teams(None) }
}

/// Queue a return only for a host who started in the private waiting room.
/// A joining player returns to the multiplayer menu, where they can rejoin.
pub(crate) unsafe fn home() -> bool {
    unsafe {
        if !SETUP_SLOTS.with_borrow(|s| s.is_some()) {
            return false;
        }
        let net = ffi::online_instance();
        ffi::online_is_local_only_session(net)
            && crate::online::lobby::online_end_lobby_game(
                net,
                ffi::online_lobby_host_player_id(net),
            )
    }
}

/// # Safety
/// The engine calls this after disposing the match scene on the main
/// thread. Only a menu command session may be dismantled here.
pub unsafe fn retire(local: u32) {
    use crate::online::{lobby, online};
    unsafe {
        let net = ffi::online_instance();
        let saved = SETUP_SLOTS.take();
        if !ffi::online_is_local_only_session(net) {
            return;
        }
        if let Some(slots) = saved
            && ffi::online_lobby_waiting(net)
        {
            let host = ffi::online_lobby_host_player_id(net);
            for i in (local..lobby::online_local_lobby_player_count(net)).rev() {
                let id = lobby::online_lobby_player_id_for_local_index(net, i);
                if id == host || !lobby::online_remove_lobby_player(net, id, host) {
                    eprintln!("Unable to release temporary seat {i}");
                    online::stop_multiplayer(net, false);
                    return;
                }
            }
            if read(&slots, |data| {
                Ok(lobby::online_restore_lobby_slots(net, data))
            }) == Ok(true)
            {
                eprintln!("Restored setup with {local} local seats");
                return;
            }
        }
        online::stop_multiplayer(net, false);
    }
}

#[cfg(test)]
mod escort_tests {
    use super::*;

    #[test]
    fn invalid_slot_links_cannot_replace_live_escorts() {
        let old = Escorts::from([(3, 255), (6, 1)]);
        restore_companions(old.clone()).unwrap();
        for bad in [
            Escorts::from([(3, 3)]),
            Escorts::from([(4, 7), (7, 6)]),
            Escorts::from([(1, u32::MAX)]),
            Escorts::from([(u32::MAX, 4)]),
            (0..257).map(|i| (i, 500)).collect(),
        ] {
            assert!(restore_companions(bad).is_err());
            assert_eq!(companions(), old);
        }
        escorts::reset();
    }
}
