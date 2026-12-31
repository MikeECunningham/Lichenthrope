// Copyright 2022 Wolfire Games LLC
// Modified by Overgrowth Online (crxhvrd). Rust port for Lichenthrope.
// SPDX-License-Identifier: Apache-2.0

//! Frame input from Source/UserInput/input.cpp. The engine enumerates its
//! ordered SDL device and binding maps. Each active device writes the same
//! PlayerInput in sequence, so a second binding can replace a depth without
//! counting a second frame.

use std::ffi::CStr;

#[repr(C)]
#[derive(Default, Debug, PartialEq)]
pub(super) struct Key {
    pub(super) count: i32,
    pub(super) depth_count: i32,
    pub(super) depth: f32,
}

impl Key {
    fn held(&mut self, pressed: bool) -> bool {
        if self.count > 0 {
            return false;
        }
        self.count = self.count.wrapping_neg().wrapping_add(1);
        if pressed {
            self.depth_count = self.depth_count.wrapping_add(1);
        }
        true
    }
}

/// Flip the previous frame's counts. A negative count left at the end of
/// the pass denotes a release. Only menu actions reset on a device change.
pub(super) fn begin(key: &mut Key, action: &[u8], source_changed: bool) {
    if source_changed && action.starts_with(b"menu_") {
        *key = Key::default();
    }
    key.count = key.count.wrapping_neg();
    key.depth = 0.0;
}

pub(super) fn key_down(key: &mut Key) {
    if key.held(true) {
        key.depth = 1.0;
    }
}

pub(super) fn analog(key: &mut Key, depth: f32, threshold: f32) {
    key.held(depth > threshold);
    key.depth = depth;
}

/// Test bridge input is applied last. Its inclusive threshold deliberately
/// differs from the stick threshold. Zero and negative lifetimes do not expire.
pub(super) fn inject(key: &mut Key, depth: f32, threshold: f32, steps: &mut i32) -> bool {
    if depth >= threshold {
        key_down(key);
        key.depth = depth;
    } else if depth > 0.0 {
        key.held(false);
        key.depth = depth;
    }
    if *steps > 0 {
        *steps -= 1;
        return *steps == 0;
    }
    false
}

pub(super) fn mouse(
    x: &mut Key,
    y: &mut Key,
    delta: &mut [i32; 2],
    sensitivity: f32,
    invert_x: bool,
    invert_y: bool,
) {
    x.depth += delta[0] as f32 * sensitivity * if invert_x { -1.0 } else { 1.0 };
    y.depth += delta[1] as f32 * sensitivity * if invert_y { -1.0 } else { 1.0 };
    *delta = [0, 0];
}

pub(super) fn injected_look(x: &mut Key, y: &mut Key, delta: &mut [f32; 2]) {
    x.depth += delta[0];
    y.depth += delta[1];
    *delta = [0.0, 0.0];
}

/// Return the new membership of this key in PlayerInput::held_in_shop.
/// Do not replay held gameplay actions when the shop closes.
pub(super) fn finish(key: &mut Key, action: &[u8], shopping: bool, held: bool) -> bool {
    if key.count < 0 {
        *key = Key::default();
    }
    if !shopping && !held {
        return false;
    }
    let name = action;
    if name == b"quit" || name.starts_with(b"menu_") {
        return held;
    }
    if key.depth <= 0.0 {
        return false;
    }
    if !shopping && held {
        *key = Key::default();
    }
    true
}

// Input::MenuInputSource is checked by the native adapter.
const MOUSE: i32 = 0;
const KEYBOARD: i32 = 1;
const CONTROLLER: i32 = 2;

pub(super) struct Devices {
    pub source: i32,
    pub use_controller: bool,
    pub poll_pad: bool,
    pub gameplay_pad: bool,
    pub keyboard: bool,
    pub shared_menu: bool,
}

pub(super) struct Poll {
    pub source: i32,
    pub keyboard: bool,
    pub share: bool,
    pub controller: i32,
    pub players: u32,
    pub allow: bool,
    pub previous: bool,
    pub max_depth: f32,
}

