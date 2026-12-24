//! Scripting/angelscript/asmodule from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: asmodule.cpp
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
#[path = "bindings/asmodule.rs"]
mod ffi;
pub(crate) mod bytecode;
mod lookups;
mod saved;
pub(crate) mod variables;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const AS_ERR_REPORT_MESSAGE: usize = 16;
const AS_ERR_REPORT_LINE_NUMBER: usize = 4;
const AS_ERR_REPORT_COLUMN_NUMBER: usize = 8;
const AS_ERR_REPORT_TYPE: usize = 0;
const LINE_FILE_LINE_NUMBER: usize = 0;
const AS_ERR_REPORT_FILE_NAME: usize = 48;
const LINE_FILE_FILE: usize = 4;
const AS_MODULE_FUNC_MAP: usize = 120;
const AS_MODULE_FAST_VAR_PTR_MAP: usize = 16;
const AS_MODULE_VAR_PTR_BY_NAME: usize = 64;
const AS_MODULE_MODULE: usize = 0;
const AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING: usize = 4344;
const AS_MODULE_SCRIPT_PATH: usize = 176;
const AS_MODULE_SCRIPT_FILE_PTR: usize = 8;
const SCRIPT_FILE_LATEST_MODIFICATION: usize = 4232;
const AS_MODULE_MODIFIED: usize = 4336;
const SCRIPT_FILE_FILE_PATH: usize = 72;
const SCRIPT_FILE_CONTENTS: usize = 40;
const SCRIPT_FILE_HASH: usize = 4240;
const SCRIPT_OBJECT_STORAGE: usize = 72;
const VAR_STORAGE_TYPE: usize = 0;
const VAR_STORAGE_VAR: usize = 72;
const VAR_STORAGE_SIZE: usize = 4;
const APP_OBJECT_TYPE: usize = 0;
const APP_OBJECT_VAR: usize = 16;
const SCRIPT_OBJECT_TYPE_NAME: usize = 8;
const VAR_STORAGE_NAME: usize = 8;
const TEMPLATE_OBJECT_TYPE: usize = 0;
const TEMPLATE_OBJECT_SUB_TYPE_NAME: usize = 8;
const TEMPLATE_OBJECT_VAR: usize = 40;
const VAR_STORAGE_TYPE_NAME: usize = 40;
const SCRIPT_OBJECT_INSTANCE_PTR: usize = 0;
const SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED: usize = 8;
const SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE: usize = 9;
const SCRIPT_OBJECT_INSTANCE_NEW_PTR: usize = 16;
const SCRIPT_OBJECT_INSTANCE_VAR: usize = 24;
const APP_OBJECT_HANDLE_VAR: usize = 8;
const APP_OBJECT_HANDLE_TYPE: usize = 0;
const SAVED_NATIVE_VALUE_TYPE: usize = 0;
const SAVED_NATIVE_VALUE_COPY: usize = 8;
const SCRIPT_OBJECT_ORIG_PTR: usize = 0;
const SCRIPT_OBJECT_NAME_SPACE: usize = 40;
const AS_MODULE_SAVED_VARS: usize = 4288;
const AS_MODULE_SAVED_HANDLE_VARS: usize = 4312;
const PAIR_SECOND: usize = 8;
const VAR_PTR_BY_NAME_NAME: usize = 0;
const VAR_PTR_BY_NAME_PTR: usize = 32;
const PAIR_SECOND_2: usize = 8;
const SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_VAR_TYPE: usize = 0;
const SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR: usize = 8;
const SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX: usize = 16;
const SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_ORIG_PTR: usize = 24;
const PAIR_SECOND_3: usize = 32;
const ERR: u32 = 0u32;
const WARN: u32 = 1u32;
const INFO: u32 = 2u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const CONTINUE_VALUE: u32 = 1u32;
const INFO_2: u32 = 4u32;
const ERROR: u32 = 16u32;
const VS_BOOL: u32 = 2u32;
const VS_INT8: u32 = 3u32;
const VS_INT16: u32 = 17u32;
const VS_INT32: u32 = 4u32;
const VS_INT64: u32 = 5u32;
const VS_UINT8: u32 = 6u32;
const VS_UINT16: u32 = 18u32;
const VS_UINT32: u32 = 7u32;
const VS_UINT64: u32 = 8u32;
const VS_FLOAT: u32 = 9u32;
const VS_ENUM: u32 = 10u32;
const VS_APP_OBJ: u32 = 11u32;
const AO_VEC3: u32 = 0u32;
const AO_STRING: u32 = 5u32;
const VS_SCRIPT_OBJ: u32 = 12u32;
const VS_APP_OBJ_HANDLE: u32 = 14u32;
const VS_TEMPLATE: u32 = 13u32;
const TO_ARRAY: u32 = 0u32;
const VS_SCRIPT_OBJ_HANDLE: u32 = 15u32;
const VS_TEMPLATE_HANDLE: u32 = 16u32;
const VS_UNKNOWN: u32 = 1u32;
const AS_TYPEID_BOOL: u32 = 1u32;
const AS_TYPEID_INT8: u32 = 2u32;
const AS_TYPEID_INT16: u32 = 3u32;
const AS_TYPEID_INT32: u32 = 4u32;
const AS_TYPEID_INT64: u32 = 5u32;
const AS_TYPEID_UINT8: u32 = 6u32;
const AS_TYPEID_UINT16: u32 = 7u32;
const AS_TYPEID_UINT32: u32 = 8u32;
const AS_TYPEID_UINT64: u32 = 9u32;
const AS_TYPEID_FLOAT: u32 = 10u32;
const AS_TYPEID_APPOBJECT: u32 = 67108864u32;
const AS_TYPEID_OBJHANDLE: u32 = 1073741824u32;
const AO_IM_FADE_IN: u32 = 39u32;
const AO_IM_MOVE_IN: u32 = 40u32;
const AO_IM_CHANGE_TEXT_FADE_OUT_IN: u32 = 41u32;
const AO_IM_CHANGE_IMAGE_FADE_OUT_IN: u32 = 42u32;
const AO_IM_PULSE_ALPHA: u32 = 43u32;
const AO_IM_PULSE_BORDER_ALPHA: u32 = 44u32;
const AO_IM_MOUSE_OVER_MOVE: u32 = 45u32;
const AO_IM_MOUSE_OVER_SCALE: u32 = 46u32;
const AO_IM_MOUSE_OVER_SHOW_BORDER: u32 = 47u32;
const AO_IM_MOUSE_OVER_PULSE_COLOR: u32 = 48u32;
const AO_IM_MOUSE_OVER_PULSE_BORDER: u32 = 49u32;
const AO_IM_MOUSE_OVER_PULSE_BORDER_ALPHA: u32 = 50u32;
const AO_IM_MOUSE_OVER_FADE_IN: u32 = 51u32;
const AO_IM_FIXED_MESSAGE_ON_MOUSE_OVER: u32 = 52u32;
const AO_IM_FIXED_MESSAGE_ON_CLICK: u32 = 53u32;
const AO_IM_MESSAGE: u32 = 54u32;
const AO_IMGUI: u32 = 55u32;
const AO_IM_ELEMENT: u32 = 56u32;
const AO_IM_CONTAINER: u32 = 57u32;
const AO_IM_DIVIDER: u32 = 58u32;
const AO_IM_IMAGE: u32 = 59u32;
const AO_IM_TEXT: u32 = 60u32;
const AO_IM_TEXT_SELECTION_LIST: u32 = 61u32;
const AO_IM_SPACER: u32 = 62u32;
const AO_GAME_OBJECT: u32 = 11u32;
const AO_AMBIENT_SOUND_OBJECT: u32 = 6u32;
const AO_CAMERA_OBJECT: u32 = 7u32;
const AO_DECAL_OBJECT: u32 = 8u32;
const AO_DYNAMIC_LIGHT_OBJECT: u32 = 9u32;
const AO_ENV_OBJECT: u32 = 10u32;
const AO_GROUP_OBJECT: u32 = 12u32;
const AO_HOTSPOT_OBJECT: u32 = 13u32;
const AO_ITEM_OBJECT: u32 = 14u32;
const AO_LIGHT_PROBE_OBJECT: u32 = 15u32;
const AO_LIGHT_VOLUME_OBJECT: u32 = 16u32;
const AO_MOVEMENT_OBJECT: u32 = 17u32;
const AO_NAVMESH_CONNECTION_OBJECT: u32 = 18u32;
const AO_NAVMESH_HINT_OBJECT: u32 = 19u32;
const AO_NAVMESH_REGION_OBJECT: u32 = 20u32;
const AO_PATH_POINT_OBJECT: u32 = 21u32;
const AO_PLACEHOLDER_OBJECT: u32 = 22u32;
const AO_REFLECTION_CAPTURE_OBJECT: u32 = 23u32;
const AO_RIGGED_OBJECT: u32 = 24u32;
const AO_TERRAIN_OBJECT: u32 = 25u32;
const AO_IGNORED: u32 = 66u32;
const AO_IVEC2: u32 = 2u32;
const AO_IVEC3: u32 = 3u32;
const AO_IVEC4: u32 = 4u32;
const AO_ATTACK_SCRIPT_GETTER: u32 = 26u32;
const AO_BONE_TRANSFORM: u32 = 27u32;
const AO_QUATERNION: u32 = 28u32;
const AO_VEC2: u32 = 29u32;
const AO_VEC4: u32 = 1u32;
const AO_NAV_PATH: u32 = 30u32;
const AO_MAT4: u32 = 31u32;
const AO_JSON: u32 = 32u32;
const AO_REGISTERED_VALUE: u32 = 33u32;
const AO_FONTSETUP: u32 = 34u32;
const AO_MODLEVEL: u32 = 35u32;
const AO_TEXTUREASSETREF: u32 = 36u32;
const AO_MODID: u32 = 37u32;
const AO_SPAWNERITEM: u32 = 38u32;
const WARNING: u32 = 8u32;
const OK_CANCEL: u32 = 1u32;
const AO_UNKNOWN: u32 = 67u32;
const AS_TYPEID_SCRIPTOBJECT: u32 = 134217728u32;
const AS_TYPEID_TEMPLATE: u32 = 268435456u32;
const TO_UNKNOWN: u32 = 1u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const VP_GLOBAL: u32 = 0u32;
const VP_ARRAY: u32 = 2u32;
const AO_DICTIONARY: u32 = 65u32;
const VP_SCRIPT_OBJECT: u32 = 1u32;
const AS_GM_ALWAYS_CREATE: u32 = 2u32;
const AO_IMUI_IMAGE: u32 = 63u32;
const AO_IMUI_TEXT: u32 = 64u32;
const AS_TYPEID_DOUBLE: u32 = 11u32;

// StringFromErrType
pub(crate) unsafe extern "C" fn string_from_err_type(output: Ptr, type_value: u32) -> Ptr {
    unsafe {
        {
            match type_value as i32 {
                key if key == (ERR as i32) => {
                    ffi::init_basic_string(output, c_text(c"ERR"));
                    return output;
                }
                key if key == (WARN as i32) => {
                    ffi::init_basic_string(output, c_text(c"WARN"));
                    return output;
                }
                key if key == (INFO as i32) => {
                    ffi::init_basic_string(output, c_text(c"INFO"));
                    return output;
                }
                _ => {}
            }
        }
        ffi::init_basic_string(output, c_text(c""));
        output
    }
}

// ASErrReport::ASErrReport
pub(crate) unsafe extern "C" fn initialize_as_err_report_as_err_report(this: Ptr, err_line: Ptr) {
    unsafe {
        crate::text::empty(this.add(AS_ERR_REPORT_MESSAGE));
        crate::text::empty(this.add(AS_ERR_REPORT_FILE_NAME));
        // Lines are like this:
        // script (544, 20) : INFO : Compiling const float offset
        let open_paren: u64 = ffi::basic_string_find(err_line, 40i8);
        let comma: u64 = ffi::basic_string_find(err_line, 44i8);
        let first_num_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let first_num = first_num_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                err_line,
                open_paren.wrapping_add(1i32 as u64),
                comma.wrapping_sub(open_paren).wrapping_sub(1i32 as u64),
            );
        });
        let close_paren: u64 = ffi::basic_string_find(err_line, 41i8);
        let second_num_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let second_num = second_num_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                err_line,
                comma.wrapping_add(2i32 as u64),
                close_paren.wrapping_sub(comma).wrapping_sub(2i32 as u64),
            );
        });
        let first_colon: u64 = ffi::basic_string_find(err_line, 58i8);
        let second_colon: u64 =
            ffi::basic_string_find_2(err_line, 58i8, first_colon.wrapping_add(1i32 as u64));
        let type_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let type_str = type_str_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                err_line,
                first_colon.wrapping_add(2i32 as u64),
                second_colon
                    .wrapping_sub(first_colon)
                    .wrapping_sub(3i32 as u64),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                this.add(AS_ERR_REPORT_MESSAGE),
                tmp.create(|dst| {
                    ffi::basic_string_substr_2(
                        dst,
                        err_line,
                        second_colon.wrapping_add(2i32 as u64),
                    );
                }),
            );
        }
        *this.add(AS_ERR_REPORT_LINE_NUMBER).cast::<u32>() =
            ffi::atoi(view::characters(first_num).first) as u32;
        *this.add(AS_ERR_REPORT_COLUMN_NUMBER).cast::<u32>() =
            ffi::atoi(view::characters(second_num).first) as u32;
        if ffi::std_equal(type_str, c_text(c"ERR ")) {
            *this.add(AS_ERR_REPORT_TYPE).cast::<u32>() = ERR;
        } else {
            if ffi::std_equal(type_str, c_text(c"WARN")) {
                *this.add(AS_ERR_REPORT_TYPE).cast::<u32>() = WARN;
            } else {
                if ffi::std_equal(type_str, c_text(c"INFO")) {
                    *this.add(AS_ERR_REPORT_TYPE).cast::<u32>() = INFO;
                }
            }
        }
    }
}

// CorrectASError
pub(crate) unsafe extern "C" fn correct_as_error(
    output: Ptr,
    input_error: Ptr,
    script_file: Ptr,
) -> Ptr {
    unsafe {
        // Break down error message into a list of errors
        let errors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let errors = errors_storage.create(|dst| {
            ffi::init_list(dst);
        });
        {
            let mut line_break: u64 = 0i32 as u64;
            let input_error_size: u32 = view::characters(input_error).len() as u32;
            'cycle_1: loop {
                {
                    let mut next_line_break: u64 = ffi::basic_string_find_2(
                        input_error,
                        10i8,
                        line_break.wrapping_add(1i32 as u64),
                    );
                    if next_line_break == 18446744073709551615u64 {
                        next_line_break = input_error_size as u64;
                    }
                    if next_line_break.wrapping_sub(line_break) < (10i32 as u64) {
                        break 'cycle_1;
                    }
                    let err_line_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let err_line = err_line_storage.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            input_error,
                            line_break,
                            next_line_break.wrapping_sub(line_break),
                        );
                    });
                    {
                        let tmp = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_as_err_report)));
                        ffi::list_push_back(
                            errors,
                            tmp.create(|dst| {
                                ffi::init_as_err_report(dst, err_line);
                            }),
                        );
                    }
                    line_break = next_line_break;
                }
                if !(line_break != (input_error_size as u64)) {
                    break;
                }
            }
        }
        // Correct line numbers and file names
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, errors);
            });
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_2.create(|dst| {
                        ffi::list_end(dst, errors);
                    }),
                )
            } {
                {
                    let err: Ptr = ffi::list_iterator_star(iter);
                    let line_file_storage = std::pin::pin!(Storage::<4112>::new(None));
                    let line_file = line_file_storage.create(|dst| {
                        ffi::script_file_get_corrected_line(
                            dst,
                            script_file,
                            *err.add(AS_ERR_REPORT_LINE_NUMBER).cast::<u32>(),
                        );
                    });
                    *err.add(AS_ERR_REPORT_LINE_NUMBER).cast::<u32>() =
                        *line_file.add(LINE_FILE_LINE_NUMBER).cast::<u32>();
                    ffi::basic_string_assign_2(
                        err.add(AS_ERR_REPORT_FILE_NAME),
                        ffi::path_get_full_path(line_file.add(LINE_FILE_FILE)),
                    );
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign(
                            err.add(AS_ERR_REPORT_FILE_NAME),
                            tmp_3.create(|dst| {
                                ffi::basic_string_substr_2(
                                    dst,
                                    err.add(AS_ERR_REPORT_FILE_NAME),
                                    (ffi::basic_string_rfind(
                                        err.add(AS_ERR_REPORT_FILE_NAME),
                                        47i8,
                                    ))
                                    .wrapping_add(1i32 as u64),
                                );
                            }),
                        );
                    }
                }
                ffi::list_iterator_next(iter);
            }
        }
        // Create new error message string
        let err_message_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let err_message = err_message_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        {
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = iter_2_storage.create(|dst| {
                ffi::list_begin(dst, errors);
            });
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter_2,
                    tmp_4.create(|dst| {
                        ffi::list_end(dst, errors);
                    }),
                )
            } {
                {
                    let err_2: Ptr = ffi::list_iterator_star(iter_2);
                    if (*err_2.add(AS_ERR_REPORT_TYPE).cast::<u32>() as i32) != (INFO as i32) {
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::std_append(
                                ffi::std_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append(
                                            ffi::std_append(
                                                ffi::basic_ostream_append(
                                                    ffi::std_append(
                                                        ffi::std_append_2(
                                                            ffi::std_append(
                                                                ffi::std_append_2(
                                                                    ffi::std_append(oss, c_text(c"    ")),
                                                                     tmp_5.create(|dst|{
                                                                        ffi::string_from_err_type(dst, *err_2.add(AS_ERR_REPORT_TYPE).cast::<u32>());
                                                                    })
                                                                ),
                                                                 c_text(c": ")
                                                            ),
                                                             err_2.add(AS_ERR_REPORT_FILE_NAME)
                                                        ),
                                                         c_text(c" (")
                                                    ),
                                                     *err_2.add(AS_ERR_REPORT_LINE_NUMBER).cast::<u32>()
                                                ),
                                                 c_text(c", ")
                                            ),
                                             *err_2.add(AS_ERR_REPORT_COLUMN_NUMBER).cast::<u32>()
                                        ),
                                         c_text(c") ")
                                    ),
                                     err_2.add(AS_ERR_REPORT_MESSAGE)
                                ),
                                 c_text(c"\x0a")
                            );
                        }
                    } else {
                        ffi::std_append(
                            ffi::std_append_2(oss, err_2.add(AS_ERR_REPORT_MESSAGE)),
                            c_text(c"\x0a"),
                        );
                    }
                }
                ffi::list_iterator_next(iter_2);
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    err_message,
                    tmp_6.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }),
                );
            }
        }
        ffi::init_basic_string_3(output, err_message);
        output
    }
}

