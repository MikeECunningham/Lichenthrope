//! Compat/Linux/os_dialogs_linux from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: os_dialogs_linux.cpp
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
#[path = "bindings/os_dialogs_linux.rs"]
mod ffi;

use crate::Ptr;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult as Response, MessageLevel};
use std::ffi::CStr;

pub(crate) unsafe extern "C" fn os_display_error(title: Ptr, contents: Ptr, kind: u32) -> u32 {
    let text = |ptr: Ptr| {
        unsafe { CStr::from_ptr(ptr.cast()) }
            .to_string_lossy()
            .into_owned()
    };
    let title = text(title);
    let description = text(contents);
    let mut message = description.lines().take(20).collect::<Vec<_>>().join("\n");
    if description.lines().nth(20).is_some() {
        message.push_str("\n… See the log for the complete message.")
    }
    let buttons = match kind {
        0 => MessageButtons::YesNoCancelCustom("Continue".into(), "Retry".into(), "Cancel".into()),
        1 => MessageButtons::OkCancel,
        _ => MessageButtons::Ok,
    };
    let old = unsafe {
        let input = ffi::input_instance();
        let old = ffi::input_get_grab_mouse(input);
        ffi::input_set_grab_mouse(input, false);
        ffi::ui_show_cursor(true);
        old
    };
    let reply = MessageDialog::new()
        .set_title(title)
        .set_description(message)
        .set_level(MessageLevel::Error)
        .set_buttons(buttons)
        .show();
    unsafe {
        ffi::input_set_grab_mouse(ffi::input_instance(), old);
        ffi::ui_show_cursor(false);
    }
    match reply {
        Response::Custom(name) if name == "Retry" => 0,
        Response::No if kind == 0 => 0,
        Response::Cancel if kind < 2 => 2,
        Response::Custom(name) if name == "Cancel" => 2,
        _ => 1,
    }
}