pub(super) fn devices(poll: Poll) -> Devices {
    let Poll {
        source,
        keyboard,
        share,
        controller,
        players,
        allow,
        previous,
        max_depth,
    } = poll;
    // The latch uses raw input before applying look sensitivity. It is
    // cleared by any accepted keyboard binding in this or a later frame.
    let use_controller = previous || max_depth > 0.5;
    Devices {
        source,
        use_controller,
        poll_pad: allow && (use_controller || players > 1 || source == CONTROLLER),
        gameplay_pad: use_controller || players != 1,
        keyboard,
        shared_menu: controller == 0 && share,
    }
}

pub(super) struct PadAction {
    pub redirect: Option<&'static CStr>,
    pub depth: f32,
    pub accepted: bool,
}

pub(super) fn pad(
    devices: &Devices,
    action: &[u8],
    raw: f32,
    stale: bool,
    sensitivity: f32,
    invert_x: bool,
    invert_y: bool,
) -> PadAction {
    let name = action;
    let allowed = if name.starts_with(b"menu_") {
        devices.source == CONTROLLER && !stale
    } else {
        devices.gameplay_pad
    };
    let redirect = match name {
        b"look_left" if invert_x => Some(c"look_right"),
        b"look_right" if invert_x => Some(c"look_left"),
        b"look_up" if invert_y => Some(c"look_down"),
        b"look_down" if invert_y => Some(c"look_up"),
        _ => None,
    };
    let scale = if name.starts_with(b"look_") {
        sensitivity
    } else {
        1.0
    };
    PadAction {
        redirect,
        depth: raw * scale,
        accepted: devices.poll_pad && allowed && raw != 0.0,
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum KeyFilter {
    Ignore,
    Playing,
    MouseMenu,
    KeyboardMenu,
}

pub(super) fn filter(devices: &Devices, action: &[u8], binding: &[u8]) -> KeyFilter {
    if !action.starts_with(b"menu_") {
        return if devices.keyboard {
            KeyFilter::Playing
        } else {
            KeyFilter::Ignore
        };
    }
    if !devices.keyboard && !devices.shared_menu {
        return KeyFilter::Ignore;
    }
    match (devices.source, binding.starts_with(b"mouse")) {
        (MOUSE, true) => KeyFilter::MouseMenu,
        (KEYBOARD, false) => KeyFilter::KeyboardMenu,
        _ => KeyFilter::Ignore,
    }
}

// ControllerInput::Input values are verified against keyTranslator.h on build.
pub(super) const FIXED_BINDINGS: &[(i32, &CStr)] = &[
    (28, c"menu_scroll_up"),
    (29, c"menu_scroll_down"),
    (19, c"menu_shop_heal"),
    (20, c"menu_shop_ready"),
    (2, c"menu_shop_sell_floor"),
    (3, c"menu_shop_toggle"),
    (19, c"menu_profile_category_prev"),
    (20, c"menu_profile_category_next"),
    (13, c"menu_profile_skin_prev"),
    (14, c"menu_profile_skin_next"),
];

pub(super) struct Binding {
    pub physical: i32,
    pub menu_action: Option<&'static CStr>,
}

/// Signed axis bindings are tested against their physical SDL stick axis,
/// then registered using the original signed input. Menu movement follows
/// user remaps while menu scrolling always uses the physical right stick.
pub(super) fn binding(input: i32, action: &[u8]) -> Binding {
    let physical = match input {
        0..=20 => input,
        22..=29 => 15 + (input - 22) / 2,
        _ => -1,
    };
    let menu_action = match action {
        b"left" => Some(c"menu_stick_left"),
        b"right" => Some(c"menu_stick_right"),
        b"up" => Some(c"menu_stick_up"),
        b"down" => Some(c"menu_stick_down"),
        _ => None,
    };
    Binding {
        physical,
        menu_action,
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "LocalInput",
        analog_and_injected_depth_have_distinct_half_press_rules,
        shop_blocks_held_actions_until_release_but_keeps_menu_input,
        shared_keyboard_can_navigate_player_one_without_controlling_them,
        raw_latch_precedes_sensitivity_and_stale_menu_events_are_ignored,
        one_shot_look_is_added_after_mouse_transform,
        stick_signs_share_physical_axes,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn analog_and_injected_depth_have_distinct_half_press_rules() {
        let mut key = Key::default();
        analog(&mut key, 0.5, 0.5);
        assert_eq!((key.count, key.depth_count), (1, 0));
        // A second device cannot increment a frame twice.
        key_down(&mut key);
        assert_eq!(key.depth, 0.5);
        begin(&mut key, b"jump", false);
        let mut steps = 1;
        assert!(inject(&mut key, 0.5, 0.5, &mut steps));
        assert_eq!((key.count, key.depth_count, steps), (2, 1, 0));
        begin(&mut key, b"jump", false);
        assert!(!finish(&mut key, b"jump", false, false));
        assert_eq!(key, Key::default());
    }

    #[cfg_attr(test, test)]
    fn shop_blocks_held_actions_until_release_but_keeps_menu_input() {
        let mut key = Key::default();
        key_down(&mut key);
        assert!(!finish(&mut key, b"menu_ready", true, false));
        assert!(!finish(&mut key, b"quit", true, false));
        assert!(finish(&mut key, b"jump", true, false));
        begin(&mut key, b"jump", false);
        key_down(&mut key);
        assert!(finish(&mut key, b"jump", false, true));
        assert_eq!(key, Key::default());
        assert!(!finish(&mut key, b"jump", false, true));
    }

    #[cfg_attr(test, test)]
    fn shared_keyboard_can_navigate_player_one_without_controlling_them() {
        let p1 = devices(Poll {
            source: KEYBOARD,
            keyboard: false,
            share: true,
            controller: 0,
            players: 2,
            allow: true,
            previous: false,
            max_depth: 0.0,
        });
        assert_eq!(filter(&p1, b"up", b"w"), KeyFilter::Ignore);
        assert_eq!(filter(&p1, b"menu_up", b"w"), KeyFilter::KeyboardMenu);
        assert_eq!(filter(&p1, b"menu_up", b"mouse0"), KeyFilter::Ignore);
        let mut key = Key::default();
        key_down(&mut key);
        begin(&mut key, b"menu_up", true);
        assert_eq!(key, Key::default());
    }

    #[cfg_attr(test, test)]
    fn raw_latch_precedes_sensitivity_and_stale_menu_events_are_ignored() {
        let idle = devices(Poll {
            source: CONTROLLER,
            keyboard: true,
            share: true,
            controller: 0,
            players: 1,
            allow: true,
            previous: false,
            max_depth: 0.5,
        });
        assert!(!idle.use_controller && idle.poll_pad);
        assert!(!pad(&idle, b"look_up", 0.5, false, 2.0, true, true).accepted);
        assert!(!pad(&idle, b"menu_up", 0.4, true, 2.0, true, true).accepted);
        let active = devices(Poll {
            source: CONTROLLER,
            keyboard: true,
            share: true,
            controller: 0,
            players: 1,
            allow: true,
            previous: false,
            max_depth: 0.51,
        });
        let action = pad(&active, b"look_up", 0.5, true, 2.0, true, true);
        assert!(active.use_controller && action.accepted);
        assert_eq!(action.depth, 1.0);
        // SAFETY: every non-null redirect is a static C string.
        assert_eq!(action.redirect, Some(c"look_down"));
    }

    #[cfg_attr(test, test)]
    fn one_shot_look_is_added_after_mouse_transform() {
        let (mut x, mut y) = (Key::default(), Key::default());
        let mut delta = [12, -8];
        let mut injected = [0.5, -0.5];
        mouse(&mut x, &mut y, &mut delta, 0.25, true, false);
        injected_look(&mut x, &mut y, &mut injected);
        assert_eq!((x.depth, y.depth), (-2.5, -2.5));
        assert_eq!(delta, [0, 0]);
        assert_eq!(injected, [0.0, 0.0]);
    }

    #[cfg_attr(test, test)]
    fn stick_signs_share_physical_axes() {
        for i in 0..4 {
            for sign in 0..2 {
                let b = binding(22 + i * 2 + sign, b"left");
                assert_eq!(b.physical, 15 + i);
                assert!(b.menu_action.is_some());
            }
        }
        assert_eq!(binding(30, b"jump").physical, -1);
        assert!(binding(2, b"jump").menu_action.is_none());
    }
}
