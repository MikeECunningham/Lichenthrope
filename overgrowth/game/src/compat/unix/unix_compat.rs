//! Compat/UNIX/unix_compat from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: unix_compat.cpp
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
#[path = "bindings/unix_compat.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const DIRENT_D_NAME: usize = 19;
const STAT_ST_MODE: usize = 24;
const STAT_ST_INO: usize = 8;
const STAT_ST_DEV: usize = 0;
const ERROR: u32 = 16u32;

// WorkingDir
pub(crate) unsafe extern "C" fn working_dir(dir: Ptr) {
    unsafe {
        let cwd_storage = std::pin::pin!(Storage::<2048>::new(None));
        let cwd = cwd_storage.zeroed();
        let ret: Ptr = ffi::getcwd(cwd, 2048i32 as u64);
        if ret != NULL {
            ffi::basic_string_assign(dir, cwd);
        }
    }
}

// initWriteDir
pub(crate) unsafe extern "C" fn init_write_dir(path: Ptr, buf_size: i32) -> i32 {
    unsafe {
        let write_dir_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let write_dir = write_dir_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let mut env_path: Ptr = ffi::getenv(c_text(c"XDG_DATA_HOME"));
        if !env_path.is_null() {
            ffi::basic_string_add_assign(write_dir, env_path);
        } else {
            env_path = ffi::getenv(c_text(c"HOME"));
            if env_path.is_null() {
                env_path = c_text(c"./");
            }
            ffi::basic_string_add_assign(write_dir, env_path);
            ffi::basic_string_add_assign(write_dir, c_text(c"/.local/share"));
        }
        // Keep this fork's settings, saves and shader cache separate from stock.
        ffi::basic_string_add_assign(write_dir, c_text(c"/OvergrowthOnline/"));
        ffi::format_string(
            path,
            buf_size,
            c_text(c"%s"),
            view::characters(write_dir).first,
        );
        0i32
    }
}

// caseCorrectFilename
pub(crate) unsafe extern "C" fn case_correct_filename(path: Ptr) {
    unsafe {
        if (*path.cast::<i8>() as i32) == (0i8 as i32) {
            return;
        }
        if ffi::access(path, 0i32) == 0i32 {
            return;
        }
        let mut dir: Ptr = NULL;
        let mut base: Ptr = ffi::strrchr(path, 47i8 as i32);
        if base == path {
            dir = ffi::opendir(c_text(c"/"));
        } else {
            if base == NULL {
                dir = ffi::opendir(c_text(c"."));
                base = path.wrapping_offset(-(1i32 as isize));
            } else {
                *base.cast::<i8>() = 0i8;
                dir = ffi::opendir(path);
                *base.cast::<i8>() = 47i8;
            }
        }
        base = base.wrapping_offset(1i32 as isize);
        if dir == NULL {
            return;
        }
        if (*base.cast::<i8>() as i32) != (0i8 as i32) {
            let mut dent: Ptr = NULL;
            'cycle_1: while ({
                dent = ffi::readdir(dir);
                dent
            } != NULL)
            {
                if ffi::strcasecmp(base, dent.add(DIRENT_D_NAME)) == 0i32 {
                    ffi::strcpy(base, dent.add(DIRENT_D_NAME));
                    break 'cycle_1;
                }
            }
        }
        ffi::closedir(dir);
    }
}

// caseCorrect
pub(crate) unsafe extern "C" fn case_correct(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let buf: Ptr = ffi::og_malloc(
            (view::characters(path).len().wrapping_add(1i32 as u64)).wrapping_mul(1u64),
            0i32 as u8,
        );
        ffi::strncpy(
            buf,
            view::characters(path).first,
            view::characters(path).len().wrapping_add(1i32 as u64),
        );
        ffi::case_correct(buf);
        let ret_storage_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_basic_string(dst, buf);
        });
        ffi::og_free(buf);
        ffi::init_basic_string_3(output, ret);
        output
    }
}

// caseCorrect