// ASModule::CompileScript
pub(crate) unsafe extern "C" fn as_module_compile_script(this: Ptr, path: Ptr) -> i32 {
    crate::script_state::forget_layout(this);
    unsafe {
        lookups::clear_variables(this);
        lookups::clear_functions(this);
        let mut retry: bool = true;
        while retry {
            if !(ffi::as_i_script_module_get_engine(*this.add(AS_MODULE_MODULE).cast::<Ptr>()))
                .is_null()
            {
                let engine: Ptr =
                    ffi::as_i_script_module_get_engine(*this.add(AS_MODULE_MODULE).cast::<Ptr>());
                ffi::as_i_script_module_discard(*this.add(AS_MODULE_MODULE).cast::<Ptr>());
                ffi::as_module_attach_to_engine(this, engine);
            }
            // Load the script file, along with all its include files
            let script_file: Ptr = ffi::script_file_util_get_script_file(path);
            *this.add(AS_MODULE_SCRIPT_FILE_PTR).cast::<Ptr>() = script_file;
            *this.add(AS_MODULE_MODIFIED).cast::<i64>() = *script_file
                .add(SCRIPT_FILE_LATEST_MODIFICATION)
                .cast::<i64>();
            // Hash the contents of the script, and use that to find the storage location
            // of the script bytecode
            let mut last_slash: i32 = 0i32;
            let original_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let original_path = original_path_storage.create(|dst| {
                ffi::path_get_original_path_str(dst, path);
            });
            {
                let mut i: i32 = view::characters(original_path)
                    .len()
                    .wrapping_sub(2i32 as u64) as i32;
                'cycle_2: while i >= 0i32 {
                    {
                        if ((*(view::characters(original_path).get(i as u64)).cast::<i8>() as i32)
                            == (47i8 as i32))
                            || ((*(view::characters(original_path).get(i as u64)).cast::<i8>()
                                as i32)
                                == (92i8 as i32))
                        {
                            last_slash = i.wrapping_add(1i32);
                            break 'cycle_2;
                        }
                    }
                    i = i.wrapping_sub(1i32);
                }
            }
            let script_name: Ptr = view::characters(original_path).get(last_slash as u64);
            if crate::internal::config::lookup::boolean("dump_include_scripts") {
                let debug_script_path_storage =
                    std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                let debug_script_path = debug_script_path_storage.create(|dst| {
                    ffi::init_basic_stringstream(dst);
                });
                {
                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_append(
                        ffi::std_append(
                            ffi::std_append(
                                ffi::std_append(
                                    debug_script_path.add(16),
                                    view::characters(tmp_3.create(|dst| {
                                        ffi::get_write_path(
                                            dst,
                                            tmp_2.create(|dst| {
                                                ffi::path_get_modsource(
                                                    dst,
                                                    script_file.add(SCRIPT_FILE_FILE_PATH),
                                                );
                                            }),
                                        );
                                    }))
                                    .first,
                                ),
                                c_text(c"Data/ScriptDebug/"),
                            ),
                            script_name,
                        ),
                        c_text(c".full.as"),
                    );
                }
                let debug_script_file: Ptr = {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::my_fopen(
                        view::characters(tmp_4.create(|dst| {
                            ffi::basic_stringstream_str(dst, debug_script_path);
                        }))
                        .first,
                        c_text(c"wb"),
                    )
                };
                {
                    crate::logging::Line::new(INFO_2, b"__", b"asmodule.cpp", 343)
                        .bytes(b"Dumping script ")
                        .c_string(script_name)
                        .newline();
                }
                if !debug_script_file.is_null() {
                    ffi::fwrite(
                        view::characters(script_file.add(SCRIPT_FILE_CONTENTS)).first,
                        1u64,
                        view::characters(script_file.add(SCRIPT_FILE_CONTENTS)).len(),
                        debug_script_file,
                    );
                    ffi::fclose(debug_script_file);
                }
            }
            let k_buf_size: i32 = 512i32;
            let buf_storage = std::pin::pin!(Storage::<512>::new(None));
            let buf = buf_storage.zeroed();
            {
                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    k_buf_size,
                    c_text(c"%sData/ScriptBytecode/%s.bytecode"),
                    view::characters(tmp_7.create(|dst| {
                        ffi::get_write_path(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::path_get_modsource(
                                    dst,
                                    script_file.add(SCRIPT_FILE_FILE_PATH),
                                );
                            }),
                        );
                    }))
                    .first,
                    script_name,
                );
            }
            let hash = *script_file.add(SCRIPT_FILE_HASH).cast::<u64>();
            let movement = bytecode::key(this, path, hash);
            let bytecode_loaded = movement.as_ref().is_some_and(|key| {
                bytecode::cached(this, key, script_file.add(SCRIPT_FILE_CONTENTS))
            }) || bytecode::legacy(this, buf, hash);
            if bytecode_loaded {
                retry = false;
            }
            if !bytecode_loaded {
                let script_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let script = script_storage.create(|dst| {
                    ffi::init_basic_string_4(dst, script_file.add(SCRIPT_FILE_CONTENTS));
                });
                // Get the last section of the path and store it for pretty filename display
                let last_slash_pos: i32 = {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_rfind(
                        tmp_12.create(|dst| {
                            ffi::path_get_full_path_str(dst, path);
                        }),
                        47i8,
                    ) as i32
                };
                let filename_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let filename = {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    filename_storage.create(|dst| {
                        ffi::basic_string_substr_2(
                            dst,
                            tmp_13.create(|dst| {
                                ffi::path_get_full_path_str(dst, path);
                            }),
                            last_slash_pos.wrapping_add(1i32) as u64,
                        );
                    })
                };
                // Add the script contents to the module
                let mut r: i32 = ffi::as_i_script_module_add_script_section(
                    *this.add(AS_MODULE_MODULE).cast::<Ptr>(),
                    c_text(c"script"),
                    view::characters(script).get(0i32 as u64),
                    view::characters(script).len(),
                );
                if r < 0i32 {
                    let k_buf_size_2: i32 = 512i32;
                    let buf_2_storage = std::pin::pin!(Storage::<512>::new(None));
                    let buf_2 = buf_2_storage.zeroed();
                    ffi::format_string(
                        buf_2,
                        k_buf_size_2,
                        c_text(c"Error in \x22%s\x22"),
                        view::characters(filename).first,
                    );
                    ffi::fatal_error(buf_2, c_text(c"AddScriptSection() failed"));
                    return 1i32.wrapping_neg();
                }
                // Clear error messages
                ffi::basic_string_clear(
                    *this
                        .add(AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING)
                        .cast::<Ptr>(),
                );
                // Compile the module
                r = ffi::as_i_script_module_build(*this.add(AS_MODULE_MODULE).cast::<Ptr>());
                if (r < 0i32)
                    || !(view::characters(
                        *this
                            .add(AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING)
                            .cast::<Ptr>(),
                    )
                    .is_empty())
                {
                    let title_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let title = {
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_19 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        title_storage.create(|dst| {
                            ffi::std_add_4(
                                dst,
                                tmp_17.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_16.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_15.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        tmp_14.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                if r < 0i32 {
                                                                    c_text(c"Error")
                                                                } else {
                                                                    c_text(c"Warnings")
                                                                },
                                                            );
                                                        }),
                                                        c_text(c" in \x22"),
                                                    );
                                                }),
                                                filename,
                                            );
                                        }),
                                        c_text(c"\x22 from "),
                                    );
                                }),
                                tmp_19.create(|dst| {
                                    ffi::mod_loading_get_mod_name(
                                        dst,
                                        ffi::mod_loading_instance(),
                                        tmp_18.create(|dst| {
                                            ffi::path_get_modsource(
                                                dst,
                                                script_file.add(SCRIPT_FILE_FILE_PATH),
                                            );
                                        }),
                                    );
                                }),
                            );
                        })
                    };
                    let details_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let details = details_storage.create(|dst| {
                        ffi::correct_as_error(
                            dst,
                            *this
                                .add(AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING)
                                .cast::<Ptr>(),
                            script_file,
                        );
                    });
                    if {
                        let tmp_20 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        !(ffi::config_has_key(
                            ffi::global_config(),
                            c_text(c"list_include_files_when_logging_mod_errors"),
                        )) || ffi::string_variant_to_bool(ffi::config_at(
                            ffi::global_config(),
                            tmp_20.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"list_include_files_when_logging_mod_errors"),
                                );
                            }),
                        ))
                    } {
                        let includes_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let includes = includes_storage.create(|dst| {
                            ffi::script_file_get_mod_pollution_information(dst, script_file);
                        });
                        if !view::characters(includes).is_empty() {
                            {
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_add_assign(
                                    details,
                                    tmp_21.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"\x0a\x0aIncluded mod scripts\x0a"),
                                            includes,
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    let response: u32 = ffi::display_error(
                        view::characters(title).first,
                        view::characters(details).first,
                        OK_CANCEL_RETRY,
                    );
                    if (r < 0i32) && ((response as i32) != (RETRY as i32)) {
                        return 1i32.wrapping_neg();
                    }
                    if (response as i32) == (CONTINUE_VALUE as i32) {
                        retry = false;
                    }
                } else {
                    // Compile successful!
                    retry = false;
                }
                if r >= 0
                    && let Some(key) = movement
                {
                    bytecode::remember(this, key, script);
                }
            }
            ffi::path_assign_2(this.add(AS_MODULE_SCRIPT_PATH), path);
        }
        0i32
    }
}
// ASModule::SourceChanged
pub(crate) unsafe extern "C" fn as_module_source_changed(this: Ptr) -> bool {
    unsafe {
        ffi::script_file_util_get_latest_modification(this.add(AS_MODULE_SCRIPT_PATH))
            > *this.add(AS_MODULE_MODIFIED).cast::<i64>()
    }
}

// ScriptObject::Populate
pub(crate) unsafe extern "C" fn script_object_populate(
    this: Ptr,
    obj: Ptr,
    handle_var_list: Ptr,
    module: Ptr,
) {
    unsafe {
        let fields = this.add(SCRIPT_OBJECT_STORAGE);
        for i in 0..ffi::as_i_script_object_get_property_count(obj) {
            let name = ffi::as_i_script_object_get_property_name(obj, i);
            let id = ffi::as_i_script_object_get_property_type_id(obj, i);
            let addr = ffi::as_i_script_object_get_address_of_property(obj, i);
            saved::VALUES.list_emplace(fields, |record| {
                initialize_var_storage_var_storage(record);
                fill_var(record, name, id, addr, handle_var_list, module);
            });
        }
    }
}

