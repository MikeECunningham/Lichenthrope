// Copyright 2022 Wolfire Games LLC
// Modified by Overgrowth Online (crxhvrd). Rust port for Lichenthrope.
// SPDX-License-Identifier: Apache-2.0

//! Device transitions from UserInput/{joystick,keyboard,mouse}.cpp. The desktop
//! supplies key names and timestamps. Only the initialized prefix of each
//! history may be read. Clipped histories keep the most recent 16 presses.

#[repr(C)]
pub(super) struct KeyPress {
    serial: u16,
    code: u32,
    scan: u32,
    modifiers: u16,
}
#[repr(C)]
pub(super) struct Button {
    serial: u16,
    button: i32,
}
#[repr(C)]
pub(super) struct PadPress {
    serial: u32,
    axis: i32,
    depth: f32,
}

// SAFETY: the adapters lend an exclusive 16-slot array of C records, with
// count initialized slots up front. There is no C++ ownership in a record.
unsafe fn push<T>(records: *mut T, count: &mut usize, record: T) {
    if *count >= 16 {
        unsafe { std::ptr::copy(records.add(1), records, 15) };
        *count = 15;
    }
    unsafe { records.add(*count).write(record) };
    *count += 1;
}

fn next(serial: &mut u16) -> u16 {
    let id = *serial;
    *serial = serial.wrapping_add(1);
    id
}

pub(super) unsafe fn key_record(
    records: *mut KeyPress,
    count: &mut usize,
    id: &mut u16,
    code: u32,
    scan: u32,
    modifiers: u16,
) {
    let press = KeyPress {
        serial: next(id),
        code,
        scan,
        modifiers,
    };
    unsafe { push(records, count, press) }
}

pub(super) unsafe fn mouse_record(
    records: *mut Button,
    count: &mut usize,
    id: &mut u16,
    which: i32,
) {
    let press = Button {
        serial: next(id),
        button: which.wrapping_sub(1),
    };
    unsafe { push(records, count, press) }
}

pub(super) unsafe fn pad_record(
    records: *mut PadPress,
    count: &mut usize,
    serial: u32,
    axis: i32,
    depth: f32,
) {
    unsafe {
        push(
            records,
            count,
            PadPress {
                serial,
                axis,
                depth,
            },
        )
    }
}

pub(super) fn pad_depth(value: f32, deadzone: f32) -> f32 {
    let edge = (32767.0 * deadzone).min(32000.0);
    if value < edge && value > -edge {
        return 0.0;
    }
    let fraction = (value - edge) / (32767.0 - edge);
    (fraction * fraction).clamp(-1.0, 1.0)
}

pub(super) fn pad_change(
    axis: i32,
    value: f32,
    deadzone: f32,
    latched: &mut bool,
    serial: &mut u64,
    last: &mut u64,
    depth: &mut f32,
) -> bool {
    // The two raw stick axes have already been split by the input adapter.
    // Keep the gap between press and release so a stick cannot reclaim a menu.
    *depth = match axis {
        19 | 20 | 22..=29 => pad_depth(value.abs(), deadzone),
        _ => value,
    };
    let pressed = *depth > 0.5 && !*latched;
    if pressed {
        *latched = true;
        *serial = serial.wrapping_add(1);
        *last = *serial;
    } else if *depth < 0.25 {
        *latched = false;
    }
    pressed
}

pub(super) fn mouse_frame(
    double: &mut [bool; 11],
    down: &mut [i32; 11],
    delta: &mut [i32; 2],
    wheel_x: &mut i32,
    wheel_y: &mut i32,
) {
    double.fill(false);
    for value in down {
        if *value == 1 {
            *value = 2;
        }
    }
    *delta = [0; 2];
    *wheel_x = 0;
    *wheel_y = 0;
}

pub(super) fn mouse_change(
    press: bool,
    now: u32,
    double: &mut bool,
    down: &mut i32,
    first: &mut i32,
    clicks: &mut i32,
) {
    if !press {
        *down = 0;
        *double = false;
        return;
    }
    *down = down.wrapping_add(1);
    if *down != 1 {
        return;
    }
    // Millisecond timestamps wrap about every 50 days.
    *clicks = if now.wrapping_sub(*first as u32) as i32 > 300 {
        1
    } else {
        clicks.wrapping_add(1)
    };
    if *clicks == 1 {
        *first = now as i32;
    } else if *clicks == 2 {
        *double = true;
        *clicks = 0;
    }
}

