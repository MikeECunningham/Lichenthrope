//! UserInput/keyTranslator from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: keyTranslator.cpp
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
#[path = "bindings/key_translator.rs"]
mod ffi;
use crate::{Ptr, view};

const SDL_SCANCODE_SYSREQ: u32 = 154;

pub(crate) unsafe extern "C" fn init_key_translator() {
    ffi::lich_init_keys()
}

// Labels borrow the current binding or a short-lived localized string.
unsafe fn binding_label(out: Ptr, kind: i32, value: i32, text: Option<Ptr>) -> Ptr {
    unsafe {
        let bytes = text.map(|p| crate::text::bytes(p)).unwrap_or_default();
        ffi::lich_input_label(kind, value, bytes, |s| {
            crate::text::from_bytes(out, s.as_ptr().cast_mut(), s.len() as u64);
        });
    }
    out
}

// StringToSDLScancode
pub(crate) unsafe extern "C" fn string_to_sdl_scancode(s: Ptr) -> u32 {
    unsafe {
        ffi::lich_key_code(
            view::characters(s).first,
            view::characters(s).len() as usize,
            SDL_SCANCODE_SYSREQ as i32,
        ) as u32
    }
}

// SDLScancodeToString
pub(crate) unsafe extern "C" fn sdl_scancode_to_string(key_value: u32) -> Ptr {
    ffi::lich_key_name(key_value as i32).cast_mut().cast()
}

// SDLKeycodeToString
pub(crate) unsafe extern "C" fn sdl_keycode_to_string(keycode: i32) -> Ptr {
    ffi::lich_key_name(ffi::sdl_get_scancode_from_key(keycode) as i32).cast_mut().cast()
}

// StringFromInput
pub(crate) unsafe extern "C" fn string_from_input(output: Ptr, s: Ptr) -> Ptr {
    unsafe { binding_label(output, 0i32, 0i32, Some(s)) }
}

// SDLLocaleAdjustedStringFromScancode
pub(crate) unsafe extern "C" fn sdl_locale_adjusted_string_from_scancode(
    output: Ptr,
    code: u32,
) -> Ptr {
    unsafe { binding_label(output, 1i32, code as i32, None) }
}

// StringFromMouseButton
pub(crate) unsafe extern "C" fn string_from_mouse_button(output: Ptr, button: i32) -> Ptr {
    unsafe { binding_label(output, 2i32, button, None) }
}

// StringFromMouseString
pub(crate) unsafe extern "C" fn string_from_mouse_string(output: Ptr, text: Ptr) -> Ptr {
    unsafe { binding_label(output, 3i32, 0i32, Some(text)) }
}

// StringFromControllerInput
pub(crate) unsafe extern "C" fn string_from_controller_input(output: Ptr, input: u32) -> Ptr {
    unsafe { binding_label(output, 4i32, input as i32, None) }
}

// SDLControllerButtonToController
pub(crate) unsafe extern "C" fn sdl_controller_button_to_controller(code: i32) -> u32 {
    ffi::lich_button_to_input(code) as u32
}

// SDLControllerAxisToController
pub(crate) unsafe extern "C" fn sdl_controller_axis_to_controller(code: i32) -> u32 {
    ffi::lich_axis_to_input(code) as u32
}

// SDLStringToController
pub(crate) unsafe extern "C" fn sdl_string_to_controller(name: Ptr) -> u32 {
    unsafe { ffi::lich_controller_from_name(name.cast()) as u32 }
}
