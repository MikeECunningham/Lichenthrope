//! Scripting/scriptfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scriptfile.cpp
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
#[path = "bindings/scriptfile.rs"]
mod ffi;
pub(crate) mod includes;
use crate::{NULL, Ptr, Storage, c_text, view};

const SCRIPT_FILE_DEPENDENCIES: usize = 4184;
const DEPENDENCY_PATH: usize = 0;
const SCRIPT_FILE_CACHE_FILES: usize = 0;
const PAIR_SECOND: usize = 32;
const SCRIPT_FILE_PARENT: usize = 0;
const SCRIPT_FILE_UNEXPANDED_CONTENTS: usize = 8;
const SCRIPT_FILE_FILE_PATH: usize = 72;
const DEPENDENCY_MODIFIED: usize = 4112;
const SCRIPT_FILE_LATEST_MODIFICATION: usize = 4232;
const SCRIPT_FILE_CONTENTS: usize = 40;
const SCRIPT_FILE_HASH: usize = 4240;
const SCRIPT_FILE_FILE_RANGE: usize = 4208;
const INCLUDE_FILE_RANGE_START: usize = 0;
const INCLUDE_FILE_RANGE_OFFSET: usize = 4112;
const INCLUDE_FILE_RANGE_FILE_PATH: usize = 4;
const INFO: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const ERROR: u32 = 16u32;

// ScriptFile::GetModPollutionInformation
pub(crate) unsafe extern "C" fn script_file_get_mod_pollution_information(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let ss_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let ss = ss_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        {
            let range1: Ptr = this.add(SCRIPT_FILE_DEPENDENCIES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let dependencie: Ptr = view::cursor(begin1);
                    {
                        if {
                            let path =
                                &*dependencie.add(DEPENDENCY_PATH).cast::<crate::AssetPath>();
                            path.module_id() != ffi::global_core_game_mod_id().cast::<i32>().read()
                        } {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_ostream_append(
                                    ffi::std_append(
                                        ffi::std_append_2(
                                            ffi::std_append(
                                                ffi::append(
                                                    ffi::std_append(
                                                        ss.add(16),
                                                        c_text(c"Includes "),
                                                    ),
                                                    dependencie.add(DEPENDENCY_PATH),
                                                ),
                                                c_text(c" from mod "),
                                            ),
                                            tmp_3.create(|dst| {
                                                ffi::mod_loading_get_mod_name(
                                                    dst,
                                                    ffi::mod_loading_instance(),
                                                    tmp_2.create(|dst| {
                                                        ffi::path_get_modsource(
                                                            dst,
                                                            dependencie.add(DEPENDENCY_PATH),
                                                        );
                                                    }),
                                                );
                                            }),
                                        ),
                                        c_text(c"."),
                                    ),
                                    ffi::pointer_std_endl(),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4120);
            }
        }
        ffi::basic_stringstream_str(output, ss);
        output
    }
}

pub(crate) mod source;
use crate::{AssetPath, internal::name_hash::djb2, text, view::tree::lookup::Key};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CString, OsStr},
    path::Path,
};

fn with_text<T>(bytes: &[u8], run: impl FnOnce(Ptr) -> T) -> T {
    let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe {
        run(storage.create(|out| {
            text::from_bytes(out, bytes.as_ptr().cast_mut(), bytes.len() as u64);
        }))
    }
}
fn report(level: u32, msg: &[u8]) {
    crate::logging::Line::new(level, b"as", b"scriptfile.rs", line!() as i32)
        .bytes(msg)
        .newline();
}

unsafe fn files() -> Ptr {
    unsafe { ffi::script_file_cache_instance().add(SCRIPT_FILE_CACHE_FILES) }
}

unsafe fn lookup(key: Ptr) -> Option<Ptr> {
    unsafe {
        Key::Text
            .pair(files(), key)
            .map(|pair| pair.add(PAIR_SECOND))
    }
}

unsafe fn resolved<'a>(path: Ptr) -> &'a [u8] {
    unsafe { (&*path.cast::<AssetPath>()).resolved() }
}

