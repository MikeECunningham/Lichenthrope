//! Game/levelset_script from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelset_script.cpp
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
#[path = "bindings/levelset_script.rs"]
mod ffi;

// A level-set cursor borrows an iterator into the referenced asset.
// Keep the reference alive through Next() and every script AddRef.
unsafe fn allocate_reader() -> Ptr {
    unsafe {
        let reader = crate::view::allocations::new_scalar::<32>();
        crate::asset::assetmanager::sync::level_set::init(reader.add(LEVEL_SET_READER_LSR));
        reader
    }
}
pub(crate) unsafe fn new_reader() -> Ptr {
    unsafe {
        let reader = allocate_reader();
        initialize_level_set_reader_level_set_reader(reader);
        reader
    }
}
pub(crate) unsafe fn open_reader(path: Ptr) -> Ptr {
    unsafe {
        let reader = allocate_reader();
        initialize_level_set_reader_level_set_reader_2(reader, path);
        reader
    }
}
pub(crate) unsafe fn delete_reader(reader: Ptr) {
    if !reader.is_null() {
        unsafe {
            crate::asset::assetref::release(reader.add(LEVEL_SET_READER_LSR));
            crate::view::allocations::delete_scalar::<32>(reader);
        }
    }
}
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text};

const LEVEL_SET_READER_LSR: usize = 0;
const LEVEL_SET_READER_ITER: usize = 16;
const LEVEL_SET_READER_REF_COUNT: usize = 24;
const FATAL: u32 = 32u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_BEHAVE_FACTORY: u32 = 3u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;

// LevelSetReader::LevelSetReader
#[unsafe(export_name = "lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader")]
pub(crate) unsafe extern "C" fn initialize_level_set_reader_level_set_reader(_this: Ptr) {
    if !false {
        {
            crate::logging::Line::new(FATAL, b"__", b"levelset_script.cpp", 41)
                .bytes(b"Failed assert \x22false\x22")
                .newline();
        }
    }
}

// LevelSetReader::LevelSetReader
#[unsafe(export_name = "lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader_2")]
pub(crate) unsafe extern "C" fn initialize_level_set_reader_level_set_reader_2(
    this: Ptr,
    path: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(LEVEL_SET_READER_LSR),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::list_const_iterator_assign(
                this.add(LEVEL_SET_READER_ITER),
                tmp_3.create(|dst| {
                    ffi::init_list_const_iterator(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::list_begin(
                                dst,
                                ffi::level_set_level_paths(ffi::asset_ref_get(
                                    this.add(LEVEL_SET_READER_LSR),
                                )),
                            );
                        }),
                    );
                }),
            );
        }
        *this.add(LEVEL_SET_READER_REF_COUNT).cast::<i32>() = 1i32;
    }
}

// LevelSetReader::AddRef
#[unsafe(export_name = "lich_game_levelset_script_rust_level_set_reader_add_ref")]
pub(crate) unsafe extern "C" fn level_set_reader_add_ref(this: Ptr) {
    unsafe {
        {
            let place = this.add(LEVEL_SET_READER_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// LevelSetReader::Release
#[unsafe(export_name = "lich_game_levelset_script_rust_level_set_reader_release")]
pub(crate) unsafe extern "C" fn level_set_reader_release(this: Ptr) {
    unsafe {
        {
            let place = this.add(LEVEL_SET_READER_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        if *this.add(LEVEL_SET_READER_REF_COUNT).cast::<i32>() == 0i32 {
            ffi::delete_level_set_reader(this);
        }
    }
}

// LevelSetReader::Next
#[unsafe(export_name = "lich_game_levelset_script_rust_level_set_reader_next")]
pub(crate) unsafe extern "C" fn level_set_reader_next(this: Ptr, str_value: Ptr) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                this.add(LEVEL_SET_READER_ITER),
                tmp_2.create(|dst| {
                    ffi::init_list_const_iterator(
                        dst,
                        tmp.create(|dst| {
                            ffi::list_end(
                                dst,
                                ffi::level_set_level_paths(ffi::asset_ref_get(
                                    this.add(LEVEL_SET_READER_LSR),
                                )),
                            );
                        }),
                    );
                }),
            )
        } {
            return false;
        }
        ffi::basic_string_assign(
            str_value,
            ffi::list_const_iterator_star(this.add(LEVEL_SET_READER_ITER)),
        );
        ffi::list_const_iterator_next(this.add(LEVEL_SET_READER_ITER));
        true
    }
}

// LevelSetReader_DefaultFactory
pub(crate) unsafe extern "C" fn level_set_reader_default_factory() -> Ptr {
    unsafe { ffi::new_level_set_reader() }
}

// LevelSetReader_Factory
pub(crate) unsafe extern "C" fn level_set_reader_factory(path: Ptr) -> Ptr {
    unsafe { ffi::new_level_set_reader_2(path) }
}

// AttachLevelSet
pub(crate) unsafe extern "C" fn attach_level_set(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"LevelSetReader"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::game::levelset_script::level_set_reader_factory as *const ())
            .behaviour(
                as_context,
                c"LevelSetReader",
                AS_BEHAVE_FACTORY,
                c"LevelSetReader@ f(const string &in path)",
                None,
            );
        HostCall::Cdecl(
            crate::game::levelset_script::level_set_reader_default_factory as *const (),
        )
        .behaviour(
            as_context,
            c"LevelSetReader",
            AS_BEHAVE_FACTORY,
            c"LevelSetReader@ f()",
            None,
        );
        HostCall::Method(crate::game::levelset_script::level_set_reader_add_ref as *const ())
            .behaviour(
                as_context,
                c"LevelSetReader",
                AS_BEHAVE_ADDREF,
                c"void f()",
                None,
            );
        HostCall::Method(crate::game::levelset_script::level_set_reader_release as *const ())
            .behaviour(
                as_context,
                c"LevelSetReader",
                AS_BEHAVE_RELEASE,
                c"void f()",
                None,
            );
        HostCall::Method(crate::game::levelset_script::level_set_reader_next as *const ()).method(
            as_context,
            c"LevelSetReader",
            c"bool Next(string &out str)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
    }
}