pub(super) fn pointer_position(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    target_x: f32,
    target_y: f32,
    out: &mut [f32; 2],
) -> bool {
    if width <= 0 || height <= 0 {
        return false;
    }
    *out = [
        x as f32 * target_x / width as f32,
        y as f32 * target_y / height as f32,
    ];
    true
}

const SCAN: i32 = 1 << 30;

fn printable(code: i32, name: u8, shift: bool) -> Option<(bool, u8)> {
    if name != 0 {
        const SYMBOLS: &[u8] = b"1234567890\x60-=[]\\;',./";
        const SHIFT: &[u8] = b"!@#$%^&*()~_+{}|:\"<>?";
        let c = if shift {
            SYMBOLS
                .iter()
                .position(|&c| c == name)
                .map_or_else(|| name.to_ascii_uppercase(), |i| SHIFT[i])
        } else {
            name
        };
        return Some((c == b'\\', c));
    }
    // The legacy UI key queue escapes edits and movement with a backslash.
    // Keypad scancodes are contiguous starting with divide.
    match code {
        32 => Some((false, b' ')),
        8 => Some((true, b'<')),
        127 => Some((true, b'>')),
        13 => Some((true, b'n')),
        _ => match code.checked_sub(SCAN)? {
            79..=82 => Some((true, b"dasw"[(code - SCAN - 79) as usize])),
            84..=87 => Some((false, b"/*-+"[(code - SCAN - 84) as usize])),
            89..=99 => Some((false, b"1234567890."[(code - SCAN - 89) as usize])),
            103 => Some((false, b'=')),
            _ => None,
        },
    }
}