// TODO: figure out long-term solution for case-sensitivity
pub(crate) unsafe extern "C" fn case_correct_2(path: Ptr) {
    unsafe {
        #[cfg(unix)]
        {
            // Same writable, NUL-terminated buffer required by the scan below.
            let len = std::ffi::CStr::from_ptr(path.cast()).to_bytes().len();
            let bytes = std::slice::from_raw_parts_mut(path.cast::<u8>(), len);
            if super::case_index::correct(bytes).is_some() {
                return;
            }
        }
        {
            let mut i: i32 = 0i32;
            while *(array_element::<1>(path, i as isize)).cast::<i8>() != 0i8 {
                {
                    if ((*(array_element::<1>(path, i as isize)).cast::<i8>() as i32)
                        == (47i8 as i32))
                        || ((*(array_element::<1>(path, i as isize)).cast::<i8>() as i32)
                            == (92i8 as i32))
                    {
                        *(array_element::<1>(path, i as isize)).cast::<i8>() = 0i8;
                        ffi::case_correct_filename(path);
                        *(array_element::<1>(path, i as isize)).cast::<i8>() = 47i8;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // get last piece of the path.
        ffi::case_correct_filename(path);
    }
}

// getSubdirectories
pub(crate) unsafe extern "C" fn get_subdirectories(basepath: Ptr, mods: Ptr) -> Ptr {
    unsafe {
        let moddir: Ptr = ffi::opendir(basepath);
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string(dst, basepath);
        });
        if !moddir.is_null() {
            let mut entry: Ptr = NULL;
            while !({
                entry = ffi::readdir(moddir);
                entry
            })
            .is_null()
            {
                if (ffi::strcmp(entry.add(DIRENT_D_NAME), c_text(c"..")) != 0i32)
                    && (ffi::strcmp(entry.add(DIRENT_D_NAME), c_text(c".")) != 0i32)
                {
                    let full_path_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let full_path = full_path_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    if (*(view::characters(path)
                        .get(view::characters(path).len().wrapping_sub(1i32 as u64)))
                    .cast::<i8>() as i32)
                        == (47i8 as i32)
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                full_path,
                                tmp_2.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        path,
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                full_path,
                                tmp_5.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_3.create(|dst| {
                                            ffi::std_add_2(dst, path, c_text(c"/"));
                                        }),
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                        }),
                                    );
                                }),
                            );
                        }
                    }
                    let filestat_storage = std::pin::pin!(Storage::<144>::new(None));
                    let filestat = filestat_storage.create(|dst| {
                        zero_bytes(dst, 144);
                    });
                    ffi::lstat(view::characters(full_path).first, filestat);
                    if ((*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32))
                        == (16384i32 as u32))
                        || ((*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32))
                            == (40960i32 as u32))
                    {
                        ffi::vector_push_back(mods, full_path);
                    }
                }
            }
            ffi::closedir(moddir);
        }
        mods
    }
}

// getDeepManifest
pub(crate) unsafe extern "C" fn get_deep_manifest(basepath: Ptr, prefix: Ptr, files: Ptr) -> Ptr {
    unsafe {
        let s_prefix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let s_prefix = s_prefix_storage.create(|dst| {
            ffi::init_basic_string(dst, prefix);
        });
        let moddir: Ptr = ffi::opendir(basepath);
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string(dst, basepath);
        });
        if !moddir.is_null() {
            let entrydata_storage = std::pin::pin!(Storage::<280>::new(None));
            let entrydata = entrydata_storage.create(|dst| {
                zero_bytes(dst, 280);
            });
            let mut entry: Ptr = NULL;
            while !(ffi::readdir_r(moddir, entrydata, (&raw mut entry).cast::<u8>()) != 0i32)
                && !entry.is_null()
            {
                if (ffi::strcmp(entry.add(DIRENT_D_NAME), c_text(c"..")) != 0i32)
                    && (ffi::strcmp(entry.add(DIRENT_D_NAME), c_text(c".")) != 0i32)
                {
                    let full_path_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let full_path = full_path_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    let sub_prefix_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let sub_prefix = sub_prefix_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    if (*(view::characters(path)
                        .get(view::characters(path).len().wrapping_sub(1i32 as u64)))
                    .cast::<i8>() as i32)
                        == (47i8 as i32)
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                full_path,
                                tmp_2.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        path,
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                sub_prefix,
                                tmp_4.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        s_prefix,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                full_path,
                                tmp_7.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_5.create(|dst| {
                                            ffi::std_add_2(dst, path, c_text(c"/"));
                                        }),
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                        }),
                                    );
                                }),
                            );
                        }
                        if view::characters(s_prefix).len() == (0i32 as u64) {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    sub_prefix,
                                    tmp_8.create(|dst| {
                                        ffi::init_basic_string(dst, entry.add(DIRENT_D_NAME));
                                    }),
                                );
                            }
                        } else {
                            {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    sub_prefix,
                                    tmp_11.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_9.create(|dst| {
                                                ffi::std_add_2(dst, s_prefix, c_text(c"/"));
                                            }),
                                            tmp_10.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    entry.add(DIRENT_D_NAME),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    let filestat_storage = std::pin::pin!(Storage::<144>::new(None));
                    let filestat = filestat_storage.create(|dst| {
                        zero_bytes(dst, 144);
                    });
                    // Using lstat because the file mode in dirent doesnt exist outside linux and bsd.
                    ffi::lstat(view::characters(full_path).first, filestat);
                    if ((*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32))
                        == (16384i32 as u32))
                        || ((*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32))
                            == (40960i32 as u32))
                    {
                        ffi::get_deep_manifest(
                            view::characters(full_path).first,
                            view::characters(sub_prefix).first,
                            files,
                        );
                    } else {
                        if (*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32))
                            == (32768i32 as u32)
                        {
                            ffi::vector_push_back(files, sub_prefix);
                        }
                    }
                }
            }
            ffi::closedir(moddir);
        }
        files
    }
}

