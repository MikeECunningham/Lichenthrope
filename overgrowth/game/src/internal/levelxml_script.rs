//! Internal/levelxml_script from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelxml_script.cpp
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
#[path = "bindings/levelxml_script.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, view};

const LEVEL_INFO_READER_LI: usize = 0;
const LEVEL_INFO_VISIBLE_NAME: usize = 224;
const LEVEL_INFO_VISIBLE_DESCRIPTION: usize = 256;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_APP_CLASS: u32 = 256u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;

// (anonymous namespace)::LevelInfoReader::Load
#[unsafe(export_name = "lich_internal_levelxml_script_rust_level_info_reader_load")]
pub(crate) unsafe extern "C" fn level_info_reader_load(this: Ptr, rel_path: Ptr) {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not find level info: %s"),
                view::characters(rel_path).first,
            );
        } else {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::parse_level_xml(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, abs_path);
                    }),
                    this.add(LEVEL_INFO_READER_LI),
                );
            }
        }
    }
}

// (anonymous namespace)::LevelInfoReader::visible_name
#[unsafe(export_name = "lich_internal_levelxml_script_rust_level_info_reader_visible_name")]
pub(crate) unsafe extern "C" fn level_info_reader_visible_name(this: Ptr) -> Ptr {
    unsafe { this.add(LEVEL_INFO_READER_LI).add(LEVEL_INFO_VISIBLE_NAME) }
}

// (anonymous namespace)::LevelInfoReader::visible_description
#[unsafe(export_name = "lich_internal_levelxml_script_rust_level_info_reader_visible_description")]
pub(crate) unsafe extern "C" fn level_info_reader_visible_description(this: Ptr) -> Ptr {
    unsafe {
        this.add(LEVEL_INFO_READER_LI)
            .add(LEVEL_INFO_VISIBLE_DESCRIPTION)
    }
}

// (anonymous namespace)::LevelInfoReader_Constructor
pub(crate) unsafe extern "C" fn anonymous_namespace_level_info_reader_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_level_info(placement);
            placement
        };
    }
}

// (anonymous namespace)::LevelInfoReader_Destructor
pub(crate) unsafe extern "C" fn anonymous_namespace_level_info_reader_destructor(memory: Ptr) {
    unsafe {
        ffi::level_info_reader_level_info_reader(memory);
    }
}

// AttachLevelXML
pub(crate) unsafe extern "C" fn attach_level_xml(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"LevelInfoReader"),
            784u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS as i32)) as u32,
        );
        HostCall::ObjectLast(
            crate::internal::levelxml_script::anonymous_namespace_level_info_reader_constructor
                as *const (),
        )
        .behaviour(
            as_context,
            c"LevelInfoReader",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(
            crate::internal::levelxml_script::anonymous_namespace_level_info_reader_destructor
                as *const (),
        )
        .behaviour(
            as_context,
            c"LevelInfoReader",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::Method(crate::internal::levelxml_script::level_info_reader_load as *const ())
            .method(
                as_context,
                c"LevelInfoReader",
                c"void Load(const string &in)",
                None,
            );
        HostCall::Method(
            crate::internal::levelxml_script::level_info_reader_visible_name as *const (),
        )
        .method(
            as_context,
            c"LevelInfoReader",
            c"const string& visible_name()",
            None,
        );
        HostCall::Method(
            crate::internal::levelxml_script::level_info_reader_visible_description as *const (),
        )
        .method(
            as_context,
            c"LevelInfoReader",
            c"const string& visible_description()",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
    }
}