unsafe fn modified(file: Ptr) -> i64 {
    unsafe {
        let deps = view::elements::<4120>(file.add(SCRIPT_FILE_DEPENDENCIES));
        (0..deps.len())
            .map(|i| ffi::get_date_modified_int64(deps.get(i)))
            .fold(0, i64::max)
    }
}

unsafe fn changed(file: Ptr) -> bool {
    unsafe {
        modified(file)
            > file
                .add(SCRIPT_FILE_LATEST_MODIFICATION)
                .cast::<i64>()
                .read()
    }
}

// An include may append more entries as it is read. Keep an index into the
// dependency array and use the stable map node for the containing file.
unsafe fn add_dependency(file: Ptr, path: Ptr, modified: i64) -> u32 {
    unsafe {
        let deps = file.add(SCRIPT_FILE_DEPENDENCIES);
        let index = view::elements::<4120>(deps).len() as u32;
        let entry = std::pin::pin!(Storage::<4120>::new(None));
        let entry = entry.zeroed();
        entry.copy_from_nonoverlapping(path, size_of::<AssetPath>());
        entry.add(DEPENDENCY_MODIFIED).cast::<i64>().write(modified);
        ffi::vector_push_back(deps, entry);
        let latest = file.add(SCRIPT_FILE_LATEST_MODIFICATION).cast::<i64>();
        latest.write(if index == 0 {
            modified
        } else {
            modified.max(latest.read())
        });
        index
    }
}

unsafe fn cached(parent: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let full = resolved(path);
        with_text(full, |name| {
            if let Some(file) = lookup(name)
                && !changed(file)
            {
                return file;
            }
            let core = (&*path.cast::<crate::AssetPath>()).module_id()
                == ffi::global_core_game_mod_id().cast::<i32>().read();
            let raw = match source::load(Path::new(OsStr::from_bytes(full)), core, |msg| {
                report(INFO, msg)
            }) {
                Ok(text) => text,
                Err(error) => {
                    let message = CString::new(error.to_string()).unwrap_or_default();
                    ffi::fatal_error(
                        c_text(c"Error"),
                        c_text(c"Failed to load script file: %s\n%s"),
                        ffi::path_get_full_path(path),
                        message.as_ptr().cast_mut().cast(),
                    );
                    return NULL;
                }
            };
            let file = ffi::map_at(files(), name);
            file.add(SCRIPT_FILE_PARENT).cast::<Ptr>().write(parent);
            text::assign_n(
                file.add(SCRIPT_FILE_UNEXPANDED_CONTENTS),
                raw.as_ptr().cast_mut(),
                raw.len() as u64,
            );
            ffi::path_assign(file.add(SCRIPT_FILE_FILE_PATH), path);
            ffi::vector_clear(file.add(SCRIPT_FILE_DEPENDENCIES));
            add_dependency(file, path, ffi::get_date_modified_int64(path));
            script_file_expand_include_paths(file);
            file.add(SCRIPT_FILE_PARENT).cast::<Ptr>().write(NULL);
            file
        })
    }
}

unsafe fn resolve(file: Ptr, name: &[u8]) -> Option<(u32, Vec<u8>)> {
    unsafe {
        let path = std::pin::pin!(Storage::<4108>::new(None));
        let path = path.create(|out| {
            with_text(name, |key| {
                ffi::find_file_path(out, key, (K_DATA_PATHS | K_MOD_PATHS) as i32);
            })
        });
        if !(&*path.cast::<AssetPath>()).valid() {
            report(
                ERROR,
                &[b"Could not resolve script include: " as &[u8], name].concat(),
            );
            return None;
        }
        let full = resolved(path);
        let mut parent = file;
        while !parent.is_null() {
            if resolved(parent.add(SCRIPT_FILE_FILE_PATH)) == full {
                return None;
            }
            parent = parent.add(SCRIPT_FILE_PARENT).cast::<Ptr>().read();
        }
        let deps = view::elements::<4120>(file.add(SCRIPT_FILE_DEPENDENCIES));
        if (0..deps.len()).any(|i| resolved(deps.get(i)) == full) {
            return None;
        }
        let index = add_dependency(
            file,
            path,
            ffi::get_date_modified_int64_2(ffi::path_get_full_path(path)),
        );
        let child = cached(file, path);
        (!child.is_null()).then(|| {
            (
                index,
                text::bytes(child.add(SCRIPT_FILE_UNEXPANDED_CONTENTS)).to_vec(),
            )
        })
    }
}

