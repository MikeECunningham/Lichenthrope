//! A thumbnail must describe the last confirmed state, as must its command
//! prefix. Keep the request live until a complete confirmed frame renders.
//! Never rewind the user clicking Save. Only automatic requests come from
//! game logic and need to be captured with the rest of the tick.
use super::super::{REQUESTS, cards};
use super::{ffi, save_file};
use crate::game::savefile;
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
mod inputs;
pub use inputs::History;
use inputs::Selection;

thread_local! {
    static SPECULATIVE: Cell<bool> = const { Cell::new(false) };
    static NEEDS_FRAME: Cell<bool> = const { Cell::new(false) };
    static LEVEL: RefCell<Selection> = RefCell::default();
    static PENDING: RefCell<Option<History>> = const { RefCell::new(None) };
    static CAPTURED: RefCell<Result<History, &'static str>> = RefCell::new(Ok(History::default()));
}

/// Called at the start of a chapter. Some(empty) means a first visit even
/// when the viewer has played the map before. Linked games start fresh on
/// each computer and never send the host's private history.
pub fn begin_level(recorded: Option<&History>) {
    LEVEL.take();
    PENDING.set(recorded.cloned());
    CAPTURED.set(Ok(History::default()));
}

/// Seed the exact key passed to Init and any explicitly declared values.
/// Run after the XML loader has finished and before level hooks run.
pub(crate) unsafe fn initialize_level(scene: Ptr, path: &crate::AssetPath) {
    if !super::active() {
        return;
    }
    let prepare = || unsafe {
        let name = super::text(scene.add(super::super::SCENE_GRAPH_LEVEL_NAME))?;
        let file = save_file();
        let mut selection = Selection::level(name);
        if let Some(history) = PENDING.take() {
            if super::access() == super::Access::Live {
                return Err("Cannot restore recorded level data in a live profile".into());
            }
            if !history.is_empty()
                && matches!(super::access(), super::Access::Host | super::Access::Guest)
            {
                return Err("Linked games do not import private level history".into());
            }
            selection.read_declaration(path)?;
            selection.restore_initial(file, history)?;
        } else if super::access() == super::Access::Live {
            // A large mod save can prevent recording, but should never
            // interrupt a local game when the automatic recorder starts.
            CAPTURED.set(
                selection
                    .read_declaration(path)
                    .and_then(|_| selection.capture(file)),
            );
        }
        LEVEL.set(selection);
        Ok::<_, String>(())
    };
    if let Err(message) = prepare() {
        super::FAILURE.set(Some(message));
    }
}

pub fn take_level_history() -> Result<History, &'static str> {
    CAPTURED.replace(Ok(History::default()))
}

pub(crate) fn observe_read(record: &[u8], key: &[u8], kind: &'static str) {
    use std::io::Write;
    LEVEL.with(|level| {
        if let Ok(mut level) = level.try_borrow_mut()
            && let Some(event) = level.read_event(record, key, kind)
        {
            let _ = writeln!(std::io::stderr().lock(), "Timeline save read {event}");
        }
    });
}

type Ptr = crate::Ptr;
type Callback = unsafe extern "C" fn(Ptr, i32) -> bool;
unsafe extern "C" {
    fn lich_export_script(context: Ptr, id: i32, run: Callback) -> bool;
}

// The script registry and world metadata must both be restored on every
// exit, including a cancelled save. Script globals are isolated per hook.
pub(crate) struct Export {
    _registry: crate::online::session_mods::registry::Export,
    _parameters: crate::scripting::scriptparams::export::Export,
}

/// # Safety
/// Capture is synchronous and confined to the active level's scene thread.
pub(crate) unsafe fn export() -> Option<Export> {
    super::current_tick().map(|_| Export {
        _registry: crate::online::session_mods::registry::Export::begin(),
        _parameters: unsafe { crate::scripting::scriptparams::export::Export::begin() },
    })
}

pub(crate) unsafe fn before_save(context: Ptr, id: i32, run: Callback) -> bool {
    if super::current_tick().is_some() {
        unsafe { lich_export_script(context, id, run) }
    } else {
        unsafe { run(context, id) }
    }
}

pub fn predict(active: bool) {
    SPECULATIVE.set(active);
}

