//! GUI/gui from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: gui.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#[path = "bindings/gui.rs"]
mod ffi;
use crate::Ptr;

const GUI_DEBUG_TEXT: usize = 0;
const DEBUG_TEXT_ENTRY_TEXT: usize = 0;
const DEBUG_TEXT_ENTRY_DELETE_TIME: usize = 32;

// GUI::AddDebugText
pub(crate) unsafe extern "C" fn gui_add_debug_text(
    this: Ptr,
    key_value: Ptr,
    text: Ptr,
    lifetime: f32,
) {
    unsafe {
        let debug_text_entry: Ptr = ffi::map_at(this.add(GUI_DEBUG_TEXT), key_value);
        ffi::basic_string_assign(debug_text_entry.add(DEBUG_TEXT_ENTRY_TEXT), text);
        *debug_text_entry
            .add(DEBUG_TEXT_ENTRY_DELETE_TIME)
            .cast::<u32>() = ffi::sdl_ts_get_ticks().wrapping_add((1000_f32 * lifetime) as u32);
    }
}