// VarStorage::GetString
pub(crate) unsafe extern "C" fn var_storage_get_string(output: Ptr, this: Ptr, depth: u32) -> Ptr {
    unsafe {
        let type_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let type_str = type_str_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let val_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let val_str = val_str_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_BOOL as i32) {
            ffi::basic_string_assign_2(type_str, c_text(c"bool"));
            ffi::basic_string_assign_2(
                val_str,
                if *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<bool>() {
                    c_text(c"true")
                } else {
                    c_text(c"false")
                },
            );
        } else {
            if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_INT8 as i32) {
                ffi::basic_string_assign_2(type_str, c_text(c"int8"));
                ffi::std_append_3(
                    oss,
                    *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<i8>(),
                );
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        val_str,
                        tmp.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss);
                        }),
                    );
                }
            } else {
                if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_INT16 as i32) {
                    ffi::basic_string_assign_2(type_str, c_text(c"int16"));
                    ffi::basic_ostream_append_2(
                        oss,
                        *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<i16>(),
                    );
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign(
                            val_str,
                            tmp_2.create(|dst| {
                                ffi::basic_ostringstream_str(dst, oss);
                            }),
                        );
                    }
                } else {
                    if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_INT32 as i32) {
                        ffi::basic_string_assign_2(type_str, c_text(c"int32"));
                        ffi::basic_ostream_append_3(
                            oss,
                            *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<i32>(),
                        );
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                val_str,
                                tmp_3.create(|dst| {
                                    ffi::basic_ostringstream_str(dst, oss);
                                }),
                            );
                        }
                    } else {
                        if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_INT64 as i32) {
                            ffi::basic_string_assign_2(type_str, c_text(c"int64"));
                            ffi::basic_ostream_append_4(
                                oss,
                                *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<i64>(),
                            );
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    val_str,
                                    tmp_4.create(|dst| {
                                        ffi::basic_ostringstream_str(dst, oss);
                                    }),
                                );
                            }
                        } else {
                            if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                == (VS_UINT8 as i32)
                            {
                                ffi::basic_string_assign_2(type_str, c_text(c"uint8"));
                                ffi::std_append_4(
                                    oss,
                                    *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<u8>(),
                                );
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign(
                                        val_str,
                                        tmp_5.create(|dst| {
                                            ffi::basic_ostringstream_str(dst, oss);
                                        }),
                                    );
                                }
                            } else {
                                if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                    == (VS_UINT16 as i32)
                                {
                                    ffi::basic_string_assign_2(type_str, c_text(c"uint16"));
                                    ffi::basic_ostream_append_5(
                                        oss,
                                        *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>()).cast::<u16>(),
                                    );
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign(
                                            val_str,
                                            tmp_6.create(|dst| {
                                                ffi::basic_ostringstream_str(dst, oss);
                                            }),
                                        );
                                    }
                                } else {
                                    if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                        == (VS_UINT32 as i32)
                                    {
                                        ffi::basic_string_assign_2(type_str, c_text(c"uint32"));
                                        ffi::basic_ostream_append(
                                            oss,
                                            *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>())
                                                .cast::<u32>(),
                                        );
                                        {
                                            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::basic_string_assign(
                                                val_str,
                                                tmp_7.create(|dst| {
                                                    ffi::basic_ostringstream_str(dst, oss);
                                                }),
                                            );
                                        }
                                    } else {
                                        if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                            == (VS_UINT64 as i32)
                                        {
                                            ffi::basic_string_assign_2(type_str, c_text(c"uint64"));
                                            ffi::basic_ostream_append_6(
                                                oss,
                                                *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>())
                                                    .cast::<u64>(),
                                            );
                                            {
                                                let tmp_8 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_assign(
                                                    val_str,
                                                    tmp_8.create(|dst| {
                                                        ffi::basic_ostringstream_str(dst, oss);
                                                    }),
                                                );
                                            }
                                        } else {
                                            if (*this.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                                == (VS_FLOAT as i32)
                                            {
                                                ffi::basic_string_assign_2(
                                                    type_str,
                                                    c_text(c"float"),
                                                );
                                                ffi::basic_ostream_append_7(
                                                    oss,
                                                    *(*this.add(VAR_STORAGE_VAR).cast::<Ptr>())
                                                        .cast::<f32>(),
                                                );
                                                {
                                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::basic_string_assign(
                                                        val_str,
                                                        tmp_9.create(|dst| {
                                                            ffi::basic_ostringstream_str(dst, oss);
                                                        }),
                                                    );
                                                }
                                            } else {
                                                if (*this.add(VAR_STORAGE_TYPE).cast::<u32>()
                                                    as i32)
                                                    == (VS_ENUM as i32)
                                                {
                                                    ffi::basic_string_assign_2(
                                                        type_str,
                                                        c_text(c"enum"),
                                                    );
                                                    {
                                                        let mut i: i32 = 0i32;
                                                        while i < *this
                                                            .add(VAR_STORAGE_SIZE)
                                                            .cast::<i32>()
                                                        {
                                                            {
                                                                ffi::std_append(
                                                                    ffi::std_append_3(
                                                                        oss,
                                                                        *(array_element::<1>(
                                                                            *this
                                                                                .add(
                                                                                    VAR_STORAGE_VAR,
                                                                                )
                                                                                .cast::<Ptr>(),
                                                                            i as isize,
                                                                        ))
                                                                        .cast::<i8>(),
                                                                    ),
                                                                    c_text(c" "),
                                                                );
                                                            }
                                                            i = i.wrapping_add(1i32);
                                                        }
                                                    }
                                                    {
                                                        let tmp_10 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::basic_string_assign(
                                                            val_str,
                                                            tmp_10.create(|dst| {
                                                                ffi::basic_ostringstream_str(
                                                                    dst, oss,
                                                                );
                                                            }),
                                                        );
                                                    }
                                                } else {
                                                    if (*this.add(VAR_STORAGE_TYPE).cast::<u32>()
                                                        as i32)
                                                        == (VS_APP_OBJ as i32)
                                                    {
                                                        let ao: Ptr = *this
                                                            .add(VAR_STORAGE_VAR)
                                                            .cast::<Ptr>();
                                                        if (*ao.add(APP_OBJECT_TYPE).cast::<u32>()
                                                            as i32)
                                                            == (AO_VEC3 as i32)
                                                        {
                                                            ffi::basic_string_assign_2(
                                                                type_str,
                                                                c_text(c"vec3"),
                                                            );
                                                            let vec: Ptr = *ao
                                                                .add(APP_OBJECT_VAR)
                                                                .cast::<Ptr>();
                                                            ffi::std_append(
                                                                ffi::basic_ostream_append_7(
                                                                    ffi::std_append(
                                                                        ffi::basic_ostream_append_7(
                                                                            ffi::std_append(
                                                                                ffi::basic_ostream_append_7(
                                                                                    ffi::std_append(oss, c_text(c"[")),
                                                                                     *(vec.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                                                                                ),
                                                                                 c_text(c", ")
                                                                            ),
                                                                             *(vec.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                                                                        ),
                                                                         c_text(c", ")
                                                                    ),
                                                                     *(vec.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                                                ),
                                                                 c_text(c"]")
                                                            );
                                                            {
                                                                let tmp_11 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::basic_string_assign(
                                                                    val_str,
                                                                     tmp_11.create(|dst|{ffi::basic_ostringstream_str(dst, oss);})
                                                                );
                                                            }
                                                        } else {
                                                            if (*ao
                                                                .add(APP_OBJECT_TYPE)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AO_STRING as i32)
                                                            {
                                                                ffi::basic_string_assign_2(
                                                                    type_str,
                                                                    c_text(c"string"),
                                                                );
                                                                let str_value: Ptr = *ao
                                                                    .add(APP_OBJECT_VAR)
                                                                    .cast::<Ptr>();
                                                                {
                                                                    let tmp_12 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_13 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    ffi::basic_string_assign(
                                                                        val_str,
                                                                         tmp_13.create(|dst|{
                                                                            ffi::std_add_2(
                                                                                dst,
                                                                                 tmp_12.create(|dst|{ffi::std_add(dst, c_text(c"\x22"), str_value);}),
                                                                                 c_text(c"\x22")
                                                                            );
                                                                        })
                                                                    );
                                                                }
                                                            } else {
                                                                ffi::basic_string_assign_2(
                                                                    type_str,
                                                                    c_text(c"unknown app object"),
                                                                );
                                                            }
                                                        }
                                                    } else {
                                                        if (*this
                                                            .add(VAR_STORAGE_TYPE)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (VS_SCRIPT_OBJ as i32)
                                                        {
                                                            ffi::basic_string_assign_2(
                                                                type_str,
                                                                c_text(c"script object"),
                                                            );
                                                            let total_storage =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string,)
                                                                ));
                                                            let total =
                                                                total_storage.create(|dst| {
                                                                    ffi::init_basic_string_2(dst);
                                                                });
                                                            {
                                                                let mut i_2: u32 = 0i32 as u32;
                                                                while i_2 < depth {
                                                                    {
                                                                        ffi::basic_string_add_assign_2(total, c_text(c"    "));
                                                                    }
                                                                    i_2 = i_2.wrapping_add(1u32);
                                                                }
                                                            }
                                                            let so: Ptr = *this
                                                                .add(VAR_STORAGE_VAR)
                                                                .cast::<Ptr>();
                                                            {
                                                                let tmp_14 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                let tmp_15 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                let tmp_16 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::basic_string_add_assign(
                                                                    total,
                                                                     tmp_16.create(|dst|{
                                                                        ffi::std_add_2(
                                                                            dst,
                                                                             tmp_15.create(|dst|{
                                                                                ffi::std_add_3(
                                                                                    dst,
                                                                                     tmp_14.create(|dst|{
                                                                                        ffi::std_add_5(dst, so.add(SCRIPT_OBJECT_TYPE_NAME), c_text(c" "));
                                                                                    }),
                                                                                     this.add(VAR_STORAGE_NAME)
                                                                                );
                                                                            }),
                                                                             c_text(c":")
                                                                        );
                                                                    })
                                                                );
                                                            }
                                                            let iter_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let iter = iter_storage.create(|dst| {
                                                                ffi::list_begin_2(
                                                                    dst,
                                                                    so.add(SCRIPT_OBJECT_STORAGE),
                                                                );
                                                            });
                                                            while {
                                                                let tmp_17 = std::pin::pin!(
                                                                    Storage::<8>::new(None)
                                                                );
                                                                ffi::std_different_2(
                                                                    iter,
                                                                     tmp_17.create(|dst|{ffi::list_end_2(dst, so.add(SCRIPT_OBJECT_STORAGE));})
                                                                )
                                                            } {
                                                                {
                                                                    ffi::basic_string_add_assign_2(
                                                                        total,
                                                                        c_text(c"\x0a"),
                                                                    );
                                                                    {
                                                                        let tmp_18=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        ffi::basic_string_add_assign(
                                                                            total,
                                                                             tmp_18.create(|dst|{
                                                                                ffi::var_storage_get_string(
                                                                                    dst,
                                                                                     ffi::list_iterator_star_2(iter),
                                                                                     depth.wrapping_add(1i32 as u32)
                                                                                );
                                                                            })
                                                                        );
                                                                    }
                                                                }
                                                                ffi::list_iterator_next_2(iter);
                                                            }
                                                            ffi::init_basic_string_3(output, total);
                                                            return output;
                                                        } else {
                                                            if (*this
                                                                .add(VAR_STORAGE_TYPE)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (VS_APP_OBJ_HANDLE as i32)
                                                            {
                                                                ffi::basic_string_assign_2(
                                                                    type_str,
                                                                    c_text(c"app obj handle"),
                                                                );
                                                            } else {
                                                                if (*this
                                                                    .add(VAR_STORAGE_TYPE)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (VS_TEMPLATE as i32)
                                                                {
                                                                    let to: Ptr = *this
                                                                        .add(VAR_STORAGE_VAR)
                                                                        .cast::<Ptr>();
                                                                    if (*to
                                                                        .add(TEMPLATE_OBJECT_TYPE)
                                                                        .cast::<u32>()
                                                                        as i32)
                                                                        == (TO_ARRAY as i32)
                                                                    {
                                                                        ffi::basic_string_assign_2(
                                                                            type_str,
                                                                            c_text(c"array"),
                                                                        );
                                                                        {
                                                                            let tmp_19=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let tmp_20=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::basic_string_add_assign(
                                                                                type_str,
                                                                                 tmp_20.create(|dst|{
                                                                                    ffi::std_add_2(
                                                                                        dst,
                                                                                         tmp_19.create(|dst|{
                                                                                            ffi::std_add(dst, c_text(c"<"), to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME));
                                                                                        }),
                                                                                         c_text(c">")
                                                                                    );
                                                                                })
                                                                            );
                                                                        }
                                                                        let total_2_storage=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        let total_2=total_2_storage.create(|dst|{ffi::init_basic_string_2(dst);});
                                                                        {
                                                                            let mut i_3: u32 =
                                                                                0i32 as u32;
                                                                            while i_3 < depth {
                                                                                {
                                                                                    ffi::basic_string_add_assign_2(total_2, c_text(c"    "));
                                                                                }
                                                                                i_3 = i_3
                                                                                    .wrapping_add(
                                                                                        1u32,
                                                                                    );
                                                                            }
                                                                        }
                                                                        {
                                                                            let tmp_21=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let tmp_22=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let tmp_23=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::basic_string_add_assign(
                                                                                total_2,
                                                                                 tmp_23.create(|dst|{
                                                                                    ffi::std_add_2(
                                                                                        dst,
                                                                                         tmp_22.create(|dst|{
                                                                                            ffi::std_add_3(
                                                                                                dst,
                                                                                                 tmp_21.create(|dst|{ffi::std_add_5(dst, type_str, c_text(c" "));}),
                                                                                                 this.add(VAR_STORAGE_NAME)
                                                                                            );
                                                                                        }),
                                                                                         c_text(c":")
                                                                                    );
                                                                                })
                                                                            );
                                                                        }
                                                                        let storage: Ptr = *to
                                                                            .add(
                                                                                TEMPLATE_OBJECT_VAR,
                                                                            )
                                                                            .cast::<Ptr>();
                                                                        let iter_2_storage = std::pin::pin!(
                                                                            Storage::<8>::new(None)
                                                                        );
                                                                        let iter_2 = iter_2_storage
                                                                            .create(|dst| {
                                                                                ffi::list_begin_2(
                                                                                    dst, storage,
                                                                                );
                                                                            });
                                                                        while {
                                                                            let tmp_24 = std::pin::pin!(
                                                                                Storage::<8>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            ffi::std_different_2(iter_2, tmp_24.create(|dst|{ffi::list_end_2(dst, storage);}))
                                                                        } {
                                                                            {
                                                                                ffi::basic_string_add_assign_2(total_2, c_text(c"\x0a"));
                                                                                {
                                                                                    let tmp_25=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                    ffi::basic_string_add_assign(
                                                                                        total_2,
                                                                                         tmp_25.create(|dst|{
                                                                                            ffi::var_storage_get_string(
                                                                                                dst,
                                                                                                 ffi::list_iterator_star_2(iter_2),
                                                                                                 depth.wrapping_add(1i32 as u32)
                                                                                            );
                                                                                        })
                                                                                    );
                                                                                }
                                                                            }
                                                                            ffi::list_iterator_next_2(iter_2);
                                                                        }
                                                                        ffi::init_basic_string_3(
                                                                            output, total_2,
                                                                        );
                                                                        return output;
                                                                    } else {
                                                                        ffi::basic_string_assign_2(
                                                                            type_str,
                                                                            c_text(c"template"),
                                                                        );
                                                                    }
                                                                    {
                                                                        let tmp_26=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        let tmp_27=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        ffi::basic_string_add_assign(
                                                                            type_str,
                                                                             tmp_27.create(|dst|{
                                                                                ffi::std_add_2(
                                                                                    dst,
                                                                                     tmp_26.create(|dst|{
                                                                                        ffi::std_add(dst, c_text(c"<"), to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME));
                                                                                    }),
                                                                                     c_text(c">")
                                                                                );
                                                                            })
                                                                        );
                                                                    }
                                                                } else {
                                                                    ffi::basic_string_assign_2(
                                                                        type_str,
                                                                        c_text(c"unknown"),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let total_3_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let total_3 = total_3_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        {
            let mut i_4: u32 = 0i32 as u32;
            while i_4 < depth {
                {
                    ffi::basic_string_add_assign_2(total_3, c_text(c"    "));
                }
                i_4 = i_4.wrapping_add(1u32);
            }
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign(
                total_3,
                tmp_31.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_30.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_29.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_28.create(|dst| {
                                            ffi::std_add_5(dst, type_str, c_text(c" "));
                                        }),
                                        this.add(VAR_STORAGE_NAME),
                                    );
                                }),
                                c_text(c" = "),
                            );
                        }),
                        val_str,
                    );
                }),
            );
        }
        ffi::init_basic_string_3(output, total_3);
        output
    }
}

// VarStorage::destroy
pub(crate) unsafe extern "C" fn var_storage_destroy(this: Ptr) {
    unsafe { saved::destroy_payload(this) }
}

// VarStorage::VarStorage
pub(crate) unsafe extern "C" fn initialize_var_storage_var_storage(this: Ptr) {
    unsafe {
        *this.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_UNKNOWN;
        ffi::init_basic_string_2(this.add(VAR_STORAGE_NAME));
        ffi::init_basic_string_2(this.add(VAR_STORAGE_TYPE_NAME));
        *this.add(VAR_STORAGE_VAR).cast::<Ptr>() = NULL;
    }
}

// ScriptObjectInstance::ScriptObjectInstance
pub(crate) unsafe extern "C" fn initialize_script_object_instance_script_object_instance(
    this: Ptr,
    ptr_2: u64,
    vari: Ptr,
    from_script_obj_value: bool,
) {
    unsafe {
        *this.add(SCRIPT_OBJECT_INSTANCE_PTR).cast::<u64>() = ptr_2;
        *this
            .add(SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED)
            .cast::<bool>() = false;
        *this
            .add(SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE)
            .cast::<bool>() = from_script_obj_value;
        *this.add(SCRIPT_OBJECT_INSTANCE_NEW_PTR).cast::<Ptr>() = NULL;
        saved::copy_record(this.add(SCRIPT_OBJECT_INSTANCE_VAR), vari);
    }
}

// ScriptObjectInstance::destroy
pub(crate) unsafe extern "C" fn script_object_instance_destroy(this: Ptr) {
    unsafe {
        if !(*this.add(SCRIPT_OBJECT_INSTANCE_NEW_PTR).cast::<Ptr>()).is_null() {
            ffi::as_i_script_object_release(
                *this.add(SCRIPT_OBJECT_INSTANCE_NEW_PTR).cast::<Ptr>(),
            );
        }
        ffi::var_storage_destroy(this.add(SCRIPT_OBJECT_INSTANCE_VAR));
    }
}