// fileExist
pub(crate) unsafe extern "C" fn file_exist(path: Ptr) -> bool {
    unsafe { ffi::access(path, 0i32) == 0i32 }
}

// fileReadable
pub(crate) unsafe extern "C" fn file_readable(path: Ptr) -> bool {
    unsafe { ffi::access(path, 4i32) == 0i32 }
}

// isFile
pub(crate) unsafe extern "C" fn is_file(path: Ptr) -> bool {
    unsafe {
        let filestat_storage = std::pin::pin!(Storage::<144>::new(None));
        let filestat = filestat_storage.create(|dst| {
            zero_bytes(dst, 144);
        });
        // Using lstat because the file mode in dirent doesnt exist outside linux and bsd.
        if ffi::lstat(path, filestat) == 0i32 {
            if (*filestat.add(STAT_ST_MODE).cast::<u32>() & (61440i32 as u32)) == (32768i32 as u32)
            {
                return true;
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"unix_compat.cpp", 341)
                    .bytes(b"Could not lstat ")
                    .c_string(path)
                    .newline();
            }
            return false;
        }
        false
    }
}

// areSame
pub(crate) unsafe extern "C" fn are_same(path1: Ptr, path2: Ptr) -> bool {
    unsafe {
        let statbuf1_storage = std::pin::pin!(Storage::<144>::new(None));
        let statbuf1 = statbuf1_storage.create(|dst| {
            zero_bytes(dst, 144);
        });
        let statbuf2_storage = std::pin::pin!(Storage::<144>::new(None));
        let statbuf2 = statbuf2_storage.create(|dst| {
            zero_bytes(dst, 144);
        });
        let status1: i32 = ffi::stat(path1, statbuf1);
        let status2: i32 = ffi::stat(path2, statbuf2);
        if (status1 == 0i32) && (status2 == 0i32) {
            // Check if same inode on same device
            (*statbuf1.add(STAT_ST_INO).cast::<u64>() == *statbuf2.add(STAT_ST_INO).cast::<u64>())
                && (*statbuf1.add(STAT_ST_DEV).cast::<u64>()
                    == *statbuf2.add(STAT_ST_DEV).cast::<u64>())
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"unix_compat.cpp", 359)
                    .bytes(b"Unable to stat ")
                    .c_string(path1)
                    .bytes(b" and/or ")
                    .c_string(path2)
                    .newline();
            }
            false
        }
    }
}

// checkFileAccess
pub(crate) unsafe extern "C" fn check_file_access(path: Ptr) -> bool {
    unsafe { ffi::access(path, 4i32) != 1i32.wrapping_neg() }
}

// createParentDirs
pub(crate) unsafe extern "C" fn create_parent_dirs(abs_path: Ptr) {
    unsafe {
        let build_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let build_path = build_path_storage.create(|dst| {
            {
                zero_bytes(dst, 2048);
                *dst.add(0).cast::<i8>() = 0i8;
            };
        });
        {
            let mut i: i32 = 0i32;
            while (*(array_element::<1>(abs_path, i as isize)).cast::<i8>() as i32) != (0i8 as i32)
            {
                {
                    if (*(array_element::<1>(abs_path, i as isize)).cast::<i8>() as i32)
                        == (47i8 as i32)
                    {
                        if !ffi::check_file_access(build_path) {
                            ffi::mkdir(build_path, ((256i32 | 128i32) | 64i32) as u32);
                        }
                    }
                    *(array_element::<1>(build_path, i as isize)).cast::<i8>() =
                        *(array_element::<1>(abs_path, i as isize)).cast::<i8>();
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// os_movefile
pub(crate) unsafe extern "C" fn os_movefile(source: Ptr, dest: Ptr) -> i32 {
    unsafe { ffi::rename(source, dest) }
}

// os_deletefile
pub(crate) unsafe extern "C" fn os_deletefile(path: Ptr) -> i32 {
    unsafe { ffi::remove(path) }
}

// os_createfile
pub(crate) unsafe extern "C" fn os_createfile(path: Ptr) -> i32 {
    unsafe {
        let file: Ptr = ffi::fopen(path, c_text(c"w"));
        if !file.is_null() {
            ffi::fclose(file);
            0i32
        } else {
            1i32
        }
    }
}

// os_fileexists
pub(crate) unsafe extern "C" fn os_fileexists(path: Ptr) -> i32 {
    unsafe { ffi::access(path, 0i32) }
}