pub(super) fn key_text(queue: &mut [u8; 256], len: &mut i32, code: i32, name: u8, shift: bool) {
    let Some((escaped, byte)) = printable(code, name, shift) else {
        return;
    };
    if !(0..250).contains(len) {
        return;
    }
    if escaped {
        queue[*len as usize] = b'\\';
        *len += 1;
    }
    queue[*len as usize] = byte;
    *len += 1;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Status {
    down: bool,
    pressed: bool,
    menu: bool,
}

pub(super) fn key_event(state: &mut Status, down: bool, menu: bool, delay: &mut f32) {
    if down {
        if !state.down {
            state.menu = menu;
            state.pressed = true;
        }
        *delay = 0.6;
    }
    state.down = down;
}

pub(super) fn key_repeat(held: bool, delay: &mut f32, step: f32) -> u32 {
    if !held || !step.is_finite() {
        return 0;
    }
    *delay -= step;
    let mut count = 0;
    while *delay < 0.0 && count < 250 {
        count += 1;
        *delay += 0.05;
    }
    // A stalled frame can exceed the text buffer's entire capacity. Consume
    // that elapsed time without spending minutes in an unbounded frame loop.
    if *delay < 0.0 {
        *delay = delay.rem_euclid(0.05);
    }
    count
}

pub(super) struct Query {
    pub mode: u32,
    pub request: u32,
    pub key: i32,
    pub combo: i32,
    pub raw: bool,
    pub edge: bool,
}

pub(super) fn key_query(
    q: Query,
    lookup: impl Fn(i32) -> Option<Status>,
    scan: impl Fn(i32) -> i32,
) -> bool {
    let Query {
        mode,
        request,
        key,
        combo,
        raw,
        edge,
    } = q;
    let visible = mode & request != 0;
    let check = |which, pressed| {
        // SAFETY: lookup returns null or an immutable map element that stays
        // valid while the state is borrowed. No query inserts missing keys.
        let Some(s) = lookup(which) else {
            return false;
        };
        (if pressed { s.pressed } else { s.down }) && !(request == 2 && s.menu)
    };
    let down = |code| {
        visible
            && match code {
                1000..=1003 => {
                    let left = 224 + [0, 1, 3, 2][(code - 1000) as usize];
                    check(scan(SCAN | left), false) || check(scan(SCAN | (left + 4)), false)
                }
                _ => check(scan(code), false),
            }
    };
    if combo & 0x01000000 != 0 && !down(1000)
        || combo & 0x10000000 != 0 && !down(1001)
        || combo & 0x00100000 != 0 && !down(1002)
    {
        return false;
    }
    // Original raw level polling bypasses the mode mask, unlike edge reads.
    if raw {
        (!edge || visible) && check(key, edge)
    } else if edge {
        visible && check(scan(key), true)
    } else {
        down(key)
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Devices",
        stick_requires_return_to_neutral,
        click_threshold_crosses_timer_wrap,
        queue_escapes_stay_whole_at_capacity,
        press_origin_is_preserved_until_release,
        quick_taps_latch_an_edge_without_leaking_menu_input_to_play,
        keypad_digits_use_the_same_text_queue_as_the_main_keyboard,
        repeat_delay_consumes_a_stall_without_unbounded_catchup,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn stick_requires_return_to_neutral() {
        let (mut held, mut serial, mut last, mut depth) = (false, 0, 0, 0.0);
        for (value, press) in [
            (1.0, true),
            (0.4, false),
            (0.51, false),
            (0.24, false),
            (0.51, true),
        ] {
            assert_eq!(
                pad_change(0, value, 0.1, &mut held, &mut serial, &mut last, &mut depth),
                press
            );
        }
        assert_eq!((last, serial), (2, 2));
    }
    #[cfg_attr(test, test)]
    fn click_threshold_crosses_timer_wrap() {
        for (elapsed, twice) in [(300, true), (301, false)] {
            let (mut down, mut double, mut first, mut clicks) = (0, false, 0, 0);
            let start = u32::MAX - 40;
            for (time, pressed) in [
                (start, true),
                (start, false),
                (start.wrapping_add(elapsed), true),
            ] {
                mouse_change(
                    pressed,
                    time,
                    &mut double,
                    &mut down,
                    &mut first,
                    &mut clicks,
                );
            }
            assert_eq!(double, twice);
        }
    }
    #[cfg_attr(test, test)]
    fn queue_escapes_stay_whole_at_capacity() {
        let mut buf = [0; 256];
        let mut n = 249;
        key_text(&mut buf, &mut n, 8, 0, false);
        key_text(&mut buf, &mut n, 13, 0, false);
        assert_eq!(&buf[249..252], b"\\<\0");
        assert_eq!(n, 251);
    }
    #[cfg_attr(test, test)]
    fn press_origin_is_preserved_until_release() {
        let mut s = Status {
            down: false,
            pressed: false,
            menu: false,
        };
        let mut delay = 0.;
        for (down, menu) in [(true, true), (true, false), (false, false), (true, false)] {
            key_event(&mut s, down, menu, &mut delay);
            if down && !s.pressed {
                panic!();
            }
            if !down {
                s.pressed = false;
            }
        }
        assert!(s.down && s.pressed && !s.menu);
    }

    #[cfg_attr(test, test)]
    fn quick_taps_latch_an_edge_without_leaking_menu_input_to_play() {
        let mut state = Status::default();
        let mut delay = 0.;
        key_event(&mut state, true, true, &mut delay);
        key_event(&mut state, false, false, &mut delay);
        let test = |mode, request, raw, edge| {
            key_query(
                Query {
                    mode,
                    request,
                    key: 41,
                    combo: 0,
                    raw,
                    edge,
                },
                |sc| (sc == 41).then_some(state),
                |code| code,
            )
        };
        assert!(test(3, 3, true, true));
        assert!(test(3, 3, false, true));
        assert!(!test(3, 3, false, false));
        assert!(!test(3, 2, true, true));
        assert!(!test(1, 2, false, true));
    }

    #[cfg_attr(test, test)]
    fn keypad_digits_use_the_same_text_queue_as_the_main_keyboard() {
        let mut queue = [0; 256];
        let mut used = 0;
        for scan in 89..=99 {
            key_text(&mut queue, &mut used, SCAN | scan, 0, false);
        }
        assert_eq!(&queue[..used as usize], b"1234567890.");
    }

    #[cfg_attr(test, test)]
    fn repeat_delay_consumes_a_stall_without_unbounded_catchup() {
        let mut delay = 0.6;
        assert_eq!(key_repeat(true, &mut delay, 36000.), 250);
        assert!((0.0..=0.05).contains(&delay));
        assert_eq!(key_repeat(true, &mut delay, 0.), 0);
    }
}

// gilrs normalizes every controller to fixed physical axes and buttons.
// The script facing record still contains three 32-bit words.
pub(crate) unsafe fn axis_binding(out: crate::Ptr, _: crate::Ptr, index: i32) {
    let binding = if (index as usize) < lichenthrope_platform::pads::AXIS_COUNT {
        [2, index, 0]
    } else {
        [0; 3]
    };
    unsafe { out.cast::<[i32; 3]>().write_unaligned(binding) }
}
pub(crate) unsafe fn button_binding(out: crate::Ptr, _: crate::Ptr, index: i32) {
    let binding = if (index as usize) < lichenthrope_platform::pads::BUTTON_COUNT {
        [1, index, 0]
    } else {
        [0; 3]
    };
    unsafe { out.cast::<[i32; 3]>().write_unaligned(binding) }
}
