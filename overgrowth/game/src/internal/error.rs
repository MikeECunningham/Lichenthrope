//! Internal/error from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: error.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This is a simple wrapper for displaying error messages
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
#[path = "bindings/error.rs"]
mod ffi;
use crate::{Ptr, Storage, view};

mod dialogs;
use dialogs::{CONTINUE, Dialogs, Message};
use std::sync::LazyLock;

static DIALOGS: LazyLock<Dialogs> = LazyLock::new(Dialogs::default);

pub(crate) fn register_window() -> dialogs::Session<'static> {
    DIALOGS.start()
}

pub(crate) fn is_main_thread() -> bool {
    DIALOGS.on_owner()
}

const MOD_INSTANCE_ID: usize = 296;
const OK: u32 = 2u32;
const FATAL: u32 = 32u32;
const ER_EXIT: u32 = 2u32;
const RETRY: u32 = 0u32;
const INFO: u32 = 4u32;
const OK_NO_LOG: u32 = 3u32;

// FatalError
crate::variadic::entry!("_Z10FatalErrorPKcS0_z", fatal_error, 2);
pub(crate) unsafe extern "C" fn fatal_error(title: Ptr, fmt: Ptr, variadic_args: Ptr) {
    unsafe {
        let mut storage = [0u8; 1024];
        let err_buf = storage.as_mut_ptr();
        ffi::v_format_string(err_buf, storage.len() as i32, fmt, variadic_args);

        report_fatal(title, err_buf);
    }
}

pub(super) unsafe fn report_fatal(title: Ptr, err_buf: Ptr) {
    unsafe {
        ffi::display_error(title, err_buf, OK);
        {
            crate::logging::Line::new(FATAL, b"__", b"error.cpp", 54)
                .bytes(b"Showing fatal message: ")
                .c_string(title)
                .bytes(b",")
                .c_string(err_buf)
                .newline();
        }
        {
            crate::logging::Line::new(FATAL, b"__", b"error.cpp", 55)
                .bytes(b"Shutting down after fatal error")
                .newline();
        }
        ffi::log_system_flush();
        ffi::exit(1i32);
    }
}

// DisplayFormatError
crate::variadic::entry!(
    "_Z18DisplayFormatError9ErrorTypebPKcS1_z",
    display_format_error,
    4
);
pub(crate) unsafe extern "C" fn display_format_error(
    type_value: u32,
    allow_repetition: bool,
    title: Ptr,
    fmtcontents: Ptr,
    variadic_args: Ptr,
) -> u32 {
    unsafe {
        let mut storage = [0u8; 2048];
        let err_buf = storage.as_mut_ptr();
        ffi::v_format_string(err_buf, storage.len() as i32, fmtcontents, variadic_args);

        ffi::display_error_2(title, err_buf, type_value, allow_repetition)
    }
}

/// Only the engine owner reads the active mod list, config, or window state.
/// Worker requests already own all of the text from their call sites.
unsafe fn active_mods() -> Vec<String> {
    unsafe {
        let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let list = storage.create(|dst| {
            ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
        });
        view::elements::<8>(list)
            .read_slice::<Ptr>()
            .iter()
            .copied()
            .filter(|&m| {
                !m.is_null() && ffi::mod_instance_is_active(m) && !ffi::mod_instance_is_core(m)
            })
            .map(|m| owned_text(ffi::fixed_string_as_const_char(m.add(MOD_INSTANCE_ID))))
            .collect()
    }
}

/// # Safety
/// The caller owns the window thread and the initialized engine.
unsafe fn display(message: Message) -> u32 {
    if unsafe { crate::internal::config::lookup::boolean("no_dialogues") }
        || !DIALOGS.should_show(&message)
    {
        return CONTINUE;
    }
    let mut description = if message.repeat.is_some() {
        dialogs::preface(&unsafe { active_mods() })
    } else {
        String::from("\n")
    };
    description.push_str(&message.contents);
    let response = unsafe { ffi::os_display_error(&message.title, &description, message.kind) };
    let (line, note): (i32, &[u8]) = match response {
        ER_EXIT => (121, b"\"Cancel\" chosen, shutting down program."),
        RETRY => (126, b"\"Retry\" chosen"),
        CONTINUE => (129, b"\"Continue\" chosen"),
        _ => return response,
    };
    crate::logging::Line::new(INFO, b"__", b"error.cpp", line).bytes(note);
    if response == ER_EXIT {
        unsafe {
            ffi::log_system_flush();
            ffi::exit(1);
        }
    }
    response
}

pub(crate) unsafe fn display_last_queued_error() {
    DIALOGS.pump(|message| unsafe { display(message) });
}

unsafe fn owned_text(text: Ptr) -> String {
    if text.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(text.cast()) }
        .to_string_lossy()
        .into_owned()
}

unsafe fn submit(title: Ptr, contents: Ptr, kind: u32, repeat: Option<bool>) -> u32 {
    let message = Message {
        title: unsafe { owned_text(title) },
        contents: unsafe { owned_text(contents) },
        kind,
        repeat,
    };
    DIALOGS.request(message, !crate::job::inside(), |m| unsafe { display(m) })
}

// DisplayError
pub(crate) unsafe extern "C" fn display_error(
    title: Ptr,
    contents: Ptr,
    mut type_value: u32,
    allow_repetition: bool,
) -> u32 {
    unsafe {
        if type_value == OK_NO_LOG {
            type_value = OK;
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"error.cpp", 182)
                    .bytes(b"Displaying message: ")
                    .c_string(title)
                    .bytes(b", ")
                    .c_string(contents)
                    .newline();
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(INFO, b"__", b"error.cpp", 183)
                    .text(tmp_3.create(|dst| {
                        ffi::generate_stacktrace(dst);
                    }))
                    .newline();
            }
        }
        submit(title, contents, type_value, Some(allow_repetition))
    }
}

// DisplayFormatMessage
crate::variadic::entry!("_Z20DisplayFormatMessagePKcS0_z", display_format_message, 2);
pub(crate) unsafe extern "C" fn display_format_message(
    title: Ptr,
    fmtcontents: Ptr,
    variadic_args: Ptr,
) {
    unsafe {
        let mut storage = [0u8; 2048];
        let mess_buf = storage.as_mut_ptr();
        ffi::v_format_string(mess_buf, storage.len() as i32, fmtcontents, variadic_args);

        ffi::display_message(title, mess_buf)
    }
}

// DisplayMessage
pub(crate) unsafe extern "C" fn display_message(title: Ptr, contents: Ptr) {
    unsafe { submit(title, contents, OK, None) };
}