pub(crate) unsafe extern "C" fn script_file_expand_include_paths(file: Ptr) {
    unsafe {
        let dump = with_text(b"dump_include_scripts", |key| {
            ffi::string_variant_to_bool(ffi::config_at(ffi::global_config(), key))
        });
        let output = source::expand(
            text::bytes(file.add(SCRIPT_FILE_UNEXPANDED_CONTENTS)).to_vec(),
            text::bytes(ffi::global_script_dir_path()),
            dump,
            |name| resolve(file, name),
        );
        text::assign_n(
            file.add(SCRIPT_FILE_CONTENTS),
            output.text.as_ptr().cast_mut(),
            output.text.len() as u64,
        );
        file.add(SCRIPT_FILE_HASH)
            .cast::<u64>()
            .write(djb2(&output.text));
        let ranges = file.add(SCRIPT_FILE_FILE_RANGE);
        ffi::list_clear(ranges);
        let deps = view::elements::<4120>(file.add(SCRIPT_FILE_DEPENDENCIES));
        for mut range in output.ranges {
            let index = u64::from(range.file);
            assert!(index < deps.len());
            ffi::list_emplace_back(
                ranges,
                (&raw mut range.start).cast(),
                (&raw mut range.length).cast(),
                (&raw mut range.offset).cast(),
                deps.get(index),
            );
        }
    }
}

pub(crate) unsafe extern "C" fn script_file_get_corrected_line(
    output: Ptr,
    file: Ptr,
    line: u32,
) -> Ptr {
    unsafe {
        let mut source = file.add(SCRIPT_FILE_FILE_PATH);
        let mut offset = 0;
        // The last range at a shared start line wins.
        view::list::visit(file.add(SCRIPT_FILE_FILE_RANGE), |range| {
            if range.add(INCLUDE_FILE_RANGE_START).cast::<u32>().read() <= line {
                source = range.add(INCLUDE_FILE_RANGE_FILE_PATH);
                offset = range.add(INCLUDE_FILE_RANGE_OFFSET).cast::<u32>().read();
            }
        });
        output.cast::<u32>().write(line.wrapping_sub(offset));
        output
            .add(4)
            .copy_from_nonoverlapping(source, size_of::<AssetPath>());
        output
    }
}

pub(crate) unsafe extern "C" fn script_file_util_get_latest_modification(path: Ptr) -> i64 {
    unsafe {
        let Some(file) = with_text(resolved(path), |key| lookup(key)) else {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Getting latest modification of unloaded script"),
            );
            return 0;
        };
        modified(file)
    }
}

pub(crate) unsafe extern "C" fn script_file_util_get_script_file(path: Ptr) -> Ptr {
    unsafe { cached(NULL, path) }
}

pub(crate) unsafe extern "C" fn script_file_util_return_paths(path: Ptr, paths: Ptr) {
    unsafe {
        let requested = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let name = requested.create(|dst| {
            ffi::path_get_original_path_str(dst, path);
        });
        let key = [b"script " as &[u8], text::bytes(name)].concat();
        with_text(&key, |value| {
            let inserted = std::pin::pin!(Storage::<16>::new(None));
            inserted.create(|out| {
                ffi::set_insert(out, paths, value);
            });
        });
        let script = cached(NULL, path);
        if !script.is_null() {
            // Asset lookup can enter the cache again, including this script.
            let bytes = text::bytes(script.add(SCRIPT_FILE_CONTENTS)).to_vec();
            source::paths(&bytes, |name| {
                with_text(name, |key| {
                    ffi::return_path_util_return_paths_from_path(key, paths);
                })
            });
        }
    }
}

// ScriptFileCache::Dispose
pub(crate) unsafe extern "C" fn script_file_cache_dispose(this: Ptr) {
    unsafe {
        ffi::map_clear(this.add(SCRIPT_FILE_CACHE_FILES));
    }
}
