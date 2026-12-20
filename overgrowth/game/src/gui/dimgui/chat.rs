//! Ownership of Return while switching between gameplay and the chat editor.
//! Key repeats can look like submission presses. The press that
//! gives the editor focus must never submit that same editor, even when the
//! first few frames after opening it take longer than the repeat delay.
use std::{
    cell::{Cell, RefCell},
    ffi::CString,
};

#[derive(Clone, Copy, Default)]
struct ChatKeys {
    level_started: bool,
    transition: Option<f32>,
    down: bool,
    opening: bool,
    up: bool,
    pressed_again: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Action {
    pub(super) writing: bool,
    pub(super) focus: bool,
    pub(super) mask_enter: bool,
    pub(super) send: bool,
}

impl ChatKeys {
    fn event(&mut self, down: bool) {
        if !down {
            self.up = true;
        } else if self.up {
            self.pressed_again = true;
        }
    }

    fn update(
        &mut self,
        writing: bool,
        level_started: bool,
        now: f32,
        game_enter: bool,
        gui_enter: bool,
    ) -> Action {
        let down = game_enter || gui_enter;
        // A release followed by a new press can occur between two renders.
        // OS repeats are excluded at the event pump. Opening still requires
        // an uncaptured game key, even when chat was previously active.
        let again = std::mem::take(&mut self.pressed_again);
        self.up = false;
        let pressed = (down && !self.down) || (again && writing);
        let released = (!down && self.down) || again;
        self.down = down;
        if self.level_started != level_started {
            self.level_started = level_started;
            self.transition = Some(now);
            self.opening = false;
            return Action::default();
        }
        if released {
            self.opening = false;
        }
        if let Some(start) = self.transition {
            if released || now - start > 0.5 {
                self.transition = None;
            } else {
                return Action::default();
            }
        }
        // Chat can only open from an uncaptured game key. After focus
        // moves to the edit box, only the GUI may see the next press.
        let focus = !writing && pressed && game_enter;
        if focus {
            self.opening = true;
        }
        Action {
            writing: writing || focus,
            focus,
            mask_enter: self.opening,
            send: writing && pressed,
        }
    }
}

thread_local! {
    static DRAFT: RefCell<String> = const { RefCell::new(String::new()) };
    static KEYS: Cell<ChatKeys> = Cell::default();
}

/// Called once per local UI frame. Reset on disconnect so one session never
/// owns the release of the next session's opening key.
pub(super) fn update(writing: bool, level: bool, now: f32, game: bool, gui: bool) -> Action {
    KEYS.with(|slot| {
        let mut keys = slot.get();
        let action = keys.update(writing, level, now, game, gui);
        slot.set(keys);
        action
    })
}

pub(super) fn return_event(down: bool) {
    KEYS.with(|slot| {
        let mut state = slot.get();
        state.event(down);
        slot.set(state);
    });
}

pub(super) fn reset() {
    KEYS.set(ChatKeys::default());
    DRAFT.with_borrow_mut(String::clear);
}

/// The input buffer belongs to the local client, not a process-wide byte
/// array. None means keep editing. An empty message simply closes the editor.
pub(super) fn input(action: Action) -> Option<CString> {
    DRAFT.with_borrow_mut(|draft| {
        if action.focus {
            draft.clear();
        }
        let submitted = crate::gui::controls::with(|ui| {
            if action.focus {
                ui.focus_here(0);
            }
            // Input transitions can arrive between renders. In that case
            // the editor sees a held key, while the chat controller already
            // saw its release and the second press.
            let send = ui.chat_line(draft, action.mask_enter) || action.send;
            if send {
                ui.clear_active();
            }
            send
        });
        submitted.then(|| {
            draft.retain(|c| c != '\0');
            CString::new(std::mem::take(draft)).expect("filtered nul")
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_press_owns_opening_through_slow_frames_and_focus_changes() {
        let mut keys = ChatKeys::default();
        for _ in 0..24 {
            let a = keys.update(false, false, 1., true, true);
            assert!(a.focus && a.writing && a.mask_enter && !a.send);
            for &(time, game, gui) in &[(1.01, true, true), (1.4, true, true), (2., false, true)] {
                let held = keys.update(true, false, time, game, gui);
                assert!(held.writing && held.mask_enter && !held.focus && !held.send);
            }
            let released = keys.update(true, false, 2.01, false, false);
            assert!(released.writing && !released.mask_enter && !released.send);
            assert!(keys.update(true, false, 2.05, false, true).send);
            assert_eq!(
                keys.update(false, false, 2.8, true, true),
                Action::default()
            );
            assert_eq!(
                keys.update(false, false, 2.9, false, false),
                Action::default()
            );
        }
    }

    #[test]
    fn another_text_box_or_a_level_transition_cannot_start_chat() {
        let mut keys = ChatKeys::default();
        assert_eq!(
            keys.update(false, false, 0., false, true),
            Action::default()
        );
        assert_eq!(keys.update(true, true, 0., true, true), Action::default());
        assert_eq!(keys.update(false, true, 0.4, true, true), Action::default());
        assert_eq!(
            keys.update(false, true, 0.4, false, false),
            Action::default()
        );
        assert!(keys.update(false, true, 0.4, true, true).focus);
        assert!(!keys.update(true, true, 0.5, false, false).send);
        assert!(keys.update(true, true, 0.6, true, true).send);
    }

    #[test]
    fn second_press_before_next_draw_is_not_a_repeat() {
        let mut keys = ChatKeys::default();
        keys.event(true);
        assert!(keys.update(false, false, 1., true, true).focus);
        keys.event(false);
        keys.event(true);
        let second = keys.update(true, false, 1.1, true, true);
        assert!(second.send && !second.mask_enter);
        assert!(!keys.update(false, false, 1.2, true, true).focus);
    }

    #[test]
    fn reset_clears_the_pending_chat_draft() {
        DRAFT.with_borrow_mut(|draft| draft.push_str("private draft"));
        reset();
        assert!(DRAFT.with_borrow(String::is_empty));
    }
}
