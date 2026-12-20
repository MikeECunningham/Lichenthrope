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
use crate::{Ptr, Storage, c_text, view};

const ERROR_DISPLAY_ID: usize = 0;
const ERROR_DISPLAY_TYPE: usize = 104;
const ERROR_DISPLAY_PRETEXT: usize = 40;
const ERROR_DISPLAY_CONTENTS: usize = 72;
const ERROR_DISPLAY_TITLE: usize = 8;
const MOD_INSTANCE_ID: usize = 296;
const OK: u32 = 2u32;
const FATAL: u32 = 32u32;
const CONTINUE_VALUE: u32 = 1u32;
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

// DisplayLastQueuedError
pub(crate) unsafe extern "C" fn display_last_queued_error() -> u32 {
    unsafe {
        let mut response: u32 = CONTINUE_VALUE;
        ffi::mutex_lock(ffi::global_display_last_queued_error_mutex());
        let ed_storage = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_error_display)));
        let ed = ed_storage.create(|dst| {
            ffi::init_error_display(dst);
        });
        *ed.add(ERROR_DISPLAY_ID).cast::<i32>() = 0i32;
        *ed.add(ERROR_DISPLAY_TYPE).cast::<u32>() = OK;
        let mut show_error: bool = false;
        ffi::mutex_lock(ffi::global_error_queue_mutex());
        if view::elements::<112>(ffi::global_error_queue()).len() > (0i32 as u64) {
            ffi::error_display_assign(
                ed,
                view::elements::<112>(ffi::global_error_queue()).get(0i32 as u64),
            );
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        ffi::global_error_queue(),
                        tmp_2.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<112>(ffi::global_error_queue()).first,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            show_error = true;
        }
        ffi::mutex_unlock(ffi::global_error_queue_mutex());
        let ss_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let ss = ss_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::std_append(
            ffi::basic_ostream_append(
                ffi::std_append(ss.add(16), ed.add(ERROR_DISPLAY_PRETEXT)),
                ffi::pointer_std_endl(),
            ),
            ed.add(ERROR_DISPLAY_CONTENTS),
        );
        if show_error {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                response = ffi::os_display_error(
                    view::characters(ed.add(ERROR_DISPLAY_TITLE)).first,
                    view::characters(tmp_4.create(|dst| {
                        ffi::basic_stringstream_str(dst, ss);
                    }))
                    .first,
                    *ed.add(ERROR_DISPLAY_TYPE).cast::<u32>(),
                );
            }
            {
                match response as i32 {
                    key if key == (ER_EXIT as i32) => {
                        {
                            crate::logging::Line::new(INFO, b"__", b"error.cpp", 121)
                                .bytes(b"\x22Cancel\x22 chosen, shutting down program.");
                        }
                        ffi::log_system_flush();
                        ffi::exit(1i32);
                    }
                    key if key == (RETRY as i32) => {
                        crate::logging::Line::new(INFO, b"__", b"error.cpp", 126)
                            .bytes(b"\x22Retry\x22 chosen");
                    }
                    key if key == (CONTINUE_VALUE as i32) => {
                        crate::logging::Line::new(INFO, b"__", b"error.cpp", 129)
                            .bytes(b"\x22Continue\x22 chosen");
                    }
                    _ => {}
                }
            }
        }
        ffi::mutex_lock(ffi::global_error_queue_mutex());
        *(ffi::map_at(ffi::global_error_return(), ed.add(ERROR_DISPLAY_ID))).cast::<u32>() =
            response;
        ffi::mutex_unlock(ffi::global_error_queue_mutex());
        ffi::mutex_unlock(ffi::global_display_last_queued_error_mutex());
        response
    }
}

// PushDisplayError
pub(crate) unsafe extern "C" fn push_display_error(ed: Ptr) -> i32 {
    unsafe {
        let mut id: i32 = 0i32;
        ffi::mutex_lock(ffi::global_error_queue_mutex());
        id = {
            let place = ffi::global_error_id_counter();
            let previous = *place.cast::<i32>();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            previous
        };
        *ed.add(ERROR_DISPLAY_ID).cast::<i32>() = id;
        ffi::vector_push_back(ffi::global_error_queue(), ed);
        ffi::mutex_unlock(ffi::global_error_queue_mutex());
        id
    }
}

// WaitResponseForDisplayError
pub(crate) unsafe extern "C" fn wait_response_for_display_error(mut error_id: i32) -> u32 {
    unsafe {
        let mut ret: u32 = 0u32;
        let mut result_2: bool = false;
        while (result_2 as i32) == (false as i32) {
            ffi::mutex_lock(ffi::global_error_queue_mutex());
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                result_2 = ffi::std_different(
                    tmp.create(|dst| {
                        ffi::map_find(
                            dst,
                            ffi::global_error_return(),
                            (&raw mut error_id).cast::<u8>(),
                        );
                    }),
                    tmp_2.create(|dst| {
                        ffi::map_end(dst, ffi::global_error_return());
                    }),
                );
            }
            ffi::mutex_unlock(ffi::global_error_queue_mutex());
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        ffi::mutex_lock(ffi::global_error_queue_mutex());
        ret = *(ffi::map_at(ffi::global_error_return(), (&raw mut error_id).cast::<u8>()))
            .cast::<u32>();
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            tmp_6.create(|dst| {
                ffi::map_erase(
                    dst,
                    ffi::global_error_return(),
                    tmp_5.create(|dst| {
                        ffi::map_find(
                            dst,
                            ffi::global_error_return(),
                            (&raw mut error_id).cast::<u8>(),
                        );
                    }),
                );
            });
        }
        ffi::mutex_unlock(ffi::global_error_queue_mutex());
        ret
    }
}

