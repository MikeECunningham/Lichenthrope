//! Compat/platformsetup from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: platformsetup.cpp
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
#[path = "bindings/platformsetup.rs"]
mod ffi;
#[cfg(unix)]
use crate::array_element;
use crate::{Ptr, Storage, c_text, view};

const K_DATA_PATHS: u32 = 1u32;
const INFO: u32 = 4u32;
const K_WRITE_DIR: u32 = 2u32;

// SetUpEnvironment
pub(crate) unsafe extern "C" fn set_up_environment(
    program_path: Ptr,
    overloaded_write_dir: Ptr,
    overloaded_working_dir: Ptr,
) {
    unsafe {
        #[cfg(windows)]
        {
            use crate::compat::windows::{game_path, path};
            if ffi::strlen(overloaded_working_dir) > 0 {
                let _ = std::env::set_current_dir(path(overloaded_working_dir));
            }
            let root = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|dir| dir.to_owned()));
            let cwd = std::env::current_dir().ok();
            let mut paths: Vec<_> = root.into_iter().chain(cwd).collect();
            paths.dedup();
            for dir in paths {
                if let Ok(name) =
                    std::ffi::CString::new(format!("{}/", game_path(&dir).trim_end_matches('/')))
                {
                    ffi::add_path(name.as_ptr().cast_mut().cast(), K_DATA_PATHS);
                }
            }
        }
        #[cfg(unix)]
        {
            // Force numeric locale so numbers parse correctly
            ffi::setenv(c_text(c"LC_NUMERIC"), c_text(c"en_US.utf8"), 1i32);
            if ffi::strlen(overloaded_working_dir) > (0i32 as u64) {
                ffi::chdir(overloaded_working_dir);
            }
            let dirn: Ptr = ffi::dirname(program_path);
            ffi::add_path(dirn, K_DATA_PATHS);
            let cwd_storage = std::pin::pin!(Storage::<2048>::new(None));
            let cwd = cwd_storage.zeroed();
            ffi::getcwd(cwd, 2048i32 as u64);
            let len: i32 = ffi::strlen(cwd) as i32;
            if len < 2048i32.wrapping_sub(1i32) {
                *(array_element::<1>(cwd, len as isize)).cast::<i8>() = 47i8;
                *(array_element::<1>(cwd, len.wrapping_add(1i32) as isize)).cast::<i8>() = 0i8;
            }
            if (false as i32) == (ffi::are_same(cwd, dirn) as i32) {
                ffi::add_path(cwd, K_DATA_PATHS);
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"platformsetup.cpp", 76)
                        .bytes(b"Not adding ")
                        .c_string(cwd)
                        .bytes(b" to FindPath list as it's the same as ./")
                        .newline();
                }
            }
        }
        let write_dir_storage = std::pin::pin!(Storage::<2048>::new(None));
        let write_dir = write_dir_storage.zeroed();
        ffi::init_write_dir(write_dir, 2048i32);
        if ffi::strcmp(overloaded_write_dir, c_text(c"")) != 0i32 {
            ffi::add_path(overloaded_write_dir, K_WRITE_DIR);
        } else {
            ffi::add_path(write_dir, K_WRITE_DIR);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::create_parent_dirs(
                view::characters(tmp_4.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                view::characters(tmp_2.create(|dst| {
                                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                }))
                                .first,
                            );
                        }),
                        c_text(c"placeholder"),
                    );
                }))
                .first,
            );
        }
        let working_dir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let working_dir = working_dir_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        ffi::working_dir(working_dir);
        ffi::basic_string_add_assign(working_dir, c_text(c"/Auxiliary"));
        ffi::add_path(view::characters(working_dir).first, K_DATA_PATHS);
        // The launcher resolves the install directory, including the SDK fallback.
        if !(view::characters(ffi::global_g_game_data_dir()).is_empty()) {
            let dir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let dir = dir_storage.create(|dst| {
                ffi::init_basic_string_3(dst, ffi::global_g_game_data_dir());
            });
            if ((*view::characters(dir).back().cast::<i8>() as i32) != (47i8 as i32))
                && ((*view::characters(dir).back().cast::<i8>() as i32) != (92i8 as i32))
            {
                ffi::basic_string_add_assign(dir, c_text(c"/"));
            }
            ffi::add_path(view::characters(dir).first, K_DATA_PATHS);
        }
        // Overgrowth Online release layout: we run from Overgrowth/OverhaulOnline/,
        // the game's own Data is one folder up
        {
            let up_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let up = up_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            ffi::working_dir(up);
            while !view::characters(up).is_empty()
                && (((*view::characters(up).back().cast::<i8>() as i32) == (47i8 as i32))
                    || ((*view::characters(up).back().cast::<i8>() as i32) == (92i8 as i32)))
            {
                ffi::basic_string_pop_back(up);
            }
            let slash: u64 = ffi::basic_string_find_last_of(up, c_text(c"/\x5c"));
            if slash != 18446744073709551615u64 {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        up,
                        tmp_5.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                up,
                                0i32 as u64,
                                slash.wrapping_add(1i32 as u64),
                            );
                        }),
                    );
                }
                if {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::check_file_access(
                        view::characters(tmp_6.create(|dst| {
                            ffi::std_add_2(dst, up, c_text(c"Data/Levels"));
                        }))
                        .first,
                    ) || ffi::check_file_access(
                        view::characters(tmp_7.create(|dst| {
                            ffi::std_add_2(dst, up, c_text(c"Data/Textures"));
                        }))
                        .first,
                    )
                } {
                    ffi::add_path(view::characters(up).first, K_DATA_PATHS);
                }
            }
        }
        if ffi::check_write_permissions(ffi::global_write_path()) != 0i32 {
            ffi::fatal_error(
                c_text(c"Error"),
                 c_text(
                    c"Couldn't write to \x22%s\x22, make sure write permissions are enabled for that folder"
                ),
                 ffi::global_write_path()
            );
        }
    }
}

// DisposeEnvironment
pub(crate) unsafe extern "C" fn dispose_environment() {
    {}
}
