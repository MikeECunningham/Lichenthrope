//! A thumbnail must describe the last confirmed state, as must its command
//! prefix. Keep the request live until a complete confirmed frame renders.
//! Never rewind the user clicking Save. Only automatic requests come from
//! game logic and need to be captured with the rest of the tick.
use super::super::{REQUESTS, cards};
use super::{ffi, save_file};
use serde::{Deserialize, Serialize};
use std::cell::Cell;

thread_local! {
    static SPECULATIVE: Cell<bool> = const { Cell::new(false) };
    static NEEDS_FRAME: Cell<bool> = const { Cell::new(false) };
}

type Ptr = crate::Ptr;
type Callback = unsafe extern "C" fn(Ptr, i32) -> bool;
unsafe extern "C" {
    fn lich_export_script(context: Ptr, id: i32, run: Callback) -> bool;
}

pub(crate) fn export() -> Option<crate::online::session_mods::registry::Export> {
    super::current_tick().map(|_| crate::online::session_mods::registry::Export::begin())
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
            finished: *ffi::global_survival_finished().cast(),
            arena_round: *ffi::global_arena_round().cast(),
            arena_armed: *ffi::global_arena_armed().cast(),
            queued_write: crate::game::savefile::queued(file, None),
            campaign,
            levels,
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
        REQUESTS.set(0, state.automatic);
        super::super::INITIAL_SAVE.set(state.initial);
        *ffi::global_survival_finished().cast() = state.finished;
        *ffi::global_arena_round().cast() = state.arena_round;
        *ffi::global_arena_armed().cast() = state.arena_armed;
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
        Ok((
            *ffi::global_arena_round().cast::<i32>(),
            *ffi::global_arena_armed().cast::<bool>(),
        ))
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
