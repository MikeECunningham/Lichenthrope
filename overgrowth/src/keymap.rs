//! Source/UserInput/keyTranslator.cpp, Wolfire Games LLC, Apache-2.0.
//! Bindings use physical keys and normalized gamepad controls. Legacy Overgrowth aliases
//! are registered last so config output retains the existing spellings.
use std::{
    collections::BTreeMap,
    ffi::{CStr, CString, c_char},
    sync::OnceLock,
};

#[path = "keymap/aliases.rs"]
mod aliases;
#[derive(Default)]
struct Keys {
    by_code: BTreeMap<i32, CString>,
    by_name: BTreeMap<Vec<u8>, i32>,
}
impl Keys {
    fn add(&mut self, name: &CStr, code: i32) {
        self.by_code.insert(code, name.to_owned());
        self.by_name.insert(name.to_bytes().to_owned(), code);
    }
}
static KEYS: OnceLock<Keys> = OnceLock::new();
const NONE: i32 = 30;
const BUTTONS: [i32; 15] = [0, 1, 2, 3, 9, 10, 8, 11, 12, 13, 14, 4, 6, 7, 5];
use lichenthrope_platform::keys;
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_init_keys() {
    KEYS.get_or_init(|| {
        let mut map = Keys::default();
        for code in aliases::CODES {
            let source = keys::name(code as u32);
            if !source.is_empty() {
                let lower = source.to_bytes_with_nul().to_ascii_lowercase();
                if let Ok(label) = CStr::from_bytes_with_nul(&lower) {
                    map.add(label, code as i32);
                }
            }
        }
        for &(name, code) in aliases::ALIASES {
            map.add(name, code);
        }
        map
    });
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_key_code(name: *const u8, len: usize, missing: i32) -> i32 {
    let text = unsafe { std::slice::from_raw_parts(name, len) };
    KEYS.get()
        .and_then(|keys| keys.by_name.get(&text.to_ascii_lowercase()))
        .copied()
        .unwrap_or(missing)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_key_name(code: i32) -> *const c_char {
    KEYS.get()
        .and_then(|keys| keys.by_code.get(&code))
        .map_or(std::ptr::null(), |s| s.as_ptr())
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_button_to_input(code: i32) -> i32 {
    BUTTONS.get(code as usize).copied().unwrap_or(NONE)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_input_to_button(input: i32) -> i32 {
    BUTTONS
        .iter()
        .position(|&v| v == input)
        .map_or(-1, |i| i as i32)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_axis_to_input(axis: i32) -> i32 {
    if (0..=5).contains(&axis) {
        axis + 15
    } else {
        NONE
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_input_to_axis(input: i32) -> i32 {
    match input {
        15..=20 => input - 15,
        22..=29 => (input - 22) / 2,
        _ => -1,
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_controller_from_name(name: *const c_char) -> i32 {
    if name.is_null() {
        return NONE;
    }
    let text = unsafe { CStr::from_ptr(name) }.to_bytes();
    let button = keys::identify(&keys::BUTTONS, text);
    if button != -1 {
        return lich_button_to_input(button);
    }
    if text.len() < 2 {
        return NONE;
    }
    let sign = match text.last() {
        Some(b'-') => Some(0),
        Some(b'+') => Some(1),
        _ => None,
    };
    let axis = keys::identify(
        &keys::AXES,
        &text[..text.len() - usize::from(sign.is_some())],
    );
    match (axis, sign) {
        (0..=3, Some(offset)) => 22 + axis * 2 + offset,
        _ => lich_axis_to_input(axis),
    }
}
fn label(input: &[u8]) -> &[u8] {
    match input {
        b"lshift" | b"rshift" => b"Shift",
        b"space" => b"Space",
        b"tab" => b"Tab",
        b"q" => b"Q",
        b"e" => b"E",
        b"w" => b"W",
        b"a" => b"A",
        b"s" => b"S",
        b"d" => b"D",
        b"mouse0" => b"Left mouse button",
        b"mouse1" => b"Middle mouse button",
        b"mouse2" => b"Right mouse button",
        _ => input,
    }
}
fn mouse(button: i32) -> String {
    match button {
        0 => "Left mouse".into(),
        1 => "Middle mouse".into(),
        2 => "Right mouse".into(),
        _ => format!("Mouse{button}"),
    }
}
fn mouse_text(s: &[u8]) -> String {
    match s {
        b"mousescrollup" => "scroll up".into(),
        b"mousescrolldown" => "scroll down".into(),
        b"mousescrollleft" => "scroll left".into(),
        b"mousescrollright" => "scroll right".into(),
        _ => {
            let mut tail = s.get(5..).unwrap_or_default().trim_ascii_start();
            let negative = tail.first() == Some(&b'-');
            if negative || tail.first() == Some(&b'+') {
                tail = &tail[1..];
            }
            let value = tail
                .iter()
                .copied()
                .take_while(u8::is_ascii_digit)
                .fold(0i32, |v, d| {
                    v.saturating_mul(10).saturating_add(i32::from(d - b'0'))
                });
            mouse(if negative { -value } else { value })
        }
    }
}
fn localized(code: i32) -> Vec<u8> {
    let name = keys::name(code as u32);
    if !name.is_empty() {
        return name.to_bytes().to_vec();
    }
    KEYS.get()
        .and_then(|keys| keys.by_code.get(&code))
        .map_or_else(Vec::new, |s| s.as_bytes().to_vec())
}
fn controller(input: i32) -> Vec<u8> {
    let button = lich_input_to_button(input);
    let axis = lich_input_to_axis(input);
    let name = keys::BUTTONS
        .get(button as usize)
        .or_else(|| keys::AXES.get(axis as usize))
        .copied()
        .unwrap_or(c"UNKNOWN KEY");
    let mut label = name.to_bytes().to_vec();
    if (22..=29).contains(&input) {
        label.push(if input % 2 == 0 { b'-' } else { b'+' })
    }
    label
}
pub(crate) fn lich_input_label(kind:i32, value:i32, s:&[u8], write:impl FnOnce(&[u8])) {
    match kind {
        0 => write(label(s)),
        1 => write(&localized(value)),
        2 => write(mouse(value).as_bytes()),
        3 => write(mouse_text(s).as_bytes()),
        _ => write(&controller(value)),
    }
}

#[cfg(not(lich_client))]
#[unsafe(export_name = "lich_input_label")]
unsafe extern "C" fn fixture_label(kind:i32,value:i32,text:*const u8,len:usize,ctx:*mut std::ffi::c_void,write:extern "C" fn(*mut std::ffi::c_void,*const c_char,usize)) {
    let bytes = if len==0 { &[] } else { unsafe { std::slice::from_raw_parts(text,len) } };
    lich_input_label(kind,value,bytes,|s|write(ctx,s.as_ptr().cast(),s.len()));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controller_labels_round_trip() {
        for i in (0..=20).chain(22..=29) {
            let label = CString::new(controller(i)).unwrap();
            assert_eq!(
                unsafe { lich_controller_from_name(label.as_ptr()) },
                i,
                "{label:?}"
            );
        }
        let bad = CString::new("!".repeat(4000) + "+").unwrap();
        assert_eq!(unsafe { lich_controller_from_name(bad.as_ptr()) }, NONE);
    }
    #[test]
    fn aliases_and_mouse_names() {
        let mut keys = Keys::default();
        keys.add(c"escape", 41);
        keys.add(c"esc", 41);
        assert_eq!(keys.by_name.get(&b"escape"[..]), Some(&41));
        assert_eq!(keys.by_code[&41].as_bytes(), b"esc");
        assert_eq!(mouse_text(b"mouse14"), "Mouse14");
        assert_eq!(mouse_text(b"mousescrollleft"), "scroll left");
        assert_eq!(label(b"mouse2"), b"Right mouse button");
    }
}
