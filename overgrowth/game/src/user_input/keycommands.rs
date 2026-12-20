//! UserInput/keycommands from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: keycommands.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/keycommands.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const KIMF_ANY: u32 = 268435455u32;
const SDL_SCANCODE_SYSREQ: u32 = 154u32;
const K_NUM_LABELS: u32 = 52u32;
const WARNING: u32 = 8u32;

// (anonymous namespace)::Down
pub(crate) unsafe extern "C" fn anonymous_namespace_down(keys: Ptr, sc: i32) -> bool {
    unsafe { ffi::keyboard_is_scancode_down(keys, sc as u32, KIMF_ANY) }
}

// (anonymous namespace)::KeyCode
pub(crate) unsafe extern "C" fn anonymous_namespace_key_code(s: Ptr, n: u64) -> i32 {
    unsafe {
        let key_value: u32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::string_to_sdl_scancode(tmp.create(|dst| {
                ffi::init_basic_string(dst, s, n);
            }))
        };
        if (key_value as i32) == (SDL_SCANCODE_SYSREQ as i32) {
            1i32.wrapping_neg()
        } else {
            key_value as i32
        }
    }
}

// KeyCommand::Initialize
pub(crate) unsafe extern "C" fn key_command_initialize() {
    unsafe { ffi::clear(true) }
}

pub(crate) unsafe extern "C" fn key_command_finalize_bindings() {
    unsafe { ffi::order() }
}

pub(crate) unsafe extern "C" fn key_command_bind_string(bind: Ptr) {
    unsafe {
        let status = ffi::bind(bind, anonymous_namespace_key_code);
        if status < 0i32 {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Invalid key binding: %s"), bind);
        }
        if status == 0i32 {
            {
                crate::logging::Line::new(WARNING, b"__", b"keycommands.cpp", 123)
                    .bytes(b"Unrecognized binding ")
                    .c_string(bind)
                    .newline();
            }
        }
    }
}

// SDL passes a 16-byte SDL_Keysym by value. Native and scripted event
// dispatch share the same single-key entry point.
#[repr(C)]
pub(crate) struct Keysym {
    scancode: i32,
    symbol: i32,
    modifiers: u16,
    unused: std::mem::MaybeUninit<u32>,
}
const _: () = assert!(size_of::<Keysym>() == 16);

pub(crate) unsafe fn key_command_handle_key_down_event(keyboard: Ptr, key: Ptr) {
    unsafe { ffi::press(key.cast::<i32>().read(), keyboard, anonymous_namespace_down) }
}

unsafe fn check(keyboard: Ptr, label: i32, pressed: bool, modes: u32) -> bool {
    unsafe {
        (0..K_NUM_LABELS as i32).contains(&label)
            && ffi::check(
                label,
                pressed,
                ffi::keyboard_get_modes(keyboard),
                modes,
                keyboard,
                anonymous_namespace_down,
            )
    }
}

pub(crate) unsafe extern "C" fn key_command_check_pressed(
    keyboard: Ptr,
    label: i32,
    modes: u32,
) -> bool {
    unsafe { check(keyboard, label, true, modes) }
}

pub(crate) unsafe extern "C" fn key_command_check_down(
    keyboard: Ptr,
    label: i32,
    modes: u32,
) -> bool {
    unsafe { check(keyboard, label, false, modes) }
}

pub(crate) unsafe extern "C" fn key_command_get_display_text(label: i32) -> Ptr {
    unsafe { ffi::display(label) }
}

pub(crate) unsafe extern "C" fn key_command_clear_key_presses() {
    unsafe { ffi::clear(false) }
}