// FillVar
pub(crate) unsafe extern "C" fn fill_var(
    new_var: Ptr,
    name: Ptr,
    type_id: i32,
    ptr_2: Ptr,
    handle_var_list: Ptr,
    module: Ptr,
) {
    unsafe {
        ffi::basic_string_assign_2(new_var.add(VAR_STORAGE_NAME), name);
        *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_UNKNOWN;
        if saved::primitive(new_var, type_id, ptr_2) {
            return;
        }
        let engine: Ptr = ffi::as_i_script_module_get_engine(module);
        let type_value: Ptr = ffi::as_i_script_engine_get_type_info_by_id(engine, type_id);
        if (type_id & (AS_TYPEID_APPOBJECT as i32)) != 0i32 {
            if (type_id & (AS_TYPEID_OBJHANDLE as i32)) != 0i32 {
                *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_APP_OBJ_HANDLE;
                let type_name: Ptr = ffi::as_i_type_info_get_name(type_value);
                let oh: Ptr = saved::handle();
                *oh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>() = *ptr_2.cast::<Ptr>();
                *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = oh;
                if ffi::strmtch(type_name, c_text(c"IMFadeIn")) {
                    let d: Ptr = *ptr_2.cast::<Ptr>();
                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_FADE_IN;
                    if !d.is_null() {
                        ffi::im_update_behavior_add_ref(d);
                    }
                } else {
                    if ffi::strmtch(type_name, c_text(c"IMMoveIn")) {
                        let d_2: Ptr = *ptr_2.cast::<Ptr>();
                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_MOVE_IN;
                        if !d_2.is_null() {
                            ffi::im_update_behavior_add_ref(d_2);
                        }
                    } else {
                        if ffi::strmtch(type_name, c_text(c"IMChangeTextFadeOutIn")) {
                            let d_3: Ptr = *ptr_2.cast::<Ptr>();
                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                AO_IM_CHANGE_TEXT_FADE_OUT_IN;
                            if !d_3.is_null() {
                                ffi::im_update_behavior_add_ref(d_3);
                            }
                        } else {
                            if ffi::strmtch(type_name, c_text(c"IMChangeImageFadeOutIn")) {
                                let d_4: Ptr = *ptr_2.cast::<Ptr>();
                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                    AO_IM_CHANGE_IMAGE_FADE_OUT_IN;
                                if !d_4.is_null() {
                                    ffi::im_update_behavior_add_ref(d_4);
                                }
                            } else {
                                if ffi::strmtch(type_name, c_text(c"IMPulseAlpha")) {
                                    let d_5: Ptr = *ptr_2.cast::<Ptr>();
                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                        AO_IM_PULSE_ALPHA;
                                    if !d_5.is_null() {
                                        ffi::im_update_behavior_add_ref(d_5);
                                    }
                                } else {
                                    if ffi::strmtch(type_name, c_text(c"IMPulseBorderAlpha")) {
                                        let d_6: Ptr = *ptr_2.cast::<Ptr>();
                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                            AO_IM_PULSE_BORDER_ALPHA;
                                        if !d_6.is_null() {
                                            ffi::im_update_behavior_add_ref(d_6);
                                        }
                                    } else {
                                        if ffi::strmtch(type_name, c_text(c"IMPulseBorderAlpha")) {
                                            let d_7: Ptr = *ptr_2.cast::<Ptr>();
                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                                AO_IM_PULSE_BORDER_ALPHA;
                                            if !d_7.is_null() {
                                                ffi::im_update_behavior_add_ref(d_7);
                                            }
                                        } else {
                                            if ffi::strmtch(type_name, c_text(c"IMMouseOverMove")) {
                                                let d_8: Ptr = *ptr_2.cast::<Ptr>();
                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                                    AO_IM_MOUSE_OVER_MOVE;
                                                if !d_8.is_null() {
                                                    ffi::im_mouse_over_behavior_add_ref(d_8);
                                                }
                                            } else {
                                                if ffi::strmtch(
                                                    type_name,
                                                    c_text(c"IMMouseOverScale"),
                                                ) {
                                                    let d_9: Ptr = *ptr_2.cast::<Ptr>();
                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() =
                                                        AO_IM_MOUSE_OVER_SCALE;
                                                    if !d_9.is_null() {
                                                        ffi::im_mouse_over_behavior_add_ref(d_9);
                                                    }
                                                } else {
                                                    if ffi::strmtch(
                                                        type_name,
                                                        c_text(c"IMMouseOverShowBorder"),
                                                    ) {
                                                        let d_10: Ptr = *ptr_2.cast::<Ptr>();
                                                        *oh.add(APP_OBJECT_HANDLE_TYPE)
                                                            .cast::<u32>() =
                                                            AO_IM_MOUSE_OVER_SHOW_BORDER;
                                                        if !d_10.is_null() {
                                                            ffi::im_mouse_over_behavior_add_ref(
                                                                d_10,
                                                            );
                                                        }
                                                    } else {
                                                        if ffi::strmtch(
                                                            type_name,
                                                            c_text(c"IMMouseOverShowBorder"),
                                                        ) {
                                                            let d_11: Ptr = *ptr_2.cast::<Ptr>();
                                                            *oh.add(APP_OBJECT_HANDLE_TYPE)
                                                                .cast::<u32>() =
                                                                AO_IM_MOUSE_OVER_SHOW_BORDER;
                                                            if !d_11.is_null() {
                                                                ffi::im_mouse_over_behavior_add_ref(
                                                                    d_11,
                                                                );
                                                            }
                                                        } else {
                                                            if ffi::strmtch(
                                                                type_name,
                                                                c_text(c"IMMouseOverPulseColor"),
                                                            ) {
                                                                let d_12: Ptr =
                                                                    *ptr_2.cast::<Ptr>();
                                                                *oh.add(APP_OBJECT_HANDLE_TYPE)
                                                                    .cast::<u32>() =
                                                                    AO_IM_MOUSE_OVER_PULSE_COLOR;
                                                                if !d_12.is_null() {
                                                                    ffi::im_mouse_over_behavior_add_ref(d_12);
                                                                }
                                                            } else {
                                                                if ffi::strmtch(
                                                                    type_name,
                                                                    c_text(
                                                                        c"IMMouseOverPulseBorder",
                                                                    ),
                                                                ) {
                                                                    let d_13: Ptr =
                                                                        *ptr_2.cast::<Ptr>();
                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_MOUSE_OVER_PULSE_BORDER;
                                                                    if !d_13.is_null() {
                                                                        ffi::im_mouse_over_behavior_add_ref(d_13);
                                                                    }
                                                                } else {
                                                                    if ffi::strmtch(type_name, c_text(c"IMMouseOverPulseBorderAlpha")) {
                                                                                let d_14:Ptr=*ptr_2.cast::<Ptr>();
                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_MOUSE_OVER_PULSE_BORDER_ALPHA;
                                                                                if !d_14.is_null() {ffi::im_mouse_over_behavior_add_ref(d_14);}
                                                                            } else {
                                                                                if ffi::strmtch(type_name, c_text(c"IMMouseOverFadeIn")) {
                                                                                    let d_15:Ptr=*ptr_2.cast::<Ptr>();
                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_MOUSE_OVER_FADE_IN;
                                                                                    if !d_15.is_null() {ffi::im_mouse_over_behavior_add_ref(d_15);}
                                                                                } else {
                                                                                    if ffi::strmtch(type_name, c_text(c"IMFixedMessageOnMouseOver")) {
                                                                                        let d_16:Ptr=*ptr_2.cast::<Ptr>();
                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_FIXED_MESSAGE_ON_MOUSE_OVER;
                                                                                        if !d_16.is_null() {ffi::im_mouse_over_behavior_add_ref(d_16);}
                                                                                    } else {
                                                                                        if ffi::strmtch(type_name, c_text(c"IMFixedMessageOnClick")) {
                                                                                            let d_17:Ptr=*ptr_2.cast::<Ptr>();
                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_FIXED_MESSAGE_ON_CLICK;
                                                                                            if !d_17.is_null() {ffi::im_mouse_click_behavior_add_ref(d_17);}
                                                                                        } else {
                                                                                            if ffi::strmtch(type_name, c_text(c"IMMessage")) {
                                                                                                let d_18:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_MESSAGE;
                                                                                                if !d_18.is_null() {crate::gui::imui::message::add_ref(d_18);}
                                                                                            } else {
                                                                                                if ffi::strmtch(type_name, c_text(c"IMGUI")) {
                                                                                                    let d_19:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IMGUI;
                                                                                                    if !d_19.is_null() {ffi::imgui_add_ref(d_19);}
                                                                                                } else {
                                                                                                    if ffi::strmtch(type_name, c_text(c"IMElement")) {
                                                                                                        let d_20:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_ELEMENT;
                                                                                                        if !d_20.is_null() {ffi::im_element_add_ref(d_20);}
                                                                                                    } else {
                                                                                                        if ffi::strmtch(type_name, c_text(c"IMContainer")) {
                                                                                                            let d_21:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_CONTAINER;
                                                                                                            if !d_21.is_null() {ffi::im_element_add_ref(d_21);}
                                                                                                        } else {
                                                                                                            if ffi::strmtch(type_name, c_text(c"IMDivider")) {
                                                                                                                let d_22:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_DIVIDER;
                                                                                                                if !d_22.is_null() {ffi::im_element_add_ref(d_22);}
                                                                                                            } else {
                                                                                                                if ffi::strmtch(type_name, c_text(c"IMImage")) {
                                                                                                                    let d_23:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_IMAGE;
                                                                                                                    if !d_23.is_null() {ffi::im_element_add_ref(d_23);}
                                                                                                                } else {
                                                                                                                    if ffi::strmtch(type_name, c_text(c"IMText")) {
                                                                                                                        let d_24:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_TEXT;
                                                                                                                        if !d_24.is_null() {ffi::im_element_add_ref(d_24);}
                                                                                                                    } else {
                                                                                                                        if ffi::strmtch(type_name, c_text(c"IMTextSelectionList")) {
                                                                                                                            let d_25:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_TEXT_SELECTION_LIST;
                                                                                                                            if !d_25.is_null() {ffi::im_element_add_ref(d_25);}
                                                                                                                        } else {
                                                                                                                            if ffi::strmtch(type_name, c_text(c"IMSpacer")) {
                                                                                                                                let d_26:Ptr=*ptr_2.cast::<Ptr>();
                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_IM_SPACER;
                                                                                                                                if !d_26.is_null() {ffi::im_element_add_ref(d_26);}
                                                                                                                            } else {
                                                                                                                                if ffi::strmtch(type_name, c_text(c"Object")) {
                                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_GAME_OBJECT;
                                                                                                                                } else {
                                                                                                                                    if ffi::strmtch(type_name, c_text(c"AmbientSoundObject")) {
                                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_AMBIENT_SOUND_OBJECT;
                                                                                                                                    } else {
                                                                                                                                        if ffi::strmtch(type_name, c_text(c"CameraObject")) {
                                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_CAMERA_OBJECT;
                                                                                                                                        } else {
                                                                                                                                            if ffi::strmtch(type_name, c_text(c"DecalObject")) {
                                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_DECAL_OBJECT;
                                                                                                                                            } else {
                                                                                                                                                if ffi::strmtch(type_name, c_text(c"DynamicLightObject")) {
                                                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_DYNAMIC_LIGHT_OBJECT;
                                                                                                                                                } else {
                                                                                                                                                    if ffi::strmtch(type_name, c_text(c"EnvObject")) {
                                                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_ENV_OBJECT;
                                                                                                                                                    } else {
                                                                                                                                                        if ffi::strmtch(type_name, c_text(c"Group")) {
                                                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_GROUP_OBJECT;
                                                                                                                                                        } else {
                                                                                                                                                            if ffi::strmtch(type_name, c_text(c"Hotspot")) {
                                                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_HOTSPOT_OBJECT;
                                                                                                                                                            } else {
                                                                                                                                                                if ffi::strmtch(type_name, c_text(c"ItemObject")) {
                                                                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_ITEM_OBJECT;
                                                                                                                                                                } else {
                                                                                                                                                                    if ffi::strmtch(type_name, c_text(c"LightProbeObject")) {
                                                                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_LIGHT_PROBE_OBJECT;
                                                                                                                                                                    } else {
                                                                                                                                                                        if ffi::strmtch(type_name, c_text(c"LightVolumeObject")) {
                                                                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_LIGHT_VOLUME_OBJECT;
                                                                                                                                                                        } else {
                                                                                                                                                                            if ffi::strmtch(type_name, c_text(c"MovementObject")) {
                                                                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_MOVEMENT_OBJECT;
                                                                                                                                                                            } else {
                                                                                                                                                                                if ffi::strmtch(type_name, c_text(c"NavmeshConnectionObject")) {
                                                                                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_NAVMESH_CONNECTION_OBJECT;
                                                                                                                                                                                } else {
                                                                                                                                                                                    if ffi::strmtch(type_name, c_text(c"NavmeshHintObject")) {
                                                                                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_NAVMESH_HINT_OBJECT;
                                                                                                                                                                                    } else {
                                                                                                                                                                                        if ffi::strmtch(type_name, c_text(c"NavmeshRegionObject")) {
                                                                                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_NAVMESH_REGION_OBJECT;
                                                                                                                                                                                        } else {
                                                                                                                                                                                            if ffi::strmtch(type_name, c_text(c"PathPointObject")) {
                                                                                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_PATH_POINT_OBJECT;
                                                                                                                                                                                            } else {
                                                                                                                                                                                                if ffi::strmtch(type_name, c_text(c"PlaceholderObject")) {
                                                                                                                                                                                                    *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_PLACEHOLDER_OBJECT;
                                                                                                                                                                                                } else {
                                                                                                                                                                                                    if ffi::strmtch(type_name, c_text(c"ReflectionCaptureObject")) {
                                                                                                                                                                                                        *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_REFLECTION_CAPTURE_OBJECT;
                                                                                                                                                                                                    } else {
                                                                                                                                                                                                        if ffi::strmtch(type_name, c_text(c"RiggedObject")) {
                                                                                                                                                                                                            *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_RIGGED_OBJECT;
                                                                                                                                                                                                        } else {
                                                                                                                                                                                                            if ffi::strmtch(type_name, c_text(c"TerrainObject")) {
                                                                                                                                                                                                                *oh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_TERRAIN_OBJECT;
                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                {
                                                                                                                                                                                                                    crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1003)
                                                                                                                                                                                                                        .bytes(b"Unhandled handle for name ")
                                                                                                                                                                                                                        .c_string(name)
                                                                                                                                                                                                                        .newline();
                                                                                                                                                                                                                }
                                                                                                                                                                                                                {
                                                                                                                                                                                                                    crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1004)
                                                                                                                                                                                                                        .bytes(b"Typename ")
                                                                                                                                                                                                                        .c_string(type_name)
                                                                                                                                                                                                                        .newline();
                                                                                                                                                                                                                }
                                                                                                                                                                                                                ffi::delete_app_object_handle(oh);
                                                                                                                                                                                                                *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = NULL;
                                                                                                                                                                                                                {};
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    }
                                                                                                                                                                                                }
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    }
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                        }
                                                                                                                                                    }
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_APP_OBJ;
                *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = saved::native();
                let ao: Ptr = *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>();
                *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_IGNORED;
                let type_name_2: Ptr = ffi::as_i_type_info_get_name(type_value);
                let _name_space: Ptr = ffi::as_i_type_info_get_namespace(type_value);
                if ffi::strcmp(type_name_2, c_text(c"vec3")) == 0i32 {
                    *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_VEC3;
                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = view::allocations::new_scalar::<12>();
                    view::Components::<3>::load(ptr_2).store(*ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                } else {
                    if ffi::strcmp(type_name_2, c_text(c"ivec2")) == 0i32 {
                        *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_IVEC2;
                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                            view::allocations::new_scalar::<8>();
                        ffi::ivec2_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                    } else {
                        if ffi::strcmp(type_name_2, c_text(c"ivec3")) == 0i32 {
                            *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_IVEC3;
                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                view::allocations::new_scalar::<12>();
                            ffi::ivec3_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                        } else {
                            if ffi::strcmp(type_name_2, c_text(c"ivec4")) == 0i32 {
                                *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_IVEC4;
                                *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                    view::allocations::new_scalar::<16>();
                                ffi::ivec4_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                            } else {
                                if ffi::strcmp(type_name_2, c_text(c"string")) == 0i32 {
                                    *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_STRING;
                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = saved::label();
                                    ffi::basic_string_assign_3(
                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                        ptr_2,
                                    );
                                } else {
                                    if ffi::strcmp(type_name_2, c_text(c"AttackScriptGetter"))
                                        == 0i32
                                    {
                                        *ao.add(APP_OBJECT_TYPE).cast::<u32>() =
                                            AO_ATTACK_SCRIPT_GETTER;
                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                            ffi::new_attack_script_getter();
                                        ffi::attack_script_getter_assign(
                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                            ptr_2,
                                        );
                                    } else {
                                        if ffi::strcmp(type_name_2, c_text(c"BoneTransform"))
                                            == 0i32
                                        {
                                            *ao.add(APP_OBJECT_TYPE).cast::<u32>() =
                                                AO_BONE_TRANSFORM;
                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                                ffi::new_bone_transform();
                                            ffi::bone_transform_assign(
                                                *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                ptr_2,
                                            );
                                        } else {
                                            if ffi::strcmp(type_name_2, c_text(c"quaternion"))
                                                == 0i32
                                            {
                                                *ao.add(APP_OBJECT_TYPE).cast::<u32>() =
                                                    AO_QUATERNION;
                                                *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                                    ffi::new_quaternion();
                                                ffi::quaternion_assign(
                                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                    ptr_2,
                                                );
                                            } else {
                                                if ffi::strcmp(type_name_2, c_text(c"vec2")) == 0i32
                                                {
                                                    *ao.add(APP_OBJECT_TYPE).cast::<u32>() =
                                                        AO_VEC2;
                                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                                        view::allocations::new_scalar::<8>();
                                                    view::Components::<2>::load(ptr_2).store(
                                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                    );
                                                } else {
                                                    if ffi::strcmp(type_name_2, c_text(c"vec4"))
                                                        == 0i32
                                                    {
                                                        *ao.add(APP_OBJECT_TYPE).cast::<u32>() =
                                                            AO_VEC4;
                                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                                            view::allocations::new_scalar::<16>();
                                                        view::Components::<4>::load(ptr_2).store(
                                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                        );
                                                    } else {
                                                        if ffi::strcmp(
                                                            type_name_2,
                                                            c_text(c"NavPath"),
                                                        ) == 0i32
                                                        {
                                                            *ao.add(APP_OBJECT_TYPE)
                                                                .cast::<u32>() = AO_NAV_PATH;
                                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>() =
                                                                view::allocations::new_scalar::<56>(
                                                                );
                                                        } else {
                                                            if ffi::strcmp(
                                                                type_name_2,
                                                                c_text(c"mat4"),
                                                            ) == 0i32
                                                            {
                                                                *ao.add(APP_OBJECT_TYPE)
                                                                    .cast::<u32>() = AO_MAT4;
                                                                *ao.add(APP_OBJECT_VAR)
                                                                    .cast::<Ptr>() =
                                                                    ffi::new_mat4();
                                                                ffi::mat4_assign(
                                                                    *ao.add(APP_OBJECT_VAR)
                                                                        .cast::<Ptr>(),
                                                                    ptr_2,
                                                                );
                                                            } else {
                                                                if ffi::strcmp(
                                                                    type_name_2,
                                                                    c_text(c"JSON"),
                                                                ) == 0i32
                                                                {
                                                                    *ao.add(APP_OBJECT_TYPE)
                                                                        .cast::<u32>() = AO_JSON;
                                                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = ffi::new_simple_json_wrapper();
                                                                    ffi::simple_json_wrapper_assign(
                                                                        *ao.add(APP_OBJECT_VAR)
                                                                            .cast::<Ptr>(),
                                                                        ptr_2,
                                                                    );
                                                                } else {
                                                                    if ((ffi::strcmp(
                                                                        type_name_2,
                                                                        c_text(c"JSONValue"),
                                                                    ) == 0i32)
                                                                        || (ffi::strcmp(
                                                                            type_name_2,
                                                                            c_text(c"LobbyPlayer"),
                                                                        ) == 0i32))
                                                                        || (ffi::strcmp(
                                                                            type_name_2,
                                                                            c_text(c"LobbyOption"),
                                                                        ) == 0i32)
                                                                    {
                                                                        {
                                                                            let copy:Ptr=ffi::as_i_script_engine_create_script_object_copy(engine, ptr_2, type_value);
                                                                            if !copy.is_null() {
                                                                                *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_REGISTERED_VALUE;
                                                                                *ao.add(
                                                                                    APP_OBJECT_VAR,
                                                                                )
                                                                                .cast::<Ptr>() = {
                                                                                    let allocation=view::allocations::new_scalar::<16>();
                                                                                    {
                                                                                        zero_bytes(allocation,16);
                                                                                        *allocation.add(SAVED_NATIVE_VALUE_TYPE).cast::<Ptr>() = type_value;
                                                                                        *allocation.add(SAVED_NATIVE_VALUE_COPY).cast::<Ptr>() = copy;
                                                                                    };
                                                                                    allocation
                                                                                };
                                                                            }
                                                                        }
                                                                    } else {
                                                                        if (ffi::strcmp(type_name_2, c_text(c"IMSoundOnClick")) == 0i32) || (ffi::strcmp(type_name_2, c_text(c"IMMouseOverSound")) == 0i32) {
// Menu sound behaviors are created by their script initializers.
*ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_IGNORED;
                                                                                } else {
                                                                                    if ffi::strcmp(type_name_2, c_text(c"FontSetup")) == 0i32 {
                                                                                        *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_FONTSETUP;
                                                                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = ffi::new_font_setup();
                                                                                        ffi::font_setup_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                                                                                    } else {
                                                                                        if ffi::strcmp(type_name_2, c_text(c"ModLevel")) == 0i32 {
                                                                                            *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_MODLEVEL;
                                                                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = ffi::new_level();
                                                                                            ffi::level_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                                                                                        } else {
                                                                                            if ffi::strcmp(type_name_2, c_text(c"TextureAssetRef")) == 0i32 {
                                                                                                *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_TEXTUREASSETREF;
                                                                                                *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = ffi::new_asset_ref();
                                                                                                ffi::asset_ref_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                                                                                            } else {
                                                                                                if ffi::strcmp(type_name_2, c_text(c"ModID")) == 0i32 {
                                                                                                    *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_MODID;
                                                                                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = ffi::new_mod_id();
                                                                                                    ffi::mod_id_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                                                                                                } else {
                                                                                                    if ffi::strcmp(type_name_2, c_text(c"SpawnerItem")) == 0i32 {
                                                                                                        *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_SPAWNERITEM;
                                                                                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>() = view::allocations::new_scalar::<772>();
                                                                                                        ffi::item_assign(*ao.add(APP_OBJECT_VAR).cast::<Ptr>(), ptr_2);
                                                                                                    } else {
                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMFadeIn")) == 0i32 {
                                                                                                            {
                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1097)
                                                                                                                    .bytes(b"IMFadeIn can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                    .c_string(name)
                                                                                                                    .newline();
                                                                                                            }
                                                                                                        } else {
                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMMoveIn")) == 0i32 {
                                                                                                                {
                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1099)
                                                                                                                        .bytes(b"IMMoveIn can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                        .c_string(name)
                                                                                                                        .newline();
                                                                                                                }
                                                                                                            } else {
                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMChangeTextFadeOutIn")) == 0i32 {
                                                                                                                    {
                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1101)
                                                                                                                            .bytes(b"IMChangeTextFadeOutIn can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                            .c_string(name)
                                                                                                                            .newline();
                                                                                                                    }
                                                                                                                } else {
                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMChangeImageFadeOutIn")) == 0i32 {
                                                                                                                        {
                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1103)
                                                                                                                                .bytes(b"IMChangeImageFadeOutIn can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                .c_string(name)
                                                                                                                                .newline();
                                                                                                                        }
                                                                                                                    } else {
                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMPulseAlpha")) == 0i32 {
                                                                                                                            {
                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1105)
                                                                                                                                    .bytes(b"IMPulseAlpha can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                    .c_string(name)
                                                                                                                                    .newline();
                                                                                                                            }
                                                                                                                        } else {
                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMPulseBorderAlpha")) == 0i32 {
                                                                                                                                {
                                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1107)
                                                                                                                                        .bytes(b"IMPulseBorderAlpha can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                        .c_string(name)
                                                                                                                                        .newline();
                                                                                                                                }
                                                                                                                            } else {
                                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMMouseOverScale")) == 0i32 {
                                                                                                                                    {
                                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1109)
                                                                                                                                            .bytes(b"IMMouseOverScale can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                            .c_string(name)
                                                                                                                                            .newline();
                                                                                                                                    }
                                                                                                                                } else {
                                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMMouseOverMove")) == 0i32 {
                                                                                                                                        {
                                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1111)
                                                                                                                                                .bytes(b"IMMouseOverMove can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                .c_string(name)
                                                                                                                                                .newline();
                                                                                                                                        }
                                                                                                                                    } else {
                                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMMouseOverShowBorder")) == 0i32 {
                                                                                                                                            {
                                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1113)
                                                                                                                                                    .bytes(b"IMMouseOverShowBorder can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                    .c_string(name)
                                                                                                                                                    .newline();
                                                                                                                                            }
                                                                                                                                        } else {
                                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMMouseOverPulseColor")) == 0i32 {
                                                                                                                                                {
                                                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1115)
                                                                                                                                                        .bytes(b"IMMouseOverPulseColor can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                        .c_string(name)
                                                                                                                                                        .newline();
                                                                                                                                                }
                                                                                                                                            } else {
                                                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMMouseOverPulseBorder")) == 0i32 {
                                                                                                                                                    {
                                                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1117)
                                                                                                                                                            .bytes(b"IMMouseOverPulseBorder can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                            .c_string(name)
                                                                                                                                                            .newline();
                                                                                                                                                    }
                                                                                                                                                } else {
                                                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMMouseOverPulseBorderAlpha")) == 0i32 {
                                                                                                                                                        {
                                                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1119)
                                                                                                                                                                .bytes(b"IMMouseOverPulseBorderAlpha can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                .c_string(name)
                                                                                                                                                                .newline();
                                                                                                                                                        }
                                                                                                                                                    } else {
                                                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMMouseOverFadeIn")) == 0i32 {
                                                                                                                                                            {
                                                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1121)
                                                                                                                                                                    .bytes(b"IMMouseOverFadeIn can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                    .c_string(name)
                                                                                                                                                                    .newline();
                                                                                                                                                            }
                                                                                                                                                        } else {
                                                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMFixedMessageOnMouseOver")) == 0i32 {
                                                                                                                                                                {
                                                                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1123)
                                                                                                                                                                        .bytes(b"IMFixedMessageOnMouseOver can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                        .c_string(name)
                                                                                                                                                                        .newline();
                                                                                                                                                                }
                                                                                                                                                            } else {
                                                                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMFixedMessageOnClick")) == 0i32 {
                                                                                                                                                                    {
                                                                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1125)
                                                                                                                                                                            .bytes(b"IMFixedMessageOnClick can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                            .c_string(name)
                                                                                                                                                                            .newline();
                                                                                                                                                                    }
                                                                                                                                                                } else {
                                                                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMMessage")) == 0i32 {
                                                                                                                                                                        {
                                                                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1127)
                                                                                                                                                                                .bytes(b"IMMessage can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                .c_string(name)
                                                                                                                                                                                .newline();
                                                                                                                                                                        }
                                                                                                                                                                    } else {
                                                                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMElement")) == 0i32 {
                                                                                                                                                                            {
                                                                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1129)
                                                                                                                                                                                    .bytes(b"IMElements can not be stored as a value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                    .c_string(name)
                                                                                                                                                                                    .newline();
                                                                                                                                                                            }
                                                                                                                                                                        } else {
                                                                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMContainer")) == 0i32 {
                                                                                                                                                                                {
                                                                                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1131)
                                                                                                                                                                                        .bytes(b"IMContainer can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                        .c_string(name)
                                                                                                                                                                                        .newline();
                                                                                                                                                                                }
                                                                                                                                                                            } else {
                                                                                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMDivider")) == 0i32 {
                                                                                                                                                                                    {
                                                                                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1133)
                                                                                                                                                                                            .bytes(b"IMDivider can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                            .c_string(name)
                                                                                                                                                                                            .newline();
                                                                                                                                                                                    }
                                                                                                                                                                                } else {
                                                                                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMImage")) == 0i32 {
                                                                                                                                                                                        {
                                                                                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1135)
                                                                                                                                                                                                .bytes(b"IMImage can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                .c_string(name)
                                                                                                                                                                                                .newline();
                                                                                                                                                                                        }
                                                                                                                                                                                    } else {
                                                                                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMText")) == 0i32 {
                                                                                                                                                                                            {
                                                                                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1137)
                                                                                                                                                                                                    .bytes(b"IMText can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                    .c_string(name)
                                                                                                                                                                                                    .newline();
                                                                                                                                                                                            }
                                                                                                                                                                                        } else {
                                                                                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"IMSelectionList")) == 0i32 {
                                                                                                                                                                                                {
                                                                                                                                                                                                    crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1139)
                                                                                                                                                                                                        .bytes(b"IMSelectionList can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                        .c_string(name)
                                                                                                                                                                                                        .newline();
                                                                                                                                                                                                }
                                                                                                                                                                                            } else {
                                                                                                                                                                                                if ffi::strcmp(type_name_2, c_text(c"IMSpacer")) == 0i32 {
                                                                                                                                                                                                    {
                                                                                                                                                                                                        crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1141)
                                                                                                                                                                                                            .bytes(b"IMSpacer can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                            .c_string(name)
                                                                                                                                                                                                            .newline();
                                                                                                                                                                                                    }
                                                                                                                                                                                                } else {
                                                                                                                                                                                                    if ffi::strcmp(type_name_2, c_text(c"IMUIText")) == 0i32 {
                                                                                                                                                                                                        {
                                                                                                                                                                                                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1143)
                                                                                                                                                                                                                .bytes(b"IMUIText can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                                .c_string(name)
                                                                                                                                                                                                                .newline();
                                                                                                                                                                                                        }
                                                                                                                                                                                                    } else {
                                                                                                                                                                                                        if ffi::strcmp(type_name_2, c_text(c"IMUIImage")) == 0i32 {
                                                                                                                                                                                                            {
                                                                                                                                                                                                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1145)
                                                                                                                                                                                                                    .bytes(b"IMUIImage can not be stored by value in global space and reloaded, it will be reset to initial values. Variable name: ")
                                                                                                                                                                                                                    .c_string(name)
                                                                                                                                                                                                                    .newline();
                                                                                                                                                                                                            }
                                                                                                                                                                                                        } else {
                                                                                                                                                                                                            if ffi::strcmp(type_name_2, c_text(c"dictionary")) == 0i32 {
                                                                                                                                                                                                                ffi::display_error_2(
                                                                                                                                                                                                                    c_text(c"Warning"),
                                                                                                                                                                                                                     c_text(
                                                                                                                                                                                                                        c"Hotloading for dictionaries are not supported due to their construction complexity."
                                                                                                                                                                                                                    ),
                                                                                                                                                                                                                     OK_CANCEL,
                                                                                                                                                                                                                     false
                                                                                                                                                                                                                );
                                                                                                                                                                                                            } else {
                                                                                                                                                                                                                {
                                                                                                                                                                                                                    let tmp_28=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                                                                                                                                                    let tmp_29=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                                                                                                                                                    ffi::display_error_2(
                                                                                                                                                                                                                        c_text(c"Warning"),
                                                                                                                                                                                                                         view::characters(
                                                                                                                                                                                                                            tmp_29.create(|dst|{
                                                                                                                                                                                                                                ffi::std_add_6(
                                                                                                                                                                                                                                    dst,
                                                                                                                                                                                                                                     c_text(c"Unknown app object type: "),
                                                                                                                                                                                                                                     tmp_28.create(|dst|{ffi::init_basic_string(dst, type_name_2);})
                                                                                                                                                                                                                                );
                                                                                                                                                                                                                            })
                                                                                                                                                                                                                        ).first,
                                                                                                                                                                                                                         OK_CANCEL,
                                                                                                                                                                                                                         false
                                                                                                                                                                                                                    );
                                                                                                                                                                                                                }
                                                                                                                                                                                                                *ao.add(APP_OBJECT_TYPE).cast::<u32>() = AO_UNKNOWN;
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    }
                                                                                                                                                                                                }
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    }
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                        }
                                                                                                                                                    }
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            if (type_id & (AS_TYPEID_SCRIPTOBJECT as i32)) != 0i32 {
                if (type_id & (AS_TYPEID_OBJHANDLE as i32)) != 0i32 {
                    let script_object_ptr: Ptr = *ptr_2.cast::<Ptr>();
                    if (script_object_ptr as u64) != (0i32 as u64) {
                        let mut found_prev_constructed: bool = false;
                        let hvs_it_storage = std::pin::pin!(Storage::<8>::new(None));
                        let hvs_it = hvs_it_storage.create(|dst| {
                            ffi::list_begin_3(dst, handle_var_list);
                        });
                        while {
                            let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_3(
                                hvs_it,
                                tmp_31.create(|dst| {
                                    ffi::list_end_3(dst, handle_var_list);
                                }),
                            )
                        } {
                            {
                                if *ffi::list_iterator_get_2(hvs_it)
                                    .add(SCRIPT_OBJECT_INSTANCE_PTR)
                                    .cast::<u64>()
                                    == (script_object_ptr as u64)
                                {
                                    found_prev_constructed = true;
                                }
                            }
                            {
                                let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_30.create(|dst| {
                                    ffi::list_iterator_next_3(dst, hvs_it, 0i32);
                                });
                            }
                        }
                        if (found_prev_constructed as i32) == (false as i32) {
                            let var_storage_storage =
                                std::pin::pin!(Storage::<80>::new(Some(ffi::drop_var_storage)));
                            let var_storage = var_storage_storage.create(|dst| {
                                ffi::init_var_storage(dst);
                            });
                            let actual_type: Ptr =
                                ffi::as_i_script_object_get_object_type(script_object_ptr);
                            ffi::basic_string_assign_2(
                                var_storage.add(VAR_STORAGE_NAME),
                                c_text(c"handle_source"),
                            );
                            *var_storage.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_SCRIPT_OBJ;
                            *var_storage.add(VAR_STORAGE_VAR).cast::<Ptr>() = saved::script();
                            let so: Ptr = *var_storage.add(VAR_STORAGE_VAR).cast::<Ptr>();
                            ffi::basic_string_assign_2(
                                so.add(SCRIPT_OBJECT_TYPE_NAME),
                                ffi::as_i_type_info_get_name(actual_type),
                            );
                            *so.add(SCRIPT_OBJECT_ORIG_PTR).cast::<u64>() =
                                script_object_ptr as u64;
                            if !ffi::as_i_type_info_get_namespace(actual_type).is_null() {
                                {
                                    let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string,
                                    )));
                                    ffi::basic_string_assign(
                                        so.add(SCRIPT_OBJECT_NAME_SPACE),
                                        tmp_32.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::as_i_type_info_get_namespace(actual_type),
                                            );
                                        }),
                                    );
                                }
                            }
                            {
                                let tmp_33 = std::pin::pin!(Storage::<104>::new(Some(
                                    ffi::drop_script_object_instance,
                                )));
                                saved::push_3(
                                    handle_var_list,
                                    tmp_33.create(|dst| {
                                        ffi::init_script_object_instance(
                                            dst,
                                            *ptr_2.cast::<Ptr>() as u64,
                                            var_storage,
                                            false,
                                        );
                                    }),
                                );
                            }
                            let obj: Ptr = *ptr_2.cast::<Ptr>();
                            ffi::script_object_populate(so, obj, handle_var_list, module);
                        }
                    }
                    *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_SCRIPT_OBJ_HANDLE;
                    *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = *ptr_2.cast::<Ptr>();
                } else {
                    let mut found_prev_constructed_2: bool = false;
                    let script_object_ptr_2: Ptr = ptr_2;
                    let hvs_it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let hvs_it_2 = hvs_it_2_storage.create(|dst| {
                        ffi::list_begin_3(dst, handle_var_list);
                    });
                    while {
                        let tmp_35 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_3(
                            hvs_it_2,
                            tmp_35.create(|dst| {
                                ffi::list_end_3(dst, handle_var_list);
                            }),
                        )
                    } {
                        {
                            if *ffi::list_iterator_get_2(hvs_it_2)
                                .add(SCRIPT_OBJECT_INSTANCE_PTR)
                                .cast::<u64>()
                                == (script_object_ptr_2 as u64)
                            {
                                found_prev_constructed_2 = true;
                                *ffi::list_iterator_get_2(hvs_it_2)
                                    .add(SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE)
                                    .cast::<bool>() = true;
                                ffi::basic_string_assign_2(
                                    ffi::list_iterator_get_2(hvs_it_2)
                                        .add(SCRIPT_OBJECT_INSTANCE_VAR)
                                        .add(VAR_STORAGE_NAME),
                                    name,
                                );
                            }
                        }
                        {
                            let tmp_34 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_34.create(|dst| {
                                ffi::list_iterator_next_3(dst, hvs_it_2, 0i32);
                            });
                        }
                    }
                    *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_SCRIPT_OBJ;
                    *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = saved::script();
                    let so_2: Ptr = *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>();
                    ffi::basic_string_assign_2(
                        so_2.add(SCRIPT_OBJECT_TYPE_NAME),
                        ffi::as_i_type_info_get_name(type_value),
                    );
                    *so_2.add(SCRIPT_OBJECT_ORIG_PTR).cast::<u64>() = ptr_2 as u64;
                    if !ffi::as_i_type_info_get_namespace(type_value).is_null() {
                        {
                            let tmp_36 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                so_2.add(SCRIPT_OBJECT_NAME_SPACE),
                                tmp_36.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        ffi::as_i_type_info_get_namespace(type_value),
                                    );
                                }),
                            );
                        }
                    }
                    if (found_prev_constructed_2 as i32) == (false as i32) {
                        let vs_storage =
                            std::pin::pin!(Storage::<80>::new(Some(ffi::drop_var_storage)));
                        let vs = vs_storage.create(|dst| {
                            ffi::init_var_storage(dst);
                        });
                        {
                            let tmp_37 = std::pin::pin!(Storage::<104>::new(Some(
                                ffi::drop_script_object_instance,
                            )));
                            saved::push_3(
                                handle_var_list,
                                tmp_37.create(|dst| {
                                    ffi::init_script_object_instance(dst, ptr_2 as u64, vs, true);
                                }),
                            );
                        }
                    }
                    ffi::script_object_populate(so_2, script_object_ptr_2, handle_var_list, module);
                }
            } else {
                if (type_id & (AS_TYPEID_TEMPLATE as i32)) != 0i32 {
                    if (type_id & (AS_TYPEID_OBJHANDLE as i32)) != 0i32 {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1244)
                                .bytes(b"We can't recover a reference to a template type from global variable storage, consider refactoring to avoid this, variable name: ")
                                .c_string(name)
                                .bytes(b" it will be default/invalid.")
                                .newline();
                        }
                        *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_TEMPLATE_HANDLE;
                        *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = NULL;
                    } else {
                        *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_TEMPLATE;
                        *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = saved::template();
                        let to: Ptr = *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>();
                        let type_name_3: Ptr = ffi::as_i_type_info_get_name(type_value);
                        let sub_type_id: i32 = ffi::as_i_type_info_get_sub_type_id(type_value);
                        let sub_type: Ptr =
                            ffi::as_i_script_engine_get_type_info_by_id(engine, sub_type_id);
                        if !sub_type.is_null() {
                            ffi::basic_string_assign_2(
                                to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                ffi::as_i_type_info_get_name(sub_type),
                            );
                        } else {
                            if sub_type_id == (AS_TYPEID_BOOL as i32) {
                                ffi::basic_string_assign_2(
                                    to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                    c_text(c"bool"),
                                );
                            } else {
                                if sub_type_id == (AS_TYPEID_INT8 as i32) {
                                    ffi::basic_string_assign_2(
                                        to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                        c_text(c"int8"),
                                    );
                                } else {
                                    if sub_type_id == (AS_TYPEID_INT16 as i32) {
                                        ffi::basic_string_assign_2(
                                            to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                            c_text(c"int16"),
                                        );
                                    } else {
                                        if sub_type_id == (AS_TYPEID_INT32 as i32) {
                                            ffi::basic_string_assign_2(
                                                to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                                c_text(c"int32"),
                                            );
                                        } else {
                                            if sub_type_id == (AS_TYPEID_UINT8 as i32) {
                                                ffi::basic_string_assign_2(
                                                    to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                                    c_text(c"uint8"),
                                                );
                                            } else {
                                                if sub_type_id == (AS_TYPEID_UINT16 as i32) {
                                                    ffi::basic_string_assign_2(
                                                        to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                                        c_text(c"uint16"),
                                                    );
                                                } else {
                                                    if sub_type_id == (AS_TYPEID_UINT32 as i32) {
                                                        ffi::basic_string_assign_2(
                                                            to.add(TEMPLATE_OBJECT_SUB_TYPE_NAME),
                                                            c_text(c"uint32"),
                                                        );
                                                    } else {
                                                        if sub_type_id == (AS_TYPEID_FLOAT as i32) {
                                                            ffi::basic_string_assign_2(
                                                                to.add(
                                                                    TEMPLATE_OBJECT_SUB_TYPE_NAME,
                                                                ),
                                                                c_text(c"float"),
                                                            );
                                                        } else {
                                                            ffi::basic_string_assign_2(
                                                                to.add(
                                                                    TEMPLATE_OBJECT_SUB_TYPE_NAME,
                                                                ),
                                                                c_text(c"unknown"),
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if ffi::strcmp(type_name_3, c_text(c"array")) == 0i32 {
                            *to.add(TEMPLATE_OBJECT_TYPE).cast::<u32>() = TO_ARRAY;
                            *to.add(TEMPLATE_OBJECT_VAR).cast::<Ptr>() = ffi::new_list();
                            let storage: Ptr = *to.add(TEMPLATE_OBJECT_VAR).cast::<Ptr>();
                            let array: Ptr = ptr_2;
                            let size: u32 = ffi::c_script_array_get_size(array);
                            {
                                let mut i: u32 = 0i32 as u32;
                                while i < size {
                                    {
                                        saved::VALUES.list_resize(
                                            storage,
                                            i.wrapping_add(1i32 as u32) as u64,
                                        );
                                        ffi::fill_var(
                                            ffi::list_back(storage),
                                            c_text(c""),
                                            sub_type_id,
                                            ffi::c_script_array_at(array, i),
                                            handle_var_list,
                                            module,
                                        );
                                    }
                                    i = i.wrapping_add(1u32);
                                }
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1288)
                                    .bytes(b"Unknown template type name: ")
                                    .c_string(type_name_3)
                                    .newline();
                            }
                            *to.add(TEMPLATE_OBJECT_TYPE).cast::<u32>() = TO_UNKNOWN;
                        }
                    }
                } else {
                    if !type_value.is_null() {
                        let type_flags: u32 = ffi::as_i_type_info_get_flags(type_value);
                        if (type_flags & AS_OBJ_ENUM) != 0u32 {
                            *new_var.add(VAR_STORAGE_TYPE).cast::<u32>() = VS_ENUM;
                            *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>() = ffi::new_array_char(
                                (ffi::as_i_type_info_get_size(type_value) as u64) as u64,
                            );
                            *new_var.add(VAR_STORAGE_SIZE).cast::<i32>() =
                                ffi::as_i_type_info_get_size(type_value) as i32;
                            ffi::memcpy(
                                *new_var.add(VAR_STORAGE_VAR).cast::<Ptr>(),
                                ptr_2,
                                ffi::as_i_type_info_get_size(type_value) as u64,
                            );
                        } else {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"asmodule.cpp", 1301)
                                    .bytes(b"Is unknown type ")
                                    .newline();
                            }
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1304)
                                .bytes(b"Type is null for some reason")
                                .newline();
                        }
                    }
                }
            }
        }
    }
}

// ReleaseSavedVars
pub(crate) unsafe extern "C" fn release_saved_vars(values: Ptr, handles: Ptr) {
    unsafe { saved::release_all(values, handles) }
}

// ASModule::ClearSavedVars
pub(crate) unsafe extern "C" fn as_module_clear_saved_vars(this: Ptr) {
    unsafe {
        ffi::release_saved_vars(
            this.add(AS_MODULE_SAVED_VARS),
            this.add(AS_MODULE_SAVED_HANDLE_VARS),
        );
    }
}

// ASModule::SetErrorStringDestination
pub(crate) unsafe extern "C" fn as_module_set_error_string_destination(
    this: Ptr,
    error_string: Ptr,
) {
    unsafe {
        *this
            .add(AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING)
            .cast::<Ptr>() = error_string;
    }
}

// ASModule::PrintGlobalVars
pub(crate) unsafe extern "C" fn as_module_print_global_vars(this: Ptr) {
    unsafe {
        let storage_storage = std::pin::pin!(Storage::<24>::new(Some(saved::clear_2)));
        let storage = storage_storage.create(|dst| {
            ffi::init_list_2(dst);
        });
        let handle_var_storage_storage = std::pin::pin!(Storage::<24>::new(Some(saved::clear_3)));
        let handle_var_storage = handle_var_storage_storage.create(|dst| {
            ffi::init_list_3(dst);
        });
        ffi::as_module_get_global_vars(this, storage, handle_var_storage);
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::list_begin_2(dst, storage);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::list_end_2(dst, storage);
                }),
            )
        } {
            {
                let vs: Ptr = ffi::list_iterator_star_2(iter);
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::printf_2(
                        c_text(c"%s\x0a"),
                        view::characters(tmp_2.create(|dst| {
                            ffi::var_storage_get_string_2(dst, vs);
                        }))
                        .first,
                    );
                }
            }
            ffi::list_iterator_next_2(iter);
        }
        ffi::release_saved_vars(storage, handle_var_storage);
    }
}

// ASModule::LogGlobalVars
pub(crate) unsafe extern "C" fn as_module_log_global_vars(this: Ptr) {
    unsafe {
        let storage_storage = std::pin::pin!(Storage::<24>::new(Some(saved::clear_2)));
        let storage = storage_storage.create(|dst| {
            ffi::init_list_2(dst);
        });
        let handle_var_storage_storage = std::pin::pin!(Storage::<24>::new(Some(saved::clear_3)));
        let handle_var_storage = handle_var_storage_storage.create(|dst| {
            ffi::init_list_3(dst);
        });
        ffi::as_module_get_global_vars(this, storage, handle_var_storage);
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::list_begin_2(dst, storage);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::list_end_2(dst, storage);
                }),
            )
        } {
            {
                let vs: Ptr = ffi::list_iterator_star_2(iter);
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let text = tmp_3.create(|dst| ffi::var_storage_get_string_2(dst, vs));
                    crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1354)
                        .c_string(view::characters(text).first)
                        .newline();
                }
            }
            ffi::list_iterator_next_2(iter);
        }
        ffi::release_saved_vars(storage, handle_var_storage);
    }
}

// ASModule::GetVarPtr

// Overgrowth Online: a global variable's address by its name, cached (misses too).
// Scripts read other characters' variables by name many times a step, and
// AngelScript's own lookup builds a key string and walks a tree of names each time.
// Cleared wherever the globals can move (compiles, ResetGlobals)
pub(crate) unsafe extern "C" fn as_module_get_var_ptr(this: Ptr, name: Ptr) -> Ptr {
    unsafe { lookups::variable(this, name) }
}

// ASModule::GetVarPtrCache
pub(crate) unsafe extern "C" fn as_module_get_var_ptr_cache(this: Ptr, name: Ptr) -> Ptr {
    unsafe { lookups::literal(this, name) }
}

// ASModule::GetGlobalVars
pub(crate) unsafe extern "C" fn as_module_get_global_vars(
    this: Ptr,
    storage: Ptr,
    handle_var_list: Ptr,
) {
    unsafe {
        let module = *this.add(AS_MODULE_MODULE).cast::<Ptr>();
        for index in 0..ffi::as_i_script_module_get_global_var_count(module) {
            let mut name: Ptr = NULL;
            let mut id = 0_i32;
            let mut constant = false;
            ffi::as_i_script_module_get_global_var(
                module,
                index,
                (&raw mut name).cast(),
                NULL,
                (&raw mut id).cast(),
                (&raw mut constant).cast(),
            );
            if constant {
                continue;
            }
            let addr = ffi::as_i_script_module_get_address_of_global_var(module, index);
            saved::VALUES.list_emplace(storage, |record| {
                initialize_var_storage_var_storage(record);
                fill_var(record, name, id, addr, handle_var_list, module);
            });
        }
    }
}

// ASModule::SaveGlobalVars
pub(crate) unsafe extern "C" fn as_module_save_global_vars(this: Ptr) {
    unsafe {
        ffi::as_module_clear_saved_vars(this);
        ffi::as_module_get_global_vars(
            this,
            this.add(AS_MODULE_SAVED_VARS),
            this.add(AS_MODULE_SAVED_HANDLE_VARS),
        );
    }
}

// ASModule::LoadVar
pub(crate) unsafe extern "C" fn as_module_load_var(
    this: Ptr,
    var_type: u32,
    parent_ptr: Ptr,
    parent_index: i32,
    vs: Ptr,
    ptr_2: Ptr,
    handle_var_list: Ptr,
    app_obj_handle_offset: Ptr,
    module: Ptr,
) {
    unsafe {
        if saved::restore_primitive(vs, ptr_2) {
            return;
        }
        if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_ENUM as i32) {
            ffi::memcpy(
                ptr_2,
                *vs.add(VAR_STORAGE_VAR).cast::<Ptr>(),
                *vs.add(VAR_STORAGE_SIZE).cast::<i32>() as u64,
            );
        } else {
            if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_APP_OBJ as i32) {
                let ao: Ptr = *vs.add(VAR_STORAGE_VAR).cast::<Ptr>();
                if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_VEC3 as i32) {
                    view::Components::<3>::load(*ao.add(APP_OBJECT_VAR).cast::<Ptr>()).store(ptr_2);
                } else {
                    if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_IVEC2 as i32) {
                        ffi::ivec2_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                    } else {
                        if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_IVEC3 as i32) {
                            ffi::ivec3_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                        } else {
                            if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_IVEC4 as i32)
                            {
                                ffi::ivec4_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                            } else {
                                if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32)
                                    == (AO_STRING as i32)
                                {
                                    ffi::basic_string_assign_3(
                                        ptr_2,
                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                    );
                                } else {
                                    if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32)
                                        == (AO_ATTACK_SCRIPT_GETTER as i32)
                                    {
                                        ffi::attack_script_getter_assign(
                                            ptr_2,
                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                        );
                                    } else {
                                        if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32)
                                            == (AO_BONE_TRANSFORM as i32)
                                        {
                                            ffi::bone_transform_assign(
                                                ptr_2,
                                                *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                            );
                                        } else {
                                            if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32)
                                                == (AO_QUATERNION as i32)
                                            {
                                                ffi::quaternion_assign(
                                                    ptr_2,
                                                    *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                );
                                            } else {
                                                if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32)
                                                    == (AO_VEC2 as i32)
                                                {
                                                    view::Components::<2>::load(
                                                        *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                    )
                                                    .store(ptr_2);
                                                } else {
                                                    if (*ao.add(APP_OBJECT_TYPE).cast::<u32>()
                                                        as i32)
                                                        == (AO_VEC4 as i32)
                                                    {
                                                        view::Components::<4>::load(
                                                            *ao.add(APP_OBJECT_VAR).cast::<Ptr>(),
                                                        )
                                                        .store(ptr_2);
                                                    } else {
                                                        if (*ao.add(APP_OBJECT_TYPE).cast::<u32>()
                                                            as i32)
                                                            == (AO_NAV_PATH as i32)
                                                        {
                                                            ffi::nav_path_assign(
                                                                ptr_2,
                                                                *ao.add(APP_OBJECT_VAR)
                                                                    .cast::<Ptr>(),
                                                            );
                                                        } else {
                                                            if (*ao
                                                                .add(APP_OBJECT_TYPE)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AO_MAT4 as i32)
                                                            {
                                                                ffi::mat4_assign(
                                                                    ptr_2,
                                                                    *ao.add(APP_OBJECT_VAR)
                                                                        .cast::<Ptr>(),
                                                                );
                                                            } else {
                                                                if (*ao
                                                                    .add(APP_OBJECT_TYPE)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (AO_JSON as i32)
                                                                {
                                                                    ffi::simple_json_wrapper_assign(
                                                                        ptr_2,
                                                                        *ao.add(APP_OBJECT_VAR)
                                                                            .cast::<Ptr>(),
                                                                    );
                                                                } else {
                                                                    if (*ao
                                                                        .add(APP_OBJECT_TYPE)
                                                                        .cast::<u32>()
                                                                        as i32)
                                                                        == (AO_REGISTERED_VALUE
                                                                            as i32)
                                                                    {
                                                                        let saved: Ptr = *ao
                                                                            .add(APP_OBJECT_VAR)
                                                                            .cast::<Ptr>();
                                                                        let mut current_type: i32 =
                                                                            1i32.wrapping_neg();
                                                                        if (var_type as i32)
                                                                            == (VP_GLOBAL as i32)
                                                                        {
                                                                            ffi::as_i_script_module_get_global_var_2(
                                                                                                                        module,
                                                                                                                         parent_index as u32,
                                                                                                                         NULL,
                                                                                                                         NULL,
                                                                                                                         (&raw mut current_type).cast::<u8>()
                                                                                                                    );
                                                                        } else {
                                                                            if (var_type as i32)
                                                                                == (VP_ARRAY as i32)
                                                                            {
                                                                                current_type = ffi::c_script_array_get_element_type_id(parent_ptr);
                                                                            } else {
                                                                                current_type = ffi::as_i_script_object_get_property_type_id(parent_ptr, parent_index as u32);
                                                                            }
                                                                        }
                                                                        if !ptr_2.is_null() && (current_type == ffi::as_i_type_info_get_type_id(*saved.add(SAVED_NATIVE_VALUE_TYPE).cast::<Ptr>())) {
                                                                                                                    ffi::as_i_script_engine_assign_script_object(
                                                                                                                        ffi::as_i_script_module_get_engine(module),
                                                                                                                         ptr_2,
                                                                                                                         *saved.add(SAVED_NATIVE_VALUE_COPY).cast::<Ptr>(),
                                                                                                                         *saved.add(SAVED_NATIVE_VALUE_TYPE).cast::<Ptr>()
                                                                                                                    );
                                                                                                                }
                                                                    } else {
                                                                        if (*ao
                                                                            .add(APP_OBJECT_TYPE)
                                                                            .cast::<u32>()
                                                                            as i32)
                                                                            == (AO_FONTSETUP as i32)
                                                                        {
                                                                            ffi::font_setup_assign(
                                                                                ptr_2,
                                                                                *ao.add(
                                                                                    APP_OBJECT_VAR,
                                                                                )
                                                                                .cast::<Ptr>(),
                                                                            );
                                                                        } else {
                                                                            if (*ao
                                                                                .add(
                                                                                    APP_OBJECT_TYPE,
                                                                                )
                                                                                .cast::<u32>()
                                                                                as i32)
                                                                                == (AO_MODLEVEL
                                                                                    as i32)
                                                                            {
                                                                                ffi::level_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                                                                            } else {
                                                                                if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_TEXTUREASSETREF as i32) {
                                                                                                                            ffi::asset_ref_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                                                                                                                        } else {
                                                                                                                            if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_MODID as i32) {
                                                                                                                                ffi::mod_id_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                                                                                                                            } else {
                                                                                                                                if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_SPAWNERITEM as i32) {
                                                                                                                                    ffi::item_assign(ptr_2, *ao.add(APP_OBJECT_VAR).cast::<Ptr>());
                                                                                                                                } else {
                                                                                                                                    if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_DICTIONARY as i32) {} else {
                                                                                                                                        if (*ao.add(APP_OBJECT_TYPE).cast::<u32>() as i32) == (AO_IGNORED as i32) {} else {
                                                                                                                                            ffi::display_error_3(c_text(c"Error"), c_text(c"Unknown ao.type"));
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32) == (VS_SCRIPT_OBJ as i32) {
                    let mut found: bool = false;
                    let so: Ptr = *vs.add(VAR_STORAGE_VAR).cast::<Ptr>();
                    let obj: Ptr = ptr_2;
                    let hvs_it_storage = std::pin::pin!(Storage::<8>::new(None));
                    let hvs_it = hvs_it_storage.create(|dst| {
                        ffi::list_begin_3(dst, handle_var_list);
                    });
                    while {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_3(
                            hvs_it,
                            tmp_2.create(|dst| {
                                ffi::list_end_3(dst, handle_var_list);
                            }),
                        )
                    } {
                        {
                            if *ffi::list_iterator_get_2(hvs_it)
                                .add(SCRIPT_OBJECT_INSTANCE_PTR)
                                .cast::<u64>()
                                == *so.add(SCRIPT_OBJECT_ORIG_PTR).cast::<u64>()
                            {
                                *ffi::list_iterator_get_2(hvs_it)
                                    .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                    .cast::<Ptr>() = obj;
                                ffi::as_i_script_object_add_ref(
                                    *ffi::list_iterator_get_2(hvs_it)
                                        .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                        .cast::<Ptr>(),
                                );
                                *ffi::list_iterator_get_2(hvs_it)
                                    .add(SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED)
                                    .cast::<bool>() = true;
                                found = true;
                            }
                        }
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            tmp.create(|dst| {
                                ffi::list_iterator_next_3(dst, hvs_it, 0i32);
                            });
                        }
                    }
                    if (found as i32) == (false as i32) {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1514)
                                .bytes(b"Could not find a handle for this script_obj.")
                                .newline();
                        }
                    }
                    let mut count: u32 = 0i32 as u32;
                    let iter2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let iter2 = {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        iter2_storage.create(|dst| {
                            ffi::init_list_const_iterator(
                                dst,
                                tmp_4.create(|dst| {
                                    ffi::list_begin_2(dst, so.add(SCRIPT_OBJECT_STORAGE));
                                }),
                            );
                        })
                    };
                    while {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_5(
                            iter2,
                            tmp_6.create(|dst| {
                                ffi::init_list_const_iterator(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::list_end_2(dst, so.add(SCRIPT_OBJECT_STORAGE));
                                    }),
                                );
                            }),
                        )
                    } {
                        {
                            let so_ptr: Ptr =
                                ffi::as_i_script_object_get_address_of_property(obj, count);
                            let so_vs: Ptr = ffi::list_const_iterator_star(iter2);
                            ffi::as_module_load_var(
                                this,
                                VP_SCRIPT_OBJECT,
                                obj,
                                count as i32,
                                so_vs,
                                so_ptr,
                                handle_var_list,
                                app_obj_handle_offset,
                                module,
                            );
                            count = count.wrapping_add(1u32);
                        }
                        ffi::list_const_iterator_next(iter2);
                    }
                } else {
                    if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                        == (VS_SCRIPT_OBJ_HANDLE as i32)
                    {
                        let hvs_it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let hvs_it_2 = hvs_it_2_storage.create(|dst| {
                            ffi::list_begin_3(dst, handle_var_list);
                        });
                        while {
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_3(
                                hvs_it_2,
                                tmp_8.create(|dst| {
                                    ffi::list_end_3(dst, handle_var_list);
                                }),
                            )
                        } {
                            {
                                if *ffi::list_iterator_get_2(hvs_it_2)
                                    .add(SCRIPT_OBJECT_INSTANCE_PTR)
                                    .cast::<u64>()
                                    == (*vs.add(VAR_STORAGE_VAR).cast::<Ptr>() as u64)
                                {
                                    if (*ffi::list_iterator_get_2(hvs_it_2)
                                        .add(SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE)
                                        .cast::<bool>()
                                        as i32)
                                        == (false as i32)
                                    {
                                        if (*ffi::list_iterator_get_2(hvs_it_2)
                                            .add(SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED)
                                            .cast::<bool>()
                                            as i32)
                                            == (false as i32)
                                        {
                                            *ffi::list_iterator_get_2(hvs_it_2)
                                                .add(SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED)
                                                .cast::<bool>() = true;
                                            let so_2: Ptr = *ffi::list_iterator_get_2(hvs_it_2)
                                                .add(SCRIPT_OBJECT_INSTANCE_VAR)
                                                .add(VAR_STORAGE_VAR)
                                                .cast::<Ptr>();
                                            let engine: Ptr =
                                                ffi::as_i_script_module_get_engine(module);
                                            if (view::characters(so_2.add(SCRIPT_OBJECT_NAME_SPACE))
                                                .is_empty()
                                                as i32)
                                                == (false as i32)
                                            {
                                                ffi::as_i_script_module_set_default_namespace(
                                                    module,
                                                    view::characters(
                                                        so_2.add(SCRIPT_OBJECT_NAME_SPACE),
                                                    )
                                                    .first,
                                                );
                                            }
                                            let script_object_type_info: Ptr =
                                                ffi::as_i_script_module_get_type_info_by_name(
                                                    module,
                                                    view::characters(
                                                        so_2.add(SCRIPT_OBJECT_TYPE_NAME),
                                                    )
                                                    .first,
                                                );
                                            if script_object_type_info != NULL {
                                                // Create a new instance of asIScriptObject
                                                let obj_2:Ptr=ffi::as_i_script_engine_create_uninitialized_script_object(
                                                                                            engine,
                                                                                             script_object_type_info
                                                                                        );
                                                *ffi::list_iterator_get_2(hvs_it_2)
                                                    .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                                    .cast::<Ptr>() = obj_2;
                                                ffi::as_i_script_object_add_ref(
                                                    *ffi::list_iterator_get_2(hvs_it_2)
                                                        .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                                        .cast::<Ptr>(),
                                                );
                                                if obj_2 != NULL {
                                                    let mut count_2: u32 = 0i32 as u32;
                                                    let iter2_2_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let iter2_2 = {
                                                        let tmp_9 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        iter2_2_storage.create(|dst| {
                                                            ffi::init_list_const_iterator(
                                                                dst,
                                                                tmp_9.create(|dst| {
                                                                    ffi::list_begin_2(
                                                                        dst,
                                                                        so_2.add(
                                                                            SCRIPT_OBJECT_STORAGE,
                                                                        ),
                                                                    );
                                                                }),
                                                            );
                                                        })
                                                    };
                                                    while {
                                                        let tmp_10 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        let tmp_11 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        ffi::std_different_5(
                                                                                                    iter2_2,
                                                                                                     tmp_11.create(|dst|{
                                                                                                        ffi::init_list_const_iterator(
                                                                                                            dst,
                                                                                                             tmp_10.create(|dst|{ffi::list_end_2(dst, so_2.add(SCRIPT_OBJECT_STORAGE));})
                                                                                                        );
                                                                                                    })
                                                                                                )
                                                    } {
                                                        {
                                                            let so_ptr_2:Ptr=ffi::as_i_script_object_get_address_of_property(obj_2, count_2);
                                                            let so_vs_2: Ptr =
                                                                ffi::list_const_iterator_star(
                                                                    iter2_2,
                                                                );
                                                            ffi::as_module_load_var(
                                                                this,
                                                                VP_SCRIPT_OBJECT,
                                                                obj_2,
                                                                count_2 as i32,
                                                                so_vs_2,
                                                                so_ptr_2,
                                                                handle_var_list,
                                                                app_obj_handle_offset,
                                                                module,
                                                            );
                                                            count_2 = count_2.wrapping_add(1u32);
                                                        }
                                                        ffi::list_const_iterator_next(iter2_2);
                                                    }
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"asmodule.cpp",
                                                        1557,
                                                    )
                                                    .bytes(b"No matching typename ")
                                                    .text(so_2.add(SCRIPT_OBJECT_TYPE_NAME))
                                                    .bytes(b" in recompiled module.")
                                                    .newline();
                                                }
                                            }
                                            ffi::as_i_script_module_set_default_namespace(
                                                module,
                                                c_text(c""),
                                            );
                                        }
                                    }
                                    if *ffi::list_iterator_get_2(hvs_it_2)
                                        .add(SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED)
                                        .cast::<bool>()
                                    {
                                        if !(*ffi::list_iterator_get_2(hvs_it_2)
                                            .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                            .cast::<Ptr>())
                                        .is_null()
                                        {
                                            *ptr_2.cast::<Ptr>() =
                                                *ffi::list_iterator_get_2(hvs_it_2)
                                                    .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                                    .cast::<Ptr>();
                                            ffi::as_i_script_object_add_ref(*ptr_2.cast::<Ptr>());
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"asmodule.cpp",
                                                    1569,
                                                )
                                                .bytes(b"No pointer created for ScriptObjectType")
                                                .newline();
                                            }
                                        }
                                    } else {
                                        let soihr_storage =
                                            std::pin::pin!(Storage::<32>::new(None));
                                        let soihr = soihr_storage.create(|dst| {
                                            zero_bytes(dst, 32);
                                        });
                                        *soihr
                                            .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_VAR_TYPE)
                                            .cast::<u32>() = var_type;
                                        *soihr
                                            .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR)
                                            .cast::<Ptr>() = parent_ptr;
                                        *soihr
                                            .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX)
                                            .cast::<i32>() = parent_index;
                                        *soihr
                                            .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_ORIG_PTR)
                                            .cast::<u64>() =
                                            *vs.add(VAR_STORAGE_VAR).cast::<Ptr>() as u64;
                                        saved::push_4(app_obj_handle_offset, soihr);
                                    }
                                }
                            }
                            {
                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_7.create(|dst| {
                                    ffi::list_iterator_next_3(dst, hvs_it_2, 0i32);
                                });
                            }
                        }
                    } else {
                        if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                            == (VS_APP_OBJ_HANDLE as i32)
                        {
                            let aoh: Ptr = *vs.add(VAR_STORAGE_VAR).cast::<Ptr>();
                            if !(*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>()).is_null() {
                                *ptr_2.cast::<Ptr>() =
                                    *aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32)
                                    == (AO_IM_FADE_IN as i32)
                                {
                                    let v: Ptr = *aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                    ffi::im_update_behavior_add_ref(v);
                                } else {
                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32)
                                        == (AO_IM_MOVE_IN as i32)
                                    {
                                        let v_2: Ptr =
                                            *aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                        ffi::im_update_behavior_add_ref(v_2);
                                    } else {
                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32)
                                            == (AO_IM_CHANGE_TEXT_FADE_OUT_IN as i32)
                                        {
                                            let v_3: Ptr =
                                                *aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                            ffi::im_update_behavior_add_ref(v_3);
                                        } else {
                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>()
                                                as i32)
                                                == (AO_IM_CHANGE_IMAGE_FADE_OUT_IN as i32)
                                            {
                                                let v_4: Ptr =
                                                    *aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                ffi::im_update_behavior_add_ref(v_4);
                                            } else {
                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>()
                                                    as i32)
                                                    == (AO_IM_PULSE_ALPHA as i32)
                                                {
                                                    let v_5: Ptr = *aoh
                                                        .add(APP_OBJECT_HANDLE_VAR)
                                                        .cast::<Ptr>();
                                                    ffi::im_update_behavior_add_ref(v_5);
                                                } else {
                                                    if (*aoh
                                                        .add(APP_OBJECT_HANDLE_TYPE)
                                                        .cast::<u32>()
                                                        as i32)
                                                        == (AO_IM_PULSE_BORDER_ALPHA as i32)
                                                    {
                                                        let v_6: Ptr = *aoh
                                                            .add(APP_OBJECT_HANDLE_VAR)
                                                            .cast::<Ptr>();
                                                        ffi::im_update_behavior_add_ref(v_6);
                                                    } else {
                                                        if (*aoh
                                                            .add(APP_OBJECT_HANDLE_TYPE)
                                                            .cast::<u32>()
                                                            as i32)
                                                            == (AO_IM_MOUSE_OVER_MOVE as i32)
                                                        {
                                                            let v_7: Ptr = *aoh
                                                                .add(APP_OBJECT_HANDLE_VAR)
                                                                .cast::<Ptr>();
                                                            ffi::im_mouse_over_behavior_add_ref(
                                                                v_7,
                                                            );
                                                        } else {
                                                            if (*aoh
                                                                .add(APP_OBJECT_HANDLE_TYPE)
                                                                .cast::<u32>()
                                                                as i32)
                                                                == (AO_IM_MOUSE_OVER_SCALE as i32)
                                                            {
                                                                let v_8: Ptr = *aoh
                                                                    .add(APP_OBJECT_HANDLE_VAR)
                                                                    .cast::<Ptr>();
                                                                ffi::im_mouse_over_behavior_add_ref(
                                                                    v_8,
                                                                );
                                                            } else {
                                                                if (*aoh
                                                                    .add(APP_OBJECT_HANDLE_TYPE)
                                                                    .cast::<u32>()
                                                                    as i32)
                                                                    == (AO_IM_MOUSE_OVER_SHOW_BORDER
                                                                        as i32)
                                                                {
                                                                    let v_9: Ptr = *aoh
                                                                        .add(APP_OBJECT_HANDLE_VAR)
                                                                        .cast::<Ptr>();
                                                                    ffi::im_mouse_over_behavior_add_ref(v_9);
                                                                } else {
                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_MOUSE_OVER_PULSE_COLOR as i32) {
                                                                                                                let v_10:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                ffi::im_mouse_over_behavior_add_ref(v_10);
                                                                                                            } else {
                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_MOUSE_OVER_PULSE_BORDER as i32) {
                                                                                                                    let v_11:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                    ffi::im_mouse_over_behavior_add_ref(v_11);
                                                                                                                } else {
                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_MOUSE_OVER_PULSE_BORDER_ALPHA as i32) {
                                                                                                                        let v_12:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                        ffi::im_mouse_over_behavior_add_ref(v_12);
                                                                                                                    } else {
                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_MOUSE_OVER_FADE_IN as i32) {
                                                                                                                            let v_13:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                            ffi::im_mouse_over_behavior_add_ref(v_13);
                                                                                                                        } else {
                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_FIXED_MESSAGE_ON_MOUSE_OVER as i32) {
                                                                                                                                let v_14:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                ffi::im_mouse_over_behavior_add_ref(v_14);
                                                                                                                            } else {
                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_FIXED_MESSAGE_ON_CLICK as i32) {
                                                                                                                                    let v_15:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                    ffi::im_mouse_click_behavior_add_ref(v_15);
                                                                                                                                } else {
                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_MESSAGE as i32) {
                                                                                                                                        let v_16:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                        crate::gui::imui::message::add_ref(v_16);
                                                                                                                                    } else {
                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IMGUI as i32) {
                                                                                                                                            let v_17:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                            ffi::imgui_add_ref(v_17);
                                                                                                                                        } else {
                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_ELEMENT as i32) {
                                                                                                                                                let v_18:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                ffi::im_element_add_ref(v_18);
                                                                                                                                            } else {
                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_CONTAINER as i32) {
                                                                                                                                                    let v_19:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                    ffi::im_element_add_ref(v_19);
                                                                                                                                                } else {
                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_DIVIDER as i32) {
                                                                                                                                                        let v_20:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                        ffi::im_element_add_ref(v_20);
                                                                                                                                                    } else {
                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_IMAGE as i32) {
                                                                                                                                                            let v_21:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                            ffi::im_element_add_ref(v_21);
                                                                                                                                                        } else {
                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_TEXT as i32) {
                                                                                                                                                                let v_22:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                                ffi::im_element_add_ref(v_22);
                                                                                                                                                            } else {
                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_TEXT_SELECTION_LIST as i32) {
                                                                                                                                                                    let v_23:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                                    ffi::im_element_add_ref(v_23);
                                                                                                                                                                } else {
                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_IM_SPACER as i32) {
                                                                                                                                                                        let v_24:Ptr=*aoh.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>();
                                                                                                                                                                        ffi::im_element_add_ref(v_24);
                                                                                                                                                                    } else {
                                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_GAME_OBJECT as i32) {} else {
                                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_AMBIENT_SOUND_OBJECT as i32) {} else {
                                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_CAMERA_OBJECT as i32) {} else {
                                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_DECAL_OBJECT as i32) {} else {
                                                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_DYNAMIC_LIGHT_OBJECT as i32) {} else {
                                                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_ENV_OBJECT as i32) {} else {
                                                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_GROUP_OBJECT as i32) {} else {
                                                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_HOTSPOT_OBJECT as i32) {} else {
                                                                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_ITEM_OBJECT as i32) {} else {
                                                                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_LIGHT_PROBE_OBJECT as i32) {} else {
                                                                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_LIGHT_VOLUME_OBJECT as i32) {} else {
                                                                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_MOVEMENT_OBJECT as i32) {} else {
                                                                                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_NAVMESH_CONNECTION_OBJECT as i32) {} else {
                                                                                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_NAVMESH_HINT_OBJECT as i32) {} else {
                                                                                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_NAVMESH_REGION_OBJECT as i32) {} else {
                                                                                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_PATH_POINT_OBJECT as i32) {} else {
                                                                                                                                                                                                                                        if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_PLACEHOLDER_OBJECT as i32) {} else {
                                                                                                                                                                                                                                            if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_REFLECTION_CAPTURE_OBJECT as i32) {} else {
                                                                                                                                                                                                                                                if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_RIGGED_OBJECT as i32) {} else {
                                                                                                                                                                                                                                                    if (*aoh.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32) == (AO_TERRAIN_OBJECT as i32) {} else {
                                                                                                                                                                                                                                                        {
                                                                                                                                                                                                                                                            crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1702)
                                                                                                                                                                                                                                                                .bytes(b"Unhandled _ao_ type ")
                                                                                                                                                                                                                                                                .newline();
                                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                                        {};
                                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                                }
                                                                                                                                                                                                                                            }
                                                                                                                                                                                                                                        }
                                                                                                                                                                                                                                    }
                                                                                                                                                                                                                                }
                                                                                                                                                                                                                            }
                                                                                                                                                                                                                        }
                                                                                                                                                                                                                    }
                                                                                                                                                                                                                }
                                                                                                                                                                                                            }
                                                                                                                                                                                                        }
                                                                                                                                                                                                    }
                                                                                                                                                                                                }
                                                                                                                                                                                            }
                                                                                                                                                                                        }
                                                                                                                                                                                    }
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                        }
                                                                                                                                                                    }
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                        }
                                                                                                                                                    }
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                *ptr_2.cast::<Ptr>() = NULL;
                            }
                        } else {
                            if (*vs.add(VAR_STORAGE_TYPE).cast::<u32>() as i32)
                                == (VS_TEMPLATE as i32)
                            {
                                let to: Ptr = *vs.add(VAR_STORAGE_VAR).cast::<Ptr>();
                                if (*to.add(TEMPLATE_OBJECT_TYPE).cast::<u32>() as i32)
                                    == (TO_ARRAY as i32)
                                {
                                    let storage: Ptr = *to.add(TEMPLATE_OBJECT_VAR).cast::<Ptr>();
                                    let array: Ptr = ptr_2;
                                    ffi::c_script_array_resize(
                                        array,
                                        ffi::list_size(storage) as u32,
                                    );
                                    let mut count_3: u32 = 0i32 as u32;
                                    let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let iter = iter_storage.create(|dst| {
                                        ffi::list_begin_4(dst, storage);
                                    });
                                    while {
                                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::std_different_5(
                                            iter,
                                            tmp_15.create(|dst| {
                                                ffi::list_end_4(dst, storage);
                                            }),
                                        )
                                    } {
                                        {
                                            ffi::as_module_load_var(
                                                this,
                                                VP_ARRAY,
                                                array,
                                                count_3 as i32,
                                                ffi::list_const_iterator_star(iter),
                                                ffi::c_script_array_at(array, count_3),
                                                handle_var_list,
                                                app_obj_handle_offset,
                                                module,
                                            );
                                            count_3 = count_3.wrapping_add(1u32);
                                        }
                                        ffi::list_const_iterator_next(iter);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ASModule::LoadGlobalVars
pub(crate) unsafe extern "C" fn as_module_load_global_vars(this: Ptr) {
    unsafe {
        let storage: Ptr = this.add(AS_MODULE_SAVED_VARS);
        let app_obj_handle_offset_storage =
            std::pin::pin!(Storage::<24>::new(Some(saved::clear_4)));
        let app_obj_handle_offset = app_obj_handle_offset_storage.create(|dst| {
            ffi::init_list_4(dst);
        });
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::list_begin_4(dst, storage);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_5(
                iter,
                tmp.create(|dst| {
                    ffi::list_end_4(dst, storage);
                }),
            )
        } {
            {
                let vs: Ptr = ffi::list_const_iterator_star(iter);
                let index: i32 = ffi::as_i_script_module_get_global_var_index_by_name(
                    *this.add(AS_MODULE_MODULE).cast::<Ptr>(),
                    view::characters(vs.add(VAR_STORAGE_NAME)).first,
                );
                let ptr_2: Ptr = ffi::as_i_script_module_get_address_of_global_var(
                    *this.add(AS_MODULE_MODULE).cast::<Ptr>(),
                    index as u32,
                );
                if !ptr_2.is_null() {
                    ffi::as_module_load_var(
                        this,
                        VP_GLOBAL,
                        *this.add(AS_MODULE_MODULE).cast::<Ptr>(),
                        index,
                        vs,
                        ptr_2,
                        this.add(AS_MODULE_SAVED_HANDLE_VARS),
                        app_obj_handle_offset,
                        *this.add(AS_MODULE_MODULE).cast::<Ptr>(),
                    );
                }
            }
            ffi::list_const_iterator_next(iter);
        }
        let soihr_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let soihr_it = soihr_it_storage.create(|dst| {
            ffi::init_list_iterator(dst);
        });
        let hvs_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let hvs_it = hvs_it_storage.create(|dst| {
            ffi::init_list_iterator_2(dst);
        });
        {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::list_iterator_assign(
                    soihr_it,
                    tmp_2.create(|dst| {
                        ffi::list_begin_5(dst, app_obj_handle_offset);
                    }),
                );
            }
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    soihr_it,
                    tmp_4.create(|dst| {
                        ffi::list_end_5(dst, app_obj_handle_offset);
                    }),
                )
            } {
                {
                    {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::list_iterator_assign_2(
                                hvs_it,
                                tmp_5.create(|dst| {
                                    ffi::list_begin_3(dst, this.add(AS_MODULE_SAVED_HANDLE_VARS));
                                }),
                            );
                        }
                        while {
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_3(
                                hvs_it,
                                tmp_7.create(|dst| {
                                    ffi::list_end_3(dst, this.add(AS_MODULE_SAVED_HANDLE_VARS));
                                }),
                            )
                        } {
                            {
                                if *ffi::list_iterator_get_2(hvs_it)
                                    .add(SCRIPT_OBJECT_INSTANCE_PTR)
                                    .cast::<u64>()
                                    == *ffi::list_iterator_get_3(soihr_it)
                                        .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_ORIG_PTR)
                                        .cast::<u64>()
                                {
                                    let mut ptr_3: Ptr = NULL;
                                    {
                                        match *ffi::list_iterator_get_3(soihr_it)
                                            .add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_VAR_TYPE)
                                            .cast::<u32>()
                                            as i32
                                        {
                                            key if key == (VP_GLOBAL as i32) => {
                                                ptr_3 = ffi::as_i_script_module_get_address_of_global_var(
                                                *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR).cast::<Ptr>(),
                                                 *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX).cast::<i32>() as u32
                                            );
                                            }
                                            key if key == (VP_SCRIPT_OBJECT as i32) => {
                                                ptr_3 = ffi::as_i_script_object_get_address_of_property(
                                                *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR).cast::<Ptr>(),
                                                 *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX).cast::<i32>() as u32
                                            );
                                            }
                                            key if key == (VP_ARRAY as i32) => {
                                                ptr_3 = ffi::c_script_array_at(
                                                *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR).cast::<Ptr>(),
                                                 *ffi::list_iterator_get_3(soihr_it).add(SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX).cast::<i32>() as u32
                                            );
                                            }
                                            _ => {}
                                        }
                                    }
                                    if !(*ffi::list_iterator_get_2(hvs_it)
                                        .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                        .cast::<Ptr>())
                                    .is_null()
                                        && !ptr_3.is_null()
                                    {
                                        *ptr_3.cast::<Ptr>() = *ffi::list_iterator_get_2(hvs_it)
                                            .add(SCRIPT_OBJECT_INSTANCE_NEW_PTR)
                                            .cast::<Ptr>();
                                        ffi::as_i_script_object_add_ref(*ptr_3.cast::<Ptr>());
                                    } else {
                                        {
                                            crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1764)
                                                .bytes(b"No pointer created for ScriptObjectType, it should have.")
                                                .newline();
                                        }
                                    }
                                }
                            }
                            {
                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_6.create(|dst| {
                                    ffi::list_iterator_next_3(dst, hvs_it, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_3.create(|dst| {
                        ffi::list_iterator_next_5(dst, soihr_it, 0i32);
                    });
                }
            }
        }
        ffi::as_module_clear_saved_vars(this);
    }
}

// ASModule::Recompile
pub(crate) unsafe extern "C" fn as_module_recompile(this: Ptr) {
    unsafe {
        let _p1773 = crate::graphics::frame_timers::zone(c"Recompile");
        ffi::as_module_save_global_vars(this);
        let r: i32 = ffi::as_module_compile_script(this, this.add(AS_MODULE_SCRIPT_PATH));
        if r < 0i32 {
            ffi::as_module_clear_saved_vars(this);
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Could not compile script: %s"),
                ffi::path_get_full_path(this.add(AS_MODULE_SCRIPT_PATH)),
            );
            return;
        }
        ffi::as_module_load_global_vars(this);
    }
}

// ASModule::AttachToEngine
pub(crate) unsafe extern "C" fn as_module_attach_to_engine(this: Ptr, engine: Ptr) {
    crate::script_state::forget_layout(this);
    unsafe {
        *this.add(AS_MODULE_MODULE).cast::<Ptr>() =
            ffi::as_i_script_engine_get_module(engine, NULL, AS_GM_ALWAYS_CREATE);
    }
}

// ASModule::GetScriptPath
pub(crate) unsafe extern "C" fn as_module_get_script_path(this: Ptr) -> Ptr {
    unsafe { this.add(AS_MODULE_SCRIPT_PATH) }
}

// ASModule::GetCorrectedLine
pub(crate) unsafe extern "C" fn as_module_get_corrected_line(
    output: Ptr,
    this: Ptr,
    line: i32,
) -> Ptr {
    unsafe {
        ffi::script_file_get_corrected_line(
            output,
            *this.add(AS_MODULE_SCRIPT_FILE_PTR).cast::<Ptr>(),
            line as u32,
        );
        output
    }
}

// ASModule::ResetGlobals
pub(crate) unsafe extern "C" fn as_module_reset_globals(this: Ptr) {
    unsafe {
        ffi::as_i_script_module_reset_global_vars(*this.add(AS_MODULE_MODULE).cast::<Ptr>());
        lookups::clear_variables(this);
    }
}

// ASModule::GetFunctionID
pub(crate) unsafe extern "C" fn as_module_get_function_id(this: Ptr, function_name: Ptr) -> Ptr {
    unsafe { lookups::function(this, function_name) }
}

// ASModule::GetInternalScriptModule
pub(crate) unsafe extern "C" fn as_module_get_internal_script_module(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_MODULE_MODULE).cast::<Ptr>() }
}

// AppObject::AppObject
pub(crate) unsafe extern "C" fn initialize_app_object_app_object(this: Ptr) {
    unsafe {
        *this.add(APP_OBJECT_VAR).cast::<Ptr>() = NULL;
    }
}

// AppObject::destroy
pub(crate) unsafe extern "C" fn app_object_destroy(this: Ptr) {
    unsafe {
        'choice_1: {
            match *this.add(APP_OBJECT_TYPE).cast::<u32>() as i32 {
                key if key == (AO_VEC3 as i32) => {
                    ffi::delete_vec3(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_IVEC2 as i32) => {
                    ffi::delete_ivec2(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_IVEC3 as i32) => {
                    ffi::delete_ivec3(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_IVEC4 as i32) => {
                    ffi::delete_ivec4(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_STRING as i32) => {
                    saved::delete_label(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_ATTACK_SCRIPT_GETTER as i32) => {
                    ffi::delete_attack_script_getter(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_BONE_TRANSFORM as i32) => {
                    ffi::delete_bone_transform(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_QUATERNION as i32) => {
                    ffi::delete_quaternion(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_VEC2 as i32) => {
                    ffi::delete_vec2(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_VEC4 as i32) => {
                    ffi::delete_vec4(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_NAV_PATH as i32) => {
                    ffi::delete_nav_path(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_MAT4 as i32) => {
                    ffi::delete_mat4(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_REGISTERED_VALUE as i32) => {
                    {
                        let saved: Ptr = *this.add(APP_OBJECT_VAR).cast::<Ptr>();
                        ffi::as_i_script_engine_release_script_object(
                            ffi::as_i_type_info_get_engine(
                                *saved.add(SAVED_NATIVE_VALUE_TYPE).cast::<Ptr>(),
                            ),
                            *saved.add(SAVED_NATIVE_VALUE_COPY).cast::<Ptr>(),
                            *saved.add(SAVED_NATIVE_VALUE_TYPE).cast::<Ptr>(),
                        );
                        ffi::delete_saved_native_value(saved);
                        break 'choice_1;
                    }
                    ffi::delete_simple_json_wrapper(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_JSON as i32) => {
                    ffi::delete_simple_json_wrapper(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_FONTSETUP as i32) => {
                    ffi::delete_font_setup(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_IMUI_IMAGE as i32) => {
                    ffi::delete_imui_image(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_IMUI_TEXT as i32) => {
                    ffi::delete_imui_text(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_MODLEVEL as i32) => {
                    ffi::delete_mod_instance_level(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_TEXTUREASSETREF as i32) => {
                    ffi::delete_asset_ref_texture_asset(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_MODID as i32) => {
                    ffi::delete_mod_id(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_SPAWNERITEM as i32) => {
                    ffi::delete_mod_instance_item(*this.add(APP_OBJECT_VAR).cast::<Ptr>());
                }
                key if key == (AO_UNKNOWN as i32) => {}
                key if key == (AO_IGNORED as i32) => {}
                _ => {
                    crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 1895)
                        .bytes(b"No destroy for unhandled type: ")
                        .c_string(ffi::app_object_type_string(
                            *this.add(APP_OBJECT_TYPE).cast::<u32>(),
                        ))
                        .bytes(b" in AppObject")
                        .newline();
                }
            }
        }
        *this.add(APP_OBJECT_VAR).cast::<Ptr>() = NULL;
    }
}

// AppObjectHandle::AppObjectHandle
pub(crate) unsafe extern "C" fn initialize_app_object_handle_app_object_handle(this: Ptr) {
    unsafe {
        *this.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_UNKNOWN;
        *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>() = NULL;
    }
}

// AppObjectHandle::destroy
pub(crate) unsafe extern "C" fn app_object_handle_destroy(this: Ptr) {
    unsafe {
        if !(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>()).is_null() {
            {
                match *this.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() as i32 {
                    key if key == (AO_IM_FADE_IN as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOVE_IN as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_CHANGE_TEXT_FADE_OUT_IN as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_CHANGE_IMAGE_FADE_OUT_IN as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_PULSE_ALPHA as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_PULSE_BORDER_ALPHA as i32) => {
                        ffi::im_update_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_MOVE as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_SCALE as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_SHOW_BORDER as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_PULSE_COLOR as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_PULSE_BORDER as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_PULSE_BORDER_ALPHA as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MOUSE_OVER_FADE_IN as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_FIXED_MESSAGE_ON_MOUSE_OVER as i32) => {
                        ffi::im_mouse_over_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_FIXED_MESSAGE_ON_CLICK as i32) => {
                        ffi::im_mouse_click_behavior_release(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IM_MESSAGE as i32) => {
                        crate::gui::imui::message::release_message(
                            *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>(),
                        );
                    }
                    key if key == (AO_IMGUI as i32) => {
                        ffi::imgui_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_ELEMENT as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_CONTAINER as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_DIVIDER as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_IMAGE as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_TEXT as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_TEXT_SELECTION_LIST as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_IM_SPACER as i32) => {
                        ffi::im_element_release(*this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>());
                    }
                    key if key == (AO_GAME_OBJECT as i32)
                        || key == (AO_AMBIENT_SOUND_OBJECT as i32)
                        || key == (AO_CAMERA_OBJECT as i32)
                        || key == (AO_DECAL_OBJECT as i32)
                        || key == (AO_DYNAMIC_LIGHT_OBJECT as i32)
                        || key == (AO_ENV_OBJECT as i32)
                        || key == (AO_GROUP_OBJECT as i32)
                        || key == (AO_HOTSPOT_OBJECT as i32)
                        || key == (AO_ITEM_OBJECT as i32)
                        || key == (AO_LIGHT_PROBE_OBJECT as i32)
                        || key == (AO_LIGHT_VOLUME_OBJECT as i32)
                        || key == (AO_MOVEMENT_OBJECT as i32)
                        || key == (AO_NAVMESH_CONNECTION_OBJECT as i32)
                        || key == (AO_NAVMESH_HINT_OBJECT as i32)
                        || key == (AO_NAVMESH_REGION_OBJECT as i32)
                        || key == (AO_PATH_POINT_OBJECT as i32)
                        || key == (AO_PLACEHOLDER_OBJECT as i32)
                        || key == (AO_REFLECTION_CAPTURE_OBJECT as i32)
                        || key == (AO_RIGGED_OBJECT as i32)
                        || key == (AO_TERRAIN_OBJECT as i32) => {}
                    _ => {
                        crate::logging::Line::new(ERROR, b"__", b"asmodule.cpp", 2006)
                            .bytes(b"No destroy for unhandled type: ")
                            .c_string(ffi::app_object_type_string(
                                *this.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>(),
                            ))
                            .bytes(b" in AppObject")
                            .newline();
                    }
                }
            }
        }
        *this.add(APP_OBJECT_HANDLE_TYPE).cast::<u32>() = AO_UNKNOWN;
        *this.add(APP_OBJECT_HANDLE_VAR).cast::<Ptr>() = NULL;
    }
}

// TemplateObject::TemplateObject
pub(crate) unsafe extern "C" fn initialize_template_object_template_object(this: Ptr) {
    unsafe {
        crate::text::empty(this.add(TEMPLATE_OBJECT_SUB_TYPE_NAME));
        *this.add(TEMPLATE_OBJECT_VAR).cast::<Ptr>() = NULL;
    }
}

// TemplateObject::destroy
pub(crate) unsafe extern "C" fn template_object_destroy(this: Ptr) {
    unsafe {
        if *this.add(TEMPLATE_OBJECT_TYPE).cast::<u32>() == TO_ARRAY {
            let list = this.add(TEMPLATE_OBJECT_VAR).cast::<Ptr>().replace(NULL);
            if !list.is_null() {
                saved::release_records(list);
                saved::VALUES.list_delete(list);
            }
        }
    }
}

// AppObjectTypeString
pub(crate) unsafe extern "C" fn app_object_type_string(aot: u32) -> Ptr {
    {
        {
            match aot as i32 {
                key if key == (AO_VEC3 as i32) => c_text(c"_ao_vec3"),
                key if key == (AO_VEC4 as i32) => c_text(c"_ao_vec4"),
                key if key == (AO_IVEC2 as i32) => c_text(c"_ao_ivec2"),
                key if key == (AO_IVEC3 as i32) => c_text(c"_ao_ivec3"),
                key if key == (AO_IVEC4 as i32) => c_text(c"_ao_ivec4"),
                key if key == (AO_STRING as i32) => c_text(c"_ao_string"),
                key if key == (AO_AMBIENT_SOUND_OBJECT as i32) => {
                    c_text(c"_ao_ambient_sound_object")
                }
                key if key == (AO_CAMERA_OBJECT as i32) => c_text(c"_ao_camera_object"),
                key if key == (AO_DECAL_OBJECT as i32) => c_text(c"_ao_decal_object"),
                key if key == (AO_DYNAMIC_LIGHT_OBJECT as i32) => {
                    c_text(c"_ao_dynamic_light_object")
                }
                key if key == (AO_ENV_OBJECT as i32) => c_text(c"_ao_env_object"),
                key if key == (AO_GAME_OBJECT as i32) => c_text(c"_ao_game_object"),
                key if key == (AO_GROUP_OBJECT as i32) => c_text(c"_ao_group_object"),
                key if key == (AO_HOTSPOT_OBJECT as i32) => c_text(c"_ao_hotspot_object"),
                key if key == (AO_ITEM_OBJECT as i32) => c_text(c"_ao_item_object"),
                key if key == (AO_LIGHT_PROBE_OBJECT as i32) => c_text(c"_ao_light_probe_object"),
                key if key == (AO_LIGHT_VOLUME_OBJECT as i32) => c_text(c"_ao_light_volume_object"),
                key if key == (AO_MOVEMENT_OBJECT as i32) => c_text(c"_ao_movement_object"),
                key if key == (AO_NAVMESH_CONNECTION_OBJECT as i32) => {
                    c_text(c"_ao_navmesh_connection_object")
                }
                key if key == (AO_NAVMESH_HINT_OBJECT as i32) => c_text(c"_ao_navmesh_hint_object"),
                key if key == (AO_NAVMESH_REGION_OBJECT as i32) => {
                    c_text(c"_ao_navmesh_region_object")
                }
                key if key == (AO_PATH_POINT_OBJECT as i32) => c_text(c"_ao_path_point_object"),
                key if key == (AO_PLACEHOLDER_OBJECT as i32) => c_text(c"_ao_placeholder_object"),
                key if key == (AO_REFLECTION_CAPTURE_OBJECT as i32) => {
                    c_text(c"_ao_reflection_capture_object")
                }
                key if key == (AO_RIGGED_OBJECT as i32) => c_text(c"_ao_rigged_object"),
                key if key == (AO_TERRAIN_OBJECT as i32) => c_text(c"_ao_terrain_object"),
                key if key == (AO_ATTACK_SCRIPT_GETTER as i32) => {
                    c_text(c"_ao_attack_script_getter")
                }
                key if key == (AO_BONE_TRANSFORM as i32) => c_text(c"_ao_bone_transform"),
                key if key == (AO_QUATERNION as i32) => c_text(c"_ao_quaternion"),
                key if key == (AO_VEC2 as i32) => c_text(c"_ao_vec2"),
                key if key == (AO_NAV_PATH as i32) => c_text(c"_ao_nav_path"),
                key if key == (AO_MAT4 as i32) => c_text(c"_ao_mat4"),
                key if key == (AO_REGISTERED_VALUE as i32) => c_text(c"_ao_registered_value"),
                key if key == (AO_JSON as i32) => c_text(c"_ao_json"),
                key if key == (AO_FONTSETUP as i32) => c_text(c"_ao_fontsetup"),
                key if key == (AO_MODLEVEL as i32) => c_text(c"_ao_modlevel"),
                key if key == (AO_TEXTUREASSETREF as i32) => c_text(c"_ao_texetureassetref"),
                key if key == (AO_MODID as i32) => c_text(c"_ao_modid"),
                key if key == (AO_SPAWNERITEM as i32) => c_text(c"_ao_spawneritem"),
                key if key == (AO_IM_FADE_IN as i32) => c_text(c"_ao_IMFadeIn"),
                key if key == (AO_IM_MOVE_IN as i32) => c_text(c"_ao_IMMoveIn"),
                key if key == (AO_IM_CHANGE_TEXT_FADE_OUT_IN as i32) => {
                    c_text(c"_ao_IMChangeTextFadeOutIn")
                }
                key if key == (AO_IM_CHANGE_IMAGE_FADE_OUT_IN as i32) => {
                    c_text(c"_ao_IMChangeImageFadeOutIn")
                }
                key if key == (AO_IM_PULSE_ALPHA as i32) => c_text(c"_ao_IMPulseAlpha"),
                key if key == (AO_IM_PULSE_BORDER_ALPHA as i32) => {
                    c_text(c"_ao_IMPulseBorderAlpha")
                }
                key if key == (AO_IM_MOUSE_OVER_MOVE as i32) => c_text(c"_ao_IMMouseOverMove"),
                key if key == (AO_IM_MOUSE_OVER_SCALE as i32) => c_text(c"_ao_IMMouseOverScale"),
                key if key == (AO_IM_MOUSE_OVER_SHOW_BORDER as i32) => {
                    c_text(c"_ao_IMMouseOverShowBorder")
                }
                key if key == (AO_IM_MOUSE_OVER_PULSE_COLOR as i32) => {
                    c_text(c"_ao_IMMouseOverPulseColor")
                }
                key if key == (AO_IM_MOUSE_OVER_PULSE_BORDER as i32) => {
                    c_text(c"_ao_IMMouseOverPulseBorder")
                }
                key if key == (AO_IM_MOUSE_OVER_PULSE_BORDER_ALPHA as i32) => {
                    c_text(c"_ao_IMMouseOverPulseBorderAlpha")
                }
                key if key == (AO_IM_MOUSE_OVER_FADE_IN as i32) => c_text(c"_ao_IMMouseOverFadeIn"),
                key if key == (AO_IM_FIXED_MESSAGE_ON_MOUSE_OVER as i32) => {
                    c_text(c"_ao_IMFixedMessageOnMouseOver")
                }
                key if key == (AO_IM_FIXED_MESSAGE_ON_CLICK as i32) => {
                    c_text(c"_ao_IMFixedMessageOnClick")
                }
                key if key == (AO_IM_MESSAGE as i32) => c_text(c"_ao_IMMessage"),
                key if key == (AO_IMGUI as i32) => c_text(c"_ao_IMGUI"),
                key if key == (AO_IM_ELEMENT as i32) => c_text(c"_ao_IMElement"),
                key if key == (AO_IM_CONTAINER as i32) => c_text(c"_ao_IMContainer"),
                key if key == (AO_IM_DIVIDER as i32) => c_text(c"_ao_IMDivider"),
                key if key == (AO_IM_IMAGE as i32) => c_text(c"_ao_IMImage"),
                key if key == (AO_IM_TEXT as i32) => c_text(c"_ao_IMText"),
                key if key == (AO_IM_TEXT_SELECTION_LIST as i32) => {
                    c_text(c"_ao_IMTextSelectionList")
                }
                key if key == (AO_IM_SPACER as i32) => c_text(c"_ao_IMSpacer"),
                key if key == (AO_IMUI_IMAGE as i32) => c_text(c"_ao_IMUIImage"),
                key if key == (AO_IMUI_TEXT as i32) => c_text(c"_ao_IMUIText"),
                key if key == (AO_DICTIONARY as i32) => c_text(c"_ao_dictionary"),
                key if key == (AO_UNKNOWN as i32) => c_text(c"_ao_unknown"),
                key if key == (AO_IGNORED as i32) => c_text(c"_ao_ignored"),
                _ => c_text(c"UNKNOWN TYPE"),
            }
        }
    }
}

pub(crate) unsafe fn initialize_module(p: Ptr) {
    unsafe {
        // No module or cached code exists until compilation succeeds.
        p.write_bytes(0, 4352);
        view::owners::tree(p.add(AS_MODULE_FAST_VAR_PTR_MAP));
        view::owners::chain(p.add(AS_MODULE_VAR_PTR_BY_NAME));
        view::owners::chain(p.add(AS_MODULE_FUNC_MAP));
        p.add(AS_MODULE_SCRIPT_PATH)
            .cast::<crate::internal::path::AssetPath>()
            .write(Default::default());
        view::owners::list(p.add(AS_MODULE_SAVED_VARS));
        view::owners::list(p.add(AS_MODULE_SAVED_HANDLE_VARS));
    }
}
/// Saved variables and handle lists are already drained before VM shutdown.
pub(crate) unsafe fn release_module(p: Ptr) {
    unsafe { lookups::release(p) }
}
