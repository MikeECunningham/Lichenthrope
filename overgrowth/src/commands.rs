//! Editor and game key chords from UserInput/keycommands.cpp (Apache-2.0).
//! The keyboard remains owned by SDL. No pointer is retained between calls.
use std::{
    cmp::Reverse,
    ffi::CStr,
    sync::Mutex,
};
const PRESS: i32 = 0;
const HELD: i32 = 1;
const UP: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Event {
    kind: i32,
    left: i32,
    right: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Command {
    display: [u8; 32],
    events: [Event; 4],
    count: i32,
    state: i32,
}
#[path = "commands/labels.rs"]
mod labels;

const COUNT: usize = labels::NAMES.len();
const EMPTY: Command = Command {
    display: [0; 32],
    events: [Event {
        kind: PRESS,
        left: 0,
        right: 0,
    }; 4],
    count: 0,
    state: UP,
};
struct Bindings {
    rows: [Command; COUNT],
    order: [u32; COUNT],
}

// The engine keeps the displayed key label at a stable address. Only
// the SDL owner thread installs bindings or borrows a displayed label.
static BINDINGS: Mutex<Bindings> = Mutex::new(Bindings {
    rows: [EMPTY; COUNT],
    order: [0; COUNT],
});

fn trim(s: &[u8]) -> &[u8] {
    let mut s = s;
    while matches!(s.first(), Some(b' ' | b'\t')) {
        s = &s[1..];
    }
    while matches!(s.last(), Some(b' ' | b'\t')) {
        s = &s[..s.len() - 1];
    }
    s
}

impl Command {
    fn parse(chord: &[u8], lookup: impl Fn(&[u8]) -> Option<i32>) -> Option<Self> {
        let mut cmd = Self {
            state: UP,
            ..Self::default()
        };
        let mut display = vec![];
        for (i, raw) in chord.split(|&b| b == b'+').enumerate() {
            let e = cmd.events.get_mut(i)?;
            if i > 0 {
                display.push(b'+');
            }
            let word = trim(raw);
            let (left, right, label) = match word {
                b"cmd" | b"ctrl" => (224, 228, &b"Ctrl"[..]),
                b"shift" => (225, 229, &b"Shift"[..]),
                b"alt" => (226, 230, &b"Alt"[..]),
                b"" => return None,
                _ => {
                    let key = lookup(word)?;
                    (key, key, word)
                }
            };
            *e = Event {
                left,
                right,
                kind: if left == right { PRESS } else { HELD },
            };
            if label.len() == 1 {
                display.push(label[0].to_ascii_uppercase());
            } else {
                display.extend_from_slice(label);
            }
            cmd.count += 1;
        }
        let n = display.len().min(cmd.display.len() - 1);
        cmd.display[..n].copy_from_slice(&display[..n]);
        Some(cmd)
    }
    fn matches(&self, pressed: Option<i32>, down: impl Fn(i32) -> bool) -> bool {
        self.count > 0
            && self.events[..self.count as usize].iter().all(|e| {
                if let (PRESS, Some(sc)) = (e.kind, pressed) {
                    return e.left == sc || e.right == sc;
                }
                let held = down(e.left) || (e.left != e.right && down(e.right));
                if e.kind == UP { !held } else { held }
            })
    }
}

#[cfg(not(lich_client))]
mod fixture {
    use std::ffi::{c_char, c_void, CStr};
    type Lookup = extern "C" fn(*const u8, usize) -> i32;
    type Down = extern "C" fn(*const c_void, i32) -> bool;
    #[unsafe(no_mangle)]
    unsafe extern "C" fn lich_chord_bind(line:*const c_char, lookup:Lookup)->i32 {
        super::lich_chord_bind(unsafe { CStr::from_ptr(line) }, |s| lookup(s.as_ptr(), s.len()))
    }
    #[unsafe(no_mangle)]
    extern "C" fn lich_chord_press(sc:i32, keys:*const c_void, down:Down) {
        super::lich_chord_press(sc, |key| down(keys,key))
    }
    #[unsafe(no_mangle)]
    extern "C" fn lich_chord_check(label:i32, pressed:bool, modes:u32, mask:u32,keys:*const c_void,down:Down)->bool{
        super::lich_chord_check(label, pressed, modes, mask, |key| down(keys,key))
    }
}

pub(crate) fn lich_chord_bind(line: &CStr, lookup: impl Fn(&[u8]) -> i32) -> i32 {
    let bytes = line.to_bytes();
    let Some(split) = bytes.iter().position(|&b| b == b':') else {
        return 0;
    };
    let name = trim(&bytes[split + 1..]);
    let Some(label) = labels::NAMES
        .iter()
        .position(|&candidate| candidate == name)
    else {
        return 0;
    };
    let Some(mut fresh) = Command::parse(&bytes[..split], |s| {
        let sc = lookup(s);
        (sc >= 0).then_some(sc)
    }) else {
        return -1;
    };
    let mut bindings = BINDINGS.lock().unwrap();
    let slot = &mut bindings.rows[label];
    fresh.state = slot.state;
    *slot = fresh;
    1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_chord_order() {
    let Bindings { rows, order } = &mut *BINDINGS.lock().unwrap();
    sort_commands(rows, order);
}

fn sort_commands(rows: &[Command], ids: &mut [u32]) {
    for (i, id) in ids.iter_mut().enumerate() {
        *id = i as u32;
    }
    ids.sort_by_key(|&id| Reverse(rows[id as usize].count));
}

fn press(rows: &mut [Command], order: &[u32], sc: i32, down: impl Fn(i32) -> bool) {
    let mut length = 0;
    for &id in order {
        let cmd = &mut rows[id as usize];
        if cmd.count < length || cmd.count == 0 {
            break;
        }
        if cmd.matches(Some(sc), &down) {
            length = cmd.count;
            cmd.state = PRESS;
        }
    }
}
pub(crate) fn lich_chord_press(sc: i32, down: impl Fn(i32)->bool) {
    // Down performs a read-only keyboard query. Only press state is
    // written, leaving the command order and display text untouched.
    let Bindings { rows, order } = &mut *BINDINGS.lock().unwrap();
    press(rows, order, sc, down);
}

pub(crate) fn lich_chord_check(
    label: i32,
    pressed: bool,
    modes: u32,
    mask: u32,
    down: impl Fn(i32)->bool,
) -> bool {
    if modes & mask == 0 {
        return false;
    }
    let Some(&cmd) = BINDINGS.lock().unwrap().rows.get(label as usize) else {
        return false;
    };
    cmd.count > 0
        && if pressed {
            cmd.state == PRESS
        } else {
            cmd.matches(None, down)
        }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_chord_clear(initialize: bool) {
    let mut bindings = BINDINGS.lock().unwrap();
    for cmd in &mut bindings.rows {
        if initialize {
            cmd.count = 0;
        } else {
            cmd.state = UP;
        }
    }
}

/// As with the original GetDisplayText, the caller must finish reading the
/// borrowed string before rebinding a command. Storage itself never moves.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_chord_display(label: i32) -> *const u8 {
    BINDINGS
        .lock()
        .unwrap()
        .rows
        .get(label as usize)
        .map_or(c"".as_ptr().cast(), |cmd| cmd.display.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bind(s: &[u8]) -> Command {
        Command::parse(s, |key| (key == b"z").then_some(29)).unwrap()
    }
    #[test]
    fn chord_precedence_and_aliases() {
        let mut commands = [
            bind(b"z"),
            bind(b"cmd + z"),
            bind(b"ctrl+shift+z"),
            bind(b"shift+ctrl+z"),
        ];
        let mut order = [0; 4];
        sort_commands(&commands, &mut order);
        assert_eq!(order, [2, 3, 1, 0]);
        press(&mut commands, &order, 29, |k| matches!(k, 228 | 225));
        assert_eq!(
            commands.each_ref().map(|cmd| cmd.state),
            [UP, UP, PRESS, PRESS]
        );
        assert_eq!(&commands[2].display[..13], b"Ctrl+Shift+Z\0");
        assert!(commands[1].matches(None, |k| matches!(k, 29 | 224)));
        assert!(!commands[1].matches(None, |k| k == 29));
    }
    #[test]
    fn reject_empty_or_oversize_chords_and_keep_display_terminated() {
        for name in ["", "++", "z+", "cmd+alt+shift+ctrl+z"] {
            assert!(Command::parse(name.as_bytes(), |_| Some(29)).is_none());
        }
        let cmd = Command::parse(&[b'x'; 128], |_| Some(27)).unwrap();
        assert_eq!(cmd.display[31], 0);
    }
}