pub fn begin_frame() {
    if !SPECULATIVE.get() {
        NEEDS_FRAME.set(false);
    }
}

pub fn needs_frame() -> bool {
    NEEDS_FRAME.get()
}

pub(crate) fn defer() -> bool {
    if !SPECULATIVE.get() {
        return false;
    }
    NEEDS_FRAME.set(true);
    true
}

#[derive(Default, Serialize, Deserialize)]
pub struct State {
    automatic: bool,
    initial: bool,
    finished: bool,
    arena_round: i32,
    arena_armed: bool,
    queued_write: bool,
    campaign: String,
    levels: Vec<u8>,
    #[serde(default)]
    level: History,
}

/// # Safety
/// The game is loaded, and no script or save callback can run during the visit.
pub unsafe fn snapshot() -> Result<State, &'static str> {
    unsafe {
        let file = save_file();
        let campaign = campaign()?;
        let levels = crate::game::savefile::campaign_records(file, &campaign)
            .map_err(|_| "cannot snapshot campaign records")?;
        Ok(State {
            automatic: REQUESTS.automatic(),
            initial: super::super::INITIAL_SAVE.get(),
            finished: ffi::SURVIVAL_FINISHED.get(),
            arena_round: super::super::ARENA_ROUND.get(),
            arena_armed: ffi::ARENA_ARMED.get(),
            queued_write: crate::game::savefile::queued(file, None),
            campaign,
            levels,
            level: LEVEL.with_borrow(|selection| selection.capture(file))?,
        })
    }
}

unsafe fn campaign() -> Result<String, &'static str> {
    unsafe {
        let story = ffi::engine_get_current_campaign(ffi::engine_instance());
        if story.is_null() {
            return Ok(String::new());
        }
        let id = std::pin::pin!(super::Storage::<32>::new(Some(ffi::drop_basic_string)));
        super::text(id.create(|p| ffi::scriptable_campaign_get_campaign_id(p, story)))
            .map_err(|_| "invalid campaign identifier")
    }
}

/// # Safety
/// Only restore a trusted local checkpoint at the simulation barrier.
pub unsafe fn restore(state: State) -> Result<(), &'static str> {
    unsafe {
        let file = save_file();
        if campaign()? != state.campaign {
            return Err("checkpoint belongs to a different campaign");
        }
        if !state.campaign.is_empty() {
            crate::game::savefile::restore_campaign(file, &state.campaign, &state.levels)?;
        }
        LEVEL.with_borrow(|selection| selection.restore(file, &state.level))?;
        REQUESTS.set(0, state.automatic);
        super::super::INITIAL_SAVE.set(state.initial);
        ffi::SURVIVAL_FINISHED.set(state.finished);
        super::super::ARENA_ROUND.set(state.arena_round);
        ffi::ARENA_ARMED.set(state.arena_armed);
        crate::game::savefile::queued(file, Some(state.queued_write));
    }
    Ok(())
}

/// Compare the current Arena battle and each seat's score even when no
/// actor has moved. Exclude pending save requests, restore data and user
/// campaign unlocks, which are deliberately local to a computer.
///
/// # Safety
/// Read only on the game thread, outside the save and script callbacks.
/// Values are borrowed for one synchronous visit only.
pub unsafe fn arena<E>(mut read: impl FnMut(*mut u8) -> Result<(), E>) -> Result<(i32, bool), E> {
    unsafe {
        read(cards::arena_state())?;
        read(cards::arena_points())?;
        Ok((super::super::ARENA_ROUND.get(), ffi::ARENA_ARMED.get()))
    }
}

/// # Safety
/// Use exclusively during a synchronous game-thread storage visit. The
/// callback may visit each JSON value but must not retain a pointer to it.
pub unsafe fn visit_json<E>(mut visit: impl FnMut(*mut u8) -> Result<(), E>) -> Result<(), E> {
    unsafe {
        visit(cards::arena_state())?;
        visit(cards::arena_points())?;
        visit(cards::arena_restore())?;
        visit(cards::campaign_transition())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_save_holds_one_confirmed_frame() {
        predict(true);
        assert!(!needs_frame());
        assert!(defer());
        begin_frame();
        assert!(needs_frame());
        predict(false);
        assert!(needs_frame());
        assert!(!defer());
        begin_frame();
        assert!(!needs_frame());
    }
}
