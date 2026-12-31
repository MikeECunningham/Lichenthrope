//! The panel belongs to one physical input. Only menu focus and verified
//! purchases enter the timeline. The game keeps simulating while it is open.
use std::{cell::RefCell, collections::BTreeMap};

#[derive(Default)]
struct Panel {
    input: i32,
    keyboard: bool,
    down: bool,
    open: bool,
    present: bool,
}

thread_local! {
    static PANELS: RefCell<BTreeMap<u32, Panel>> = const { RefCell::new(BTreeMap::new()) };
}

pub(super) fn start(intermission: bool) -> bool {
    PANELS.with_borrow_mut(|panels| {
        for p in panels.values_mut() {
            p.present = false;
            p.open &= !intermission;
        }
        panels.values().any(|p| p.open)
    })
}

pub(super) fn finish() {
    PANELS.with_borrow_mut(|panels| panels.retain(|_, p| p.present));
}

pub(super) fn clear() {
    PANELS.with_borrow_mut(BTreeMap::clear);
}

pub(super) fn update(actor: u32, input: i32, keyboard: bool, down: bool, playing: bool, accept: bool) -> bool {
    PANELS.with_borrow_mut(|panels| {
        let panel = panels.entry(actor).or_default();
        panel.present = true;
        panel.open &= playing && panel.input == input;
        panel.input = input;
        panel.keyboard = keyboard;
        if playing && accept && down && !panel.down {
            panel.open = !panel.open;
        }
        panel.down = down;
        panel.open
    })
}

pub(crate) fn shopping(input: i32) -> bool {
    PANELS.with_borrow(|panels| panels.values().any(|p| p.input == input && p.open))
}

pub(crate) fn keyboard() -> bool {
    PANELS.with_borrow(|panels| panels.values().any(|p| p.keyboard && p.open))
}

pub(crate) fn close(input: i32) -> bool {
    PANELS.with_borrow_mut(|panels| {
        if let Some(p) = panels.values_mut().find(|p| p.open && p.input == input) {
            p.open = false;
            return true;
        }
        false
    })
}

pub(super) fn dismiss(actor: u32) {
    PANELS.with_borrow_mut(|panels| {
        if let Some(p) = panels.get_mut(&actor) {
            p.open = false;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_toggle_cannot_leak_out_of_chat_or_reopen_and_focus_is_local() {
        clear();
        assert!(!update(13, 2, false, true, true, false));
        assert!(!update(13, 2, false, true, true, true));
        assert!(!update(13, 2, false, false, true, true));
        assert!(update(13, 2, false, true, true, true));
        assert!(shopping(2) && !shopping(0) && !keyboard());
        assert!(update(1, 0, true, true, true, true));
        assert!(keyboard() && close(0));
        assert!(!update(1, 0, true, true, true, true));
        assert!(shopping(2) && !keyboard());
        assert!(start(false));
        finish();
        assert!(!shopping(2));
    }
}
