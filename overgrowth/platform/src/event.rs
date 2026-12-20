// SPDX-License-Identifier: Apache-2.0
//! The viewer, UI and input manager share fixed-size input records.
//! Construct them without unions or reads from uninitialized padding.
#![forbid(unsafe_code)]
use crate::ticks;
pub type Record = [u8; 56];

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Close,
    Focus(bool),
    Resize([i32; 2]),
    Key {
        scan: u32,
        symbol: i32,
        modifiers: u16,
        down: bool,
        repeat: bool,
    },
    Cursor {
        position: [i32; 2],
        delta: [i32; 2],
        buttons: u32,
    },
    Wheel([i32; 2]),
    Button {
        index: u8,
        down: bool,
        clicks: u8,
        position: [i32; 2],
    },
    PadAttached(i32),
    PadRemoved(i32),
    PadAxis {
        id: i32,
        index: u8,
        value: i16,
    },
    PadButton {
        id: i32,
        index: u8,
        down: bool,
    },
}
fn put(out: &mut Record, offset: usize, bytes: impl AsRef<[u8]>) {
    let b = bytes.as_ref();
    out[offset..offset + b.len()].copy_from_slice(b);
}
fn pair(out: &mut Record, offset: usize, p: [i32; 2]) {
    put(out, offset, p[0].to_ne_bytes());
    put(out, offset + 4, p[1].to_ne_bytes());
}
fn header(kind: u32) -> Record {
    let mut out = [0; 56];
    put(&mut out, 0, kind.to_ne_bytes());
    put(&mut out, 4, ticks().to_ne_bytes());
    put(&mut out, 8, 1u32.to_ne_bytes());
    out
}
impl Event {
    pub fn encode(self) -> Record {
        use Event::*;
        let event = match self {
            Close => 0x100,
            Resize(_) | Focus(_) => 0x200,
            Key { down, .. } => {
                if down {
                    0x300
                } else {
                    0x301
                }
            }
            Cursor { .. } => 0x400,
            Button { down, .. } => {
                if down {
                    0x401
                } else {
                    0x402
                }
            }
            Wheel(_) => 0x403,
            PadAxis { .. } => 0x600,
            PadButton { down, .. } => {
                if down {
                    0x603
                } else {
                    0x604
                }
            }
            PadAttached(_) => 0x605,
            PadRemoved(_) => 0x606,
        };
        let mut out = header(event);
        match self {
            Close => {}
            Resize(size) => {
                out[12] = 5;
                pair(&mut out, 16, size);
            }
            Focus(v) => out[12] = if v { 12 } else { 13 },
            Key {
                scan,
                symbol,
                modifiers,
                down,
                repeat,
            } => {
                out[12] = down.into();
                out[13] = repeat.into();
                put(&mut out, 16, scan.to_ne_bytes());
                put(&mut out, 20, symbol.to_ne_bytes());
                put(&mut out, 24, modifiers.to_ne_bytes());
            }
            Cursor {
                position,
                delta,
                buttons,
            } => {
                put(&mut out, 16, buttons.to_ne_bytes());
                pair(&mut out, 20, position);
                pair(&mut out, 28, delta);
            }
            Wheel(delta) => {
                pair(&mut out, 16, delta);
                put(&mut out, 28, (delta[0] as f32).to_ne_bytes());
                put(&mut out, 32, (delta[1] as f32).to_ne_bytes());
            }
            Button {
                index,
                down,
                clicks,
                position,
            } => {
                out[16] = index;
                out[17] = down.into();
                out[18] = clicks;
                pair(&mut out, 20, position);
            }
            PadAttached(i) | PadRemoved(i) => put(&mut out, 8, i.to_ne_bytes()),
            PadAxis { id, index, value } => {
                put(&mut out, 8, id.to_ne_bytes());
                out[12] = index;
                put(&mut out, 16, value.to_ne_bytes());
            }
            PadButton { id, index, down } => {
                put(&mut out, 8, id.to_ne_bytes());
                out[12] = index;
                out[13] = down.into();
            }
        }
        out
    }
}
pub fn text(mut s: &str, mut emit: impl FnMut(Record)) {
    while !s.is_empty() {
        let n = s.floor_char_boundary(31);
        let mut out = header(0x303);
        put(&mut out, 12, &s.as_bytes()[..n]);
        emit(out);
        s = &s[n..];
    }
}
#[test]
fn text_chunks_are_individually_valid_and_terminated() {
    let message = "éè🙂".repeat(100);
    let mut decoded = String::new();
    text(&message, |p| {
        let s = std::ffi::CStr::from_bytes_until_nul(&p[12..44]).unwrap();
        decoded.push_str(s.to_str().unwrap());
    });
    assert_eq!(decoded, message);
}

/// Only events used by the editor, lobby, menus and script text boxes.
/// The encoded record is shared with bridge injection and replay controls.
#[derive(Debug, PartialEq)]
pub enum UiEvent<'a> {
    LostFocus,
    Wheel(i32),
    Button(usize),
    Text(&'a str),
    Key {
        index: Option<usize>,
        down: bool,
        repeat: bool,
        modifiers: u16,
    },
}

/// Compact keyboard symbols without losing the distinct keypad controls.
pub fn menu_key(symbol: i32) -> Option<usize> {
    let index = if symbol > 127 {
        symbol - (1 << 30) - 57 + 123
    } else {
        symbol
    };
    (0..512).contains(&index).then_some(index as usize)
}

pub fn ui_event(bytes: &Record) -> Option<UiEvent<'_>> {
    let word = |at: usize| i32::from_ne_bytes(bytes[at..at + 4].try_into().unwrap());
    Some(match word(0) {
        0x200 if bytes[12] == 13 => UiEvent::LostFocus,
        0x403 => UiEvent::Wheel(word(20)),
        0x401 => UiEvent::Button(match bytes[16] {
            1 => 0,
            3 => 1,
            2 => 2,
            _ => return None,
        }),
        0x303 => {
            let span = &bytes[12..44];
            let count = span.iter().position(|&c| c == 0).unwrap_or(span.len());
            UiEvent::Text(std::str::from_utf8(&span[..count]).ok()?)
        }
        kind @ (0x300 | 0x301) => UiEvent::Key {
            index: menu_key(word(20)),
            down: kind == 0x300,
            repeat: bytes[13] != 0,
            modifiers: u16::from_ne_bytes([bytes[24], bytes[25]]),
        },
        _ => return None,
    })
}

#[test]
fn ui_uses_the_value_at_the_time_of_the_event() {
    let k = Event::Key {
        scan: 88,
        symbol: crate::keys::symbol(88),
        modifiers: 0xc0,
        down: false,
        repeat: false,
    };
    assert_eq!(
        ui_event(&k.encode()),
        Some(UiEvent::Key {
            index: Some(154),
            down: false,
            repeat: false,
            modifiers: 0xc0
        })
    );
    assert_eq!(
        ui_event(&Event::Wheel([0, -3]).encode()),
        Some(UiEvent::Wheel(-3))
    );
    let click = Event::Button {
        index: 3,
        down: true,
        clicks: 1,
        position: [5, 11],
    };
    assert_eq!(ui_event(&click.encode()), Some(UiEvent::Button(1)));
    assert_eq!(
        ui_event(&Event::Focus(false).encode()),
        Some(UiEvent::LostFocus)
    );
    text("éŁ🎲", |record| {
        assert_eq!(ui_event(&record), Some(UiEvent::Text("éŁ🎲")))
    });
    assert_eq!(menu_key(i32::MAX), None);
}