// DisplayError
pub(crate) unsafe extern "C" fn display_error(
    title: Ptr,
    contents: Ptr,
    mut type_value: u32,
    allow_repetition: bool,
) -> u32 {
    unsafe {
        ffi::mutex_lock(ffi::global_display_error_mutex());
        let mut no_log: bool = false;
        if (type_value as i32) == (OK_NO_LOG as i32) {
            no_log = true;
            type_value = OK;
        }
        if !no_log {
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
        if crate::internal::config::lookup::boolean("no_dialogues") {
            ffi::mutex_unlock(ffi::global_display_error_mutex());
            return CONTINUE_VALUE;
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !allow_repetition
                && (*(ffi::map_at_2(
                    ffi::global_error_message_history(),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, contents);
                    }),
                ))
                .cast::<i32>()
                    != 0i32)
        } {
            ffi::mutex_unlock(ffi::global_display_error_mutex());
            return CONTINUE_VALUE;
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            {
                let place = ffi::map_at_2(
                    ffi::global_error_message_history(),
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, contents);
                    }),
                );
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        let modlist_storage =
            std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let modlist = modlist_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        let mut active_mods: bool = false;
        let mut active_count: i32 = 0i32;
        let mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let mods = mods_storage.create(|dst| {
            ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
        });
        {
            let range1: Ptr = mods;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        if ffi::mod_instance_is_active(*mod_value.cast::<Ptr>())
                            && ((ffi::mod_instance_is_core(*mod_value.cast::<Ptr>()) as i32)
                                == (false as i32))
                        {
                            if (active_mods as i32) == (false as i32) {
                                ffi::basic_ostream_append(
                                    ffi::std_append_2(
                                        modlist.add(16),
                                        c_text(c"Following mods are active"),
                                    ),
                                    ffi::pointer_std_endl(),
                                );
                                active_mods = true;
                            } else {
                                if active_count.wrapping_rem(5i32) == 0i32 {
                                    ffi::basic_ostream_append(
                                        ffi::std_append_2(modlist.add(16), c_text(c",")),
                                        ffi::pointer_std_endl(),
                                    );
                                } else {
                                    ffi::std_append_2(modlist.add(16), c_text(c", "));
                                }
                            }
                            ffi::std_append_2(
                                modlist.add(16),
                                ffi::fixed_string_as_const_char(
                                    (*mod_value.cast::<Ptr>()).add(MOD_INSTANCE_ID),
                                ),
                            );
                            active_count = active_count.wrapping_add(1i32);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::basic_ostream_append(
            ffi::std_append_2(
                ffi::basic_ostream_append(modlist.add(16), ffi::pointer_std_endl()),
                 c_text(
                    c"Before reporting, see if disabling mods makes a difference and include this info."
                )
            ),
             ffi::pointer_std_endl()
        );
        let ed_storage = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_error_display)));
        let ed = ed_storage.create(|dst| {
            ffi::init_error_display(dst);
        });
        ffi::basic_string_assign(ed.add(ERROR_DISPLAY_TITLE), title);
        if active_mods {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    ed.add(ERROR_DISPLAY_PRETEXT),
                    tmp_7.create(|dst| {
                        ffi::basic_stringstream_str(dst, modlist);
                    }),
                );
            }
        }
        ffi::basic_string_assign(ed.add(ERROR_DISPLAY_CONTENTS), contents);
        *ed.add(ERROR_DISPLAY_TYPE).cast::<u32>() = type_value;
        let error_id: i32 = ffi::push_display_error(ed);
        let mut response: u32 = 0u32;
        if ffi::is_main_thread() {
            response = ffi::display_last_queued_error();
        } else {
            response = ffi::wait_response_for_display_error(error_id);
        }
        ffi::mutex_unlock(ffi::global_display_error_mutex());
        response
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
    unsafe {
        ffi::mutex_lock(ffi::global_display_error_mutex());
        if crate::internal::config::lookup::boolean("no_dialogues") {
            ffi::mutex_unlock(ffi::global_display_error_mutex());
            return;
        }
        let ed_storage = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_error_display)));
        let ed = ed_storage.create(|dst| {
            ffi::init_error_display(dst);
        });
        ffi::basic_string_assign(ed.add(ERROR_DISPLAY_TITLE), title);
        ffi::basic_string_assign(ed.add(ERROR_DISPLAY_CONTENTS), contents);
        *ed.add(ERROR_DISPLAY_TYPE).cast::<u32>() = OK;
        let error_id: i32 = ffi::push_display_error(ed);
        let mut response: u32 = 0u32;
        if ffi::is_main_thread() {
            response = ffi::display_last_queued_error();
        } else {
            response = ffi::wait_response_for_display_error(error_id);
        }
        ffi::mutex_unlock(ffi::global_display_error_mutex());
    }
}

#[unsafe(export_name = "display_error_mutex")]
static mut DISPLAY_ERROR_MUTEX: [u64; 5] = [0; 5];

#[unsafe(export_name = "display_last_queued_error_mutex")]
static mut DISPLAY_LAST_QUEUED_ERROR_MUTEX: [u64; 5] = [0; 5];

#[unsafe(export_name = "error_queue_mutex")]
static mut ERROR_QUEUE_MUTEX: [u64; 5] = [0; 5];
