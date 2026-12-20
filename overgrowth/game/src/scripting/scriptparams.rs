//! Scripting/scriptparams from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scriptparams.cpp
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
#[path = "parameters.rs"]
pub mod checkpoint;
#[path = "bindings/scriptparams.rs"]
mod ffi;
pub(crate) mod owned;
#[path = "remote_params.rs"]
pub(crate) mod remote_params;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, view};

const SCRIPT_PARAMS_PARAMETER_MAP: usize = 8;
const PAIR_SECOND: usize = 32;
const SCRIPT_PARAMS_OBJ_ID: usize = 0;
const F_VAL: usize = 0;
const I_VAL: usize = 0;
const SCRIPT_PARAM_STR_VAL: usize = 48;
const PAIR_FIRST: usize = 0;
const SCRIPT_PARAM_TYPE: usize = 40;
const SCRIPT_PARAM_EDITOR: usize = 0;
const EDITOR_TYPE: usize = 0;
const EDITOR_DETAILS: usize = 8;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const FATAL: u32 = 32u32;
const STRING: u32 = 0u32;
const JSON: u32 = 3u32;
const FLOAT: u32 = 1u32;
const INT: u32 = 2u32;
const OTHER: u32 = 4u32;
const WARNING: u32 = 8u32;
const TEXTFIELD: u32 = 1u32;
const DISPLAY_SLIDER: u32 = 2u32;
const COLOR_PICKER: u32 = 3u32;
const CHECKBOX: u32 = 4u32;
const CUSTOM_WINDOW_LAUNCHER: u32 = 7u32;

// (anonymous namespace)::ScriptGetFloat
pub(crate) unsafe extern "C" fn anonymous_namespace_script_get_float(
    params: Ptr,
    key_value: Ptr,
) -> f32 {
    unsafe {
        let mut value: f32 = 0.0f32;
        if ffi::read_level_hook_float_parameter(params, key_value, (&raw mut value).cast::<u8>()) {
            value
        } else {
            ffi::script_params_as_get_float(params, key_value)
        }
    }
}

// (anonymous namespace)::ScriptHasParam
pub(crate) unsafe extern "C" fn anonymous_namespace_script_has_param(
    params: Ptr,
    key_value: Ptr,
) -> bool {
    unsafe {
        let mut value: f32 = 0.0f32;
        ffi::script_params_has_param(params, key_value)
            || ffi::read_level_hook_float_parameter(
                params,
                key_value,
                (&raw mut value).cast::<u8>(),
            )
    }
}

// ScriptParams::RegisterScriptInstance
pub(crate) unsafe extern "C" fn script_params_register_script_instance(this: Ptr, context: Ptr) {
    unsafe {
        ffi::as_context_register_global_property(context, c_text(c"ScriptParams params"), this);
    }
}

// ScriptParams::RegisterScriptType
pub(crate) unsafe extern "C" fn script_params_register_script_type(context: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_type_exists(
                context,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ScriptParams"));
                }),
            )
        } {
            return;
        }
        ffi::as_context_register_object_type(
            context,
            c_text(c"ScriptParams"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_get_string_val as *const ())
            .method(
                context,
                c"ScriptParams",
                c"const string &GetString (const string &in key)",
                None,
            );
        HostCall::ObjectFirst(
            crate::scripting::scriptparams::anonymous_namespace_script_get_float as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"float GetFloat (const string &in key)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_get_int as *const ())
            .method(
                context,
                c"ScriptParams",
                c"int GetInt (const string &in key)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::assign_script_float as *const ()).method(
            context,
            c"ScriptParams",
            c"float SetFloat (const string &in key, float val)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::assign_script_int as *const ()).method(
            context,
            c"ScriptParams",
            c"int SetInt (const string &in key, int)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_set_string as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void SetString (const string &in key, const string &in val)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_add_int as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void AddInt (const string &in key, int default_val)",
                None,
            );
        HostCall::Method(
            crate::scripting::scriptparams::script_params_as_add_int_slider as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"void AddIntSlider (const string &in key, int default_val, const string &in bounds)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_add_float_slider as *const ()).method(
            context,
            c"ScriptParams",
            c"void AddFloatSlider (const string &in key, float default_val, const string &in bounds)",
            None,
        );
        HostCall::Method(
            crate::scripting::scriptparams::script_params_as_add_int_checkbox as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"void AddIntCheckbox (const string &in key, bool default_val)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_add_float as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void AddFloat (const string &in key, float default_val)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_add_string as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void AddString (const string &in key, const string &in default_val)",
                None,
            );
        HostCall::Method(
            crate::scripting::scriptparams::script_params_as_add_json_from_string as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"void ASAddJSONFromString (const string &in key, const string &in default_val)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_add_json as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void AddJSON (const string &in key, JSON &in default_val)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_get_json as *const ())
            .method(
                context,
                c"ScriptParams",
                c"JSON GetJSON (const string &in key)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::script_params_as_remove as *const ())
            .method(
                context,
                c"ScriptParams",
                c"void Remove (const string &in key)",
                None,
            );
        HostCall::ObjectFirst(
            crate::scripting::scriptparams::anonymous_namespace_script_has_param as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"bool HasParam (const string &in key)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_is_param_int as *const ())
            .method(
                context,
                c"ScriptParams",
                c"bool IsParamInt(const string &in key)",
                None,
            );
        HostCall::Method(crate::scripting::scriptparams::script_params_is_param_float as *const ())
            .method(
                context,
                c"ScriptParams",
                c"bool IsParamFloat(const string &in key)",
                None,
            );
        HostCall::Method(
            crate::scripting::scriptparams::script_params_is_param_string as *const (),
        )
        .method(
            context,
            c"ScriptParams",
            c"bool IsParamString(const string &in key)",
            None,
        );
        HostCall::Method(crate::scripting::scriptparams::script_params_is_param_json as *const ())
            .method(
                context,
                c"ScriptParams",
                c"bool IsParamJSON(const string &in key)",
                None,
            );
        ffi::as_context_docs_close_brace(context);
    }
}

// ScriptParams::GetStringVal
pub(crate) unsafe extern "C" fn script_params_get_string_val(this: Ptr, val: Ptr) -> Ptr {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            ffi::script_param_get_string(ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND))
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Error"),
                    view::characters(tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(dst, c_text(c"No parameter \x22"), val);
                            }),
                            c_text(c"\x22 of correct type."),
                        );
                    }))
                    .first,
                );
            }
            ffi::global_null_str()
        }
    }
}

// ScriptParams::HasParam
pub(crate) unsafe extern "C" fn script_params_has_param(this: Ptr, val: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        }
    }
}

// ScriptParams::IsParamString
pub(crate) unsafe extern "C" fn script_params_is_param_string(this: Ptr, val: Ptr) -> bool {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
        });
        !{
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            ) || !(ffi::script_param_is_string(
                ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND),
            ))
        }
    }
}

// ScriptParams::IsParamFloat
pub(crate) unsafe extern "C" fn script_params_is_param_float(this: Ptr, val: Ptr) -> bool {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
        });
        !{
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            ) || !(ffi::script_param_is_float(
                ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND),
            ))
        }
    }
}

// ScriptParams::IsParamInt
pub(crate) unsafe extern "C" fn script_params_is_param_int(this: Ptr, val: Ptr) -> bool {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
        });
        !{
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            ) || !(ffi::script_param_is_int(ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND)))
        }
    }
}

// ScriptParams::IsParamJSON
pub(crate) unsafe extern "C" fn script_params_is_param_json(this: Ptr, val: Ptr) -> bool {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), val);
        });
        !{
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            ) || !(ffi::script_param_is_json(
                ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND),
            ))
        }
    }
}

// ScriptParams::ASGetFloat
pub(crate) unsafe extern "C" fn script_params_as_get_float(this: Ptr, key_value: Ptr) -> f32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        });
        let mut ret_val: f32 = -1.0f32;
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            let sp: Ptr = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND);
            ret_val = ffi::script_param_get_float(sp);
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Error"),
                    view::characters(tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(dst, c_text(c"No parameter \x22"), key_value);
                            }),
                            c_text(c"\x22 of correct type."),
                        );
                    }))
                    .first,
                );
            }
        }
        ret_val
    }
}

// ScriptParams::ASGetInt
pub(crate) unsafe extern "C" fn script_params_as_get_int(this: Ptr, key_value: Ptr) -> i32 {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        });
        let mut ret_val: i32 = 1i32.wrapping_neg();
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            let sp: Ptr = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND);
            ret_val = ffi::script_param_get_int(sp);
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Error"),
                    view::characters(tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(dst, c_text(c"No parameter \x22"), key_value);
                            }),
                            c_text(c"\x22 of correct type."),
                        );
                    }))
                    .first,
                );
            }
        }
        ret_val
    }
}

// ScriptParams::ASRemove
pub(crate) unsafe extern "C" fn script_params_as_remove(this: Ptr, key_value: Ptr) {
    unsafe {
        ffi::map_erase(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
    }
}

// ScriptParams::SetObjectID
pub(crate) unsafe extern "C" fn script_params_set_object_id(this: Ptr, id: u32) {
    unsafe {
        *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>() = id;
    }
}

// ScriptParams::GetObjectID
pub(crate) unsafe extern "C" fn script_params_get_object_id(this: Ptr) -> u32 {
    unsafe { *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>() }
}

// ScriptParams::RenameParameterKey
pub(crate) unsafe extern "C" fn script_params_rename_parameter_key(
    this: Ptr,
    curr_name: Ptr,
    next_name: Ptr,
) -> bool {
    unsafe {
        if ffi::script_params_has_param(this, curr_name) {
            let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            let sp = sp_storage.create(|dst| {
                ffi::init_script_param(
                    dst,
                    ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), curr_name),
                );
            });
            ffi::map_erase(this.add(SCRIPT_PARAMS_PARAMETER_MAP), curr_name);
            ffi::script_param_assign(
                ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), next_name),
                sp,
            );
            return true;
        }
        false
    }
}

// ScriptParams::ASSetFloat
pub(crate) unsafe extern "C" fn script_params_as_set_float(this: Ptr, key_value: Ptr, num: f32) {
    unsafe {
        ffi::script_param_set_float(
            ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            num,
        );
        if ffi::online_is_active(ffi::online_instance()) {
            ffi::online_send_int_float_script_param(
                ffi::online_instance(),
                *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>(),
                key_value,
                ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            );
        }
    }
}

// ScriptParams::ASSetInt
pub(crate) unsafe extern "C" fn script_params_as_set_int(this: Ptr, key_value: Ptr, num: i32) {
    unsafe {
        ffi::script_param_set_int(
            ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            num,
        );
        if ffi::online_is_active(ffi::online_instance()) {
            ffi::online_send_int_float_script_param(
                ffi::online_instance(),
                *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>(),
                key_value,
                ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            );
        }
    }
}

// ScriptParams::ASAddInt
pub(crate) unsafe extern "C" fn script_params_as_add_int(
    this: Ptr,
    key_value: Ptr,
    default_val: i32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            return;
        }
        let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_param_2(dst);
        });
        ffi::script_param_set_int(sp, default_val);
        {
            let tmp_3 = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_pair)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(SCRIPT_PARAMS_PARAMETER_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_pair(dst, key_value, sp);
                    }),
                );
            });
        }
    }
}

// ScriptParams::ASAddIntSlider
pub(crate) unsafe extern "C" fn script_params_as_add_int_slider(
    this: Ptr,
    key_value: Ptr,
    default_val: i32,
    details: Ptr,
) {
    unsafe {
        ffi::script_params_as_add_int(this, key_value, default_val);
        let sp: Ptr = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::editor_set_display_slider(ffi::script_param_editor(sp), details);
    }
}

// ScriptParams::ASAddFloatSlider
pub(crate) unsafe extern "C" fn script_params_as_add_float_slider(
    this: Ptr,
    key_value: Ptr,
    default_val: f32,
    details: Ptr,
) {
    unsafe {
        ffi::script_params_as_add_float(this, key_value, default_val);
        let sp: Ptr = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::editor_set_display_slider(ffi::script_param_editor(sp), details);
    }
}

// ScriptParams::ASAddIntCheckbox
pub(crate) unsafe extern "C" fn script_params_as_add_int_checkbox(
    this: Ptr,
    key_value: Ptr,
    default_val: bool,
) {
    unsafe {
        ffi::script_params_as_add_int(this, key_value, default_val as i32);
        let sp: Ptr = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::editor_set_checkbox(ffi::script_param_editor(sp));
    }
}

// ScriptParams::ASAddFloat
pub(crate) unsafe extern "C" fn script_params_as_add_float(
    this: Ptr,
    key_value: Ptr,
    default_val: f32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            return;
        }
        let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_param_2(dst);
        });
        ffi::script_param_set_float(sp, default_val);
        {
            let tmp_3 = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_pair)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(SCRIPT_PARAMS_PARAMETER_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_pair(dst, key_value, sp);
                    }),
                );
            });
        }
    }
}

// ScriptParams::ASAddString
pub(crate) unsafe extern "C" fn script_params_as_add_string(
    this: Ptr,
    key_value: Ptr,
    default_val: Ptr,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            return;
        }
        let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_param_2(dst);
        });
        ffi::script_param_set_string(sp, default_val);
        {
            let tmp_3 = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_pair)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(SCRIPT_PARAMS_PARAMETER_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_pair(dst, key_value, sp);
                    }),
                );
            });
        }
    }
}

// ScriptParams::InsertScriptParam
pub(crate) unsafe extern "C" fn script_params_insert_script_param(
    this: Ptr,
    key_value: Ptr,
    sp: Ptr,
) {
    unsafe {
        let map = this.add(SCRIPT_PARAMS_PARAMETER_MAP);
        if let Some(entry) = view::tree::lookup::Key::Text.pair(map, key_value) {
            // A remote edit of an existing field keeps the local widget.
            script_param_update_values_from_socket(entry.add(PAIR_SECOND), sp);
        } else {
            owned::assign(owned::index(map, key_value), sp);
        }
    }
}

// ScriptParams::InsertNewScriptParam
pub(crate) unsafe extern "C" fn script_params_insert_new_script_param(
    this: Ptr,
    key_value: Ptr,
    param: Ptr,
) {
    unsafe {
        ffi::script_param_assign(
            ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            param,
        );
        if ffi::online_is_active(ffi::online_instance()) {
            ffi::online_send_string_script_param(
                ffi::online_instance(),
                *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>(),
                key_value,
                ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            );
        }
    }
}

// ScriptParams::ASAddJSONFromString
pub(crate) unsafe extern "C" fn script_params_as_add_json_from_string(
    this: Ptr,
    key_value: Ptr,
    default_val: Ptr,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            return;
        }
        let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_param_2(dst);
        });
        ffi::script_param_set_json_from_string(sp, default_val);
        {
            let tmp_3 = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_pair)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(SCRIPT_PARAMS_PARAMETER_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_pair(dst, key_value, sp);
                    }),
                );
            });
        }
    }
}

// ScriptParams::ASAddJSON
pub(crate) unsafe extern "C" fn script_params_as_add_json(this: Ptr, key_value: Ptr, details: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            return;
        }
        let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_param_2(dst);
        });
        ffi::script_param_set_json(sp, details);
        {
            let tmp_3 = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_pair)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(SCRIPT_PARAMS_PARAMETER_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_pair(dst, key_value, sp);
                    }),
                );
            });
        }
    }
}

// ScriptParams::ASGetJSON
pub(crate) unsafe extern "C" fn script_params_as_get_json(
    output: Ptr,
    this: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        });
        let ret_val_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_simple_json_wrapper)));
        let ret_val = ret_val_storage.create(|dst| {
            ffi::init_simple_json_wrapper(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(SCRIPT_PARAMS_PARAMETER_MAP));
                }),
            )
        } {
            let sp: Ptr = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND);
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_simple_json_wrapper)));
                ffi::simple_json_wrapper_assign(
                    ret_val,
                    tmp_2.create(|dst| {
                        ffi::script_param_get_json(dst, sp);
                    }),
                );
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Error"),
                    view::characters(tmp_4.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add(dst, c_text(c"No parameter \x22"), key_value);
                            }),
                            c_text(c"\x22 of correct type."),
                        );
                    }))
                    .first,
                );
            }
        }
        ffi::init_simple_json_wrapper_2(output, ret_val);
        output
    }
}

// ScriptParams::GetParameterMap
pub(crate) unsafe extern "C" fn script_params_get_parameter_map(this: Ptr) -> Ptr {
    unsafe { this.add(SCRIPT_PARAMS_PARAMETER_MAP) }
}

// ScriptParams::SetParameterMap
pub(crate) unsafe extern "C" fn script_params_set_parameter_map(this: Ptr, spm: Ptr) {
    unsafe {
        ffi::map_assign(this.add(SCRIPT_PARAMS_PARAMETER_MAP), spm);
    }
}

// ScriptParams::ASSetString
pub(crate) unsafe extern "C" fn script_params_as_set_string(this: Ptr, key_value: Ptr, val: Ptr) {
    unsafe {
        ffi::script_param_set_string(
            ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            val,
        );
        if ffi::online_is_active(ffi::online_instance()) {
            ffi::online_send_string_script_param(
                ffi::online_instance(),
                *this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>(),
                key_value,
                ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            );
        }
    }
}

// operator<<

// ReadScriptParametersFromXML
pub(crate) unsafe extern "C" fn read_script_parameters_from_xml(spm: Ptr, params: Ptr) {
    unsafe {
        if params.is_null() {
            {
                crate::logging::Line::new(FATAL, b"__", b"scriptparams.cpp", 337)
                    .bytes(b"Failed assert \x22params\x22")
                    .newline();
            }
        }
        let mut param: Ptr = ffi::ti_xml_node_first_child_element(params, c_text(c"parameter"));
        while !param.is_null() {
            let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let name = name_storage.create(|dst| {
                ffi::init_basic_string(dst, ffi::ti_xml_element_attribute(param, c_text(c"name")));
            });
            let type_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_str = type_str_storage.create(|dst| {
                ffi::init_basic_string(dst, ffi::ti_xml_element_attribute(param, c_text(c"type")));
            });
            let sp_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            let sp = sp_storage.create(|dst| {
                ffi::init_script_param_2(dst);
            });
            if ffi::std_equal_2(type_str, c_text(c"int")) {
                let mut val: i32 = 0i32;
                ffi::ti_xml_element_query_int_attribute(
                    param,
                    c_text(c"val"),
                    (&raw mut val).cast::<u8>(),
                );
                ffi::script_param_set_int(sp, val);
            } else {
                if ffi::std_equal_2(type_str, c_text(c"float")) {
                    let mut val_2: f32 = 0.0f32;
                    ffi::ti_xml_element_query_float_attribute(
                        param,
                        c_text(c"val"),
                        (&raw mut val_2).cast::<u8>(),
                    );
                    ffi::script_param_set_float(sp, val_2);
                } else {
                    if ffi::std_equal_2(type_str, c_text(c"string")) {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_param_set_string(
                                sp,
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        ffi::ti_xml_element_attribute(param, c_text(c"val")),
                                    );
                                }),
                            );
                        }
                    } else {
                        if ffi::std_equal_2(type_str, c_text(c"json")) {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_json_from_string(
                                    sp,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::ti_xml_element_attribute(param, c_text(c"val")),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
            }
            ffi::script_param_assign(ffi::map_at(spm, name), sp);
            param = ffi::ti_xml_node_next_sibling_element(param);
        }
    }
}

// WriteScriptParamsToXML
pub(crate) unsafe extern "C" fn write_script_params_to_xml(pm: Ptr, params: Ptr) {
    unsafe {
        {
            let range1: Ptr = pm;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let iter: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let param: Ptr = ffi::new_ti_xml_element(c_text(c"parameter"));
                        ffi::ti_xml_element_set_attribute(
                            param,
                            c_text(c"name"),
                            view::characters(iter.add(PAIR_FIRST)).first,
                        );
                        let sp: Ptr = iter.add(PAIR_SECOND);
                        ffi::script_param_write_to_xml(sp, param);
                        ffi::ti_xml_node_link_end_child(params, param);
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
    }
}

// ReadScriptParametersFromRAM
pub(crate) unsafe extern "C" fn read_script_parameters_from_ram(spm: Ptr, data: Ptr) {
    unsafe {
        let mut index: i32 = 0i32;
        let mut num_params: i32 = 0i32;
        ffi::memread(
            (&raw mut num_params).cast::<u8>(),
            4u64,
            1i32 as u64,
            data,
            (&raw mut index).cast::<u8>(),
        );
        {
            let mut i: i32 = 0i32;
            while i < num_params {
                {
                    let name_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let name = name_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    {
                        let mut str_len: i32 = 0i32;
                        ffi::memread(
                            (&raw mut str_len).cast::<u8>(),
                            4u64,
                            1i32 as u64,
                            data,
                            (&raw mut index).cast::<u8>(),
                        );
                        ffi::basic_string_resize(name, str_len as u64);
                        ffi::memread(
                            view::characters(name).get(0i32 as u64),
                            1u64,
                            str_len as u64,
                            data,
                            (&raw mut index).cast::<u8>(),
                        );
                    }
                    let sp_storage =
                        std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
                    let sp = sp_storage.create(|dst| {
                        ffi::init_script_param_2(dst);
                    });
                    ffi::script_param_read_from_ram(sp, data, (&raw mut index).cast::<u8>());
                    ffi::script_param_assign(ffi::map_at(spm, name), sp);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// WriteScriptParamsToRAM
pub(crate) unsafe extern "C" fn write_script_params_to_ram(spm: Ptr, data: Ptr) {
    unsafe {
        let mut num_params: i32 = ffi::map_size(spm) as i32;
        ffi::memwrite((&raw mut num_params).cast::<u8>(), 4u64, 1i32 as u64, data);
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_begin(dst, spm);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, spm);
                }),
            )
        } {
            {
                {
                    let str_value: Ptr = ffi::rb_tree_const_iterator_get(iter).add(PAIR_FIRST);
                    let mut str_len: i32 = view::characters(str_value).len() as i32;
                    ffi::memwrite((&raw mut str_len).cast::<u8>(), 4u64, 1i32 as u64, data);
                    ffi::memwrite(
                        view::characters(str_value).get(0i32 as u64),
                        1u64,
                        str_len as u64,
                        data,
                    );
                }
                let sp: Ptr = ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND);
                ffi::script_param_write_to_ram(sp, data);
            }
            ffi::rb_tree_const_iterator_next(iter);
        }
    }
}

// ScriptParam::GetString
pub(crate) unsafe extern "C" fn script_param_get_string(this: Ptr) -> Ptr {
    unsafe {
        if ((*this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32) != (STRING as i32))
            && ((*this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32) != (JSON as i32))
        {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Calling GetString() on parameter of invalid type."),
            );
        }
        this.add(SCRIPT_PARAM_STR_VAL)
    }
}

// ScriptParam::GetFloat
pub(crate) unsafe extern "C" fn script_param_get_float(this: Ptr) -> f32 {
    unsafe {
        {
            match *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32 {
                key if key == (FLOAT as i32) => *this.add(80).add(F_VAL).cast::<f32>(),
                key if key == (INT as i32) => *this.add(80).add(I_VAL).cast::<i32>() as f32,
                key if key == (STRING as i32) => {
                    ffi::atof(view::characters(this.add(SCRIPT_PARAM_STR_VAL)).first) as f32
                }
                _ => {
                    ffi::display_error(
                        c_text(c"Error"),
                        c_text(c"Calling GetFloat() on parameter of invalid type."),
                    );
                    -1.0f32
                }
            }
        }
    }
}

// ScriptParam::GetInt
pub(crate) unsafe extern "C" fn script_param_get_int(this: Ptr) -> i32 {
    unsafe {
        {
            match *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32 {
                key if key == (FLOAT as i32) => *this.add(80).add(F_VAL).cast::<f32>() as i32,
                key if key == (INT as i32) => *this.add(80).add(I_VAL).cast::<i32>(),
                key if key == (STRING as i32) => {
                    if ffi::std_equal_2(this.add(SCRIPT_PARAM_STR_VAL), c_text(c"true")) {
                        return 1i32;
                    } else {
                        if ffi::std_equal_2(this.add(SCRIPT_PARAM_STR_VAL), c_text(c"false")) {
                            return 0i32;
                        }
                    }
                    ffi::atoi(view::characters(this.add(SCRIPT_PARAM_STR_VAL)).first)
                }
                _ => {
                    ffi::display_error(
                        c_text(c"Error"),
                        c_text(c"Calling GetInt() on parameter of invalid type."),
                    );
                    1i32.wrapping_neg()
                }
            }
        }
    }
}

// ScriptParam::SetInt
pub(crate) unsafe extern "C" fn script_param_set_int(this: Ptr, val: i32) {
    unsafe {
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = INT;
        *this.add(80).add(I_VAL).cast::<i32>() = val;
        ffi::editor_set_text_field(this.add(SCRIPT_PARAM_EDITOR));
    }
}

// ScriptParam::SetFloat
pub(crate) unsafe extern "C" fn script_param_set_float(this: Ptr, val: f32) {
    unsafe {
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = FLOAT;
        *this.add(80).add(F_VAL).cast::<f32>() = val;
        ffi::editor_set_text_field(this.add(SCRIPT_PARAM_EDITOR));
    }
}

// ScriptParam::SetString
pub(crate) unsafe extern "C" fn script_param_set_string(this: Ptr, val: Ptr) {
    unsafe {
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = STRING;
        ffi::basic_string_assign(this.add(SCRIPT_PARAM_STR_VAL), val);
        ffi::editor_set_text_field(this.add(SCRIPT_PARAM_EDITOR));
    }
}

// ScriptParam::SetJSONFromString
pub(crate) unsafe extern "C" fn script_param_set_json_from_string(this: Ptr, val: Ptr) {
    unsafe {
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = JSON;
        ffi::basic_string_assign(this.add(SCRIPT_PARAM_STR_VAL), val);
        ffi::editor_set_custom_window_launcher(this.add(SCRIPT_PARAM_EDITOR));
    }
}

// ScriptParam::SetJSON
pub(crate) unsafe extern "C" fn script_param_set_json(this: Ptr, json_val: Ptr) {
    unsafe {
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = JSON;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                this.add(SCRIPT_PARAM_STR_VAL),
                tmp.create(|dst| {
                    ffi::simple_json_wrapper_write_string(dst, json_val, false);
                }),
            );
        }
        ffi::editor_set_custom_window_launcher(this.add(SCRIPT_PARAM_EDITOR));
    }
}

// ScriptParam::GetJSON
pub(crate) unsafe extern "C" fn script_param_get_json(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (*this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32) != (JSON as i32) {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Calling GetJSON() on parameter of invalid type."),
            );
        }
        let json_val_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_simple_json_wrapper)));
        let json_val = json_val_storage.create(|dst| {
            ffi::init_simple_json_wrapper(dst);
        });
        if ffi::simple_json_wrapper_parse_string(json_val, this.add(SCRIPT_PARAM_STR_VAL)) {
            ffi::init_simple_json_wrapper_2(output, json_val);
            output
        } else {
            ffi::display_error(c_text(c"Error"), c_text(c"Cannot parse JSON value."));
            ffi::init_simple_json_wrapper_2(output, json_val);
            output
        }
    }
}

// ScriptParam::WriteToXML
pub(crate) unsafe extern "C" fn script_param_write_to_xml(this: Ptr, param: Ptr) {
    unsafe {
        {
            match *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32 {
                key if key == (INT as i32) => {
                    ffi::ti_xml_element_set_attribute(param, c_text(c"type"), c_text(c"int"));
                    ffi::ti_xml_element_set_attribute_2(
                        param,
                        c_text(c"val"),
                        *this.add(80).add(I_VAL).cast::<i32>(),
                    );
                }
                key if key == (FLOAT as i32) => {
                    ffi::ti_xml_element_set_attribute(param, c_text(c"type"), c_text(c"float"));
                    ffi::ti_xml_element_set_double_attribute(
                        param,
                        c_text(c"val"),
                        *this.add(80).add(F_VAL).cast::<f32>() as f64,
                    );
                }
                key if key == (STRING as i32) => {
                    ffi::ti_xml_element_set_attribute(param, c_text(c"type"), c_text(c"string"));
                    ffi::ti_xml_element_set_attribute(
                        param,
                        c_text(c"val"),
                        view::characters(this.add(SCRIPT_PARAM_STR_VAL)).first,
                    );
                }
                key if key == (JSON as i32) => {
                    ffi::ti_xml_element_set_attribute(param, c_text(c"type"), c_text(c"json"));
                    ffi::ti_xml_element_set_attribute(
                        param,
                        c_text(c"val"),
                        view::characters(this.add(SCRIPT_PARAM_STR_VAL)).first,
                    );
                }
                key if key == (OTHER as i32) => {
                    crate::logging::Line::new(WARNING, b"__", b"scriptparams.cpp", 509)
                        .bytes(b"Got unhandled type OTHER")
                        .newline();
                }
                _ => {}
            }
        }
    }
}

// ScriptParam::ReadFromRAM
pub(crate) unsafe extern "C" fn script_param_read_from_ram(this: Ptr, data: Ptr, index: Ptr) {
    unsafe {
        ffi::memread(this.add(SCRIPT_PARAM_TYPE), 4u64, 1i32 as u64, data, index);
        {
            match *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32 {
                key if key == (INT as i32) => {
                    ffi::memread(this.add(80).add(I_VAL), 4u64, 1i32 as u64, data, index);
                }
                key if key == (FLOAT as i32) => {
                    ffi::memread(this.add(80).add(F_VAL), 4u64, 1i32 as u64, data, index);
                }
                key if key == (STRING as i32) || key == (JSON as i32) => {
                    let mut str_len: i32 = 0i32;
                    ffi::memread(
                        (&raw mut str_len).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        data,
                        index,
                    );
                    ffi::basic_string_resize(this.add(SCRIPT_PARAM_STR_VAL), str_len as u64);
                    ffi::memread(
                        view::characters(this.add(SCRIPT_PARAM_STR_VAL)).get(0i32 as u64),
                        1u64,
                        str_len as u64,
                        data,
                        index,
                    );
                }
                key if key == (OTHER as i32) => {
                    crate::logging::Line::new(WARNING, b"__", b"scriptparams.cpp", 531)
                        .bytes(b"Got unhandled type OTHER")
                        .newline();
                }
                _ => {}
            }
        }
        ffi::editor_read_from_ram(this.add(SCRIPT_PARAM_EDITOR), data, index);
    }
}

// ScriptParam::WriteToRAM
pub(crate) unsafe extern "C" fn script_param_write_to_ram(this: Ptr, data: Ptr) {
    unsafe {
        let mut int_type: i32 = *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32;
        ffi::memwrite((&raw mut int_type).cast::<u8>(), 4u64, 1i32 as u64, data);
        {
            match int_type {
                key if key == (INT as i32) => {
                    ffi::memwrite(this.add(80).add(I_VAL), 4u64, 1i32 as u64, data);
                }
                key if key == (FLOAT as i32) => {
                    ffi::memwrite(this.add(80).add(F_VAL), 4u64, 1i32 as u64, data);
                }
                key if key == (STRING as i32) || key == (JSON as i32) => {
                    let mut str_len: i32 =
                        view::characters(this.add(SCRIPT_PARAM_STR_VAL)).len() as i32;
                    ffi::memwrite((&raw mut str_len).cast::<u8>(), 4u64, 1i32 as u64, data);
                    ffi::memwrite(
                        view::characters(this.add(SCRIPT_PARAM_STR_VAL)).get(0i32 as u64),
                        1u64,
                        str_len as u64,
                        data,
                    );
                }
                _ => {}
            }
        }
        ffi::editor_write_to_ram(this.add(SCRIPT_PARAM_EDITOR), data);
    }
}

// ScriptParam::AsString
pub(crate) unsafe extern "C" fn script_param_as_string(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        {
            match *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32 {
                key if key == (INT as i32) => {
                    ffi::basic_ostream_append_2(oss, *this.add(80).add(I_VAL).cast::<i32>());
                }
                key if key == (FLOAT as i32) => {
                    ffi::basic_ostream_append(oss, *this.add(80).add(F_VAL).cast::<f32>());
                }
                key if key == (STRING as i32) => {
                    ffi::std_append(
                        ffi::std_append_2(
                            ffi::std_append(oss, c_text(c"\x22")),
                            this.add(SCRIPT_PARAM_STR_VAL),
                        ),
                        c_text(c"\x22"),
                    );
                }
                key if key == (JSON as i32) => {
                    ffi::std_append_2(oss, this.add(SCRIPT_PARAM_STR_VAL));
                }
                key if key == (OTHER as i32) => {
                    crate::logging::Line::new(WARNING, b"__", b"scriptparams.cpp", 573)
                        .bytes(b"Got unhandled type OTHER")
                        .newline();
                }
                _ => {}
            }
        }
        ffi::basic_ostringstream_str(output, oss);
        output
    }
}

// ScriptParam::GetStringForSocket
pub(crate) unsafe extern "C" fn script_param_get_string_for_socket(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_3(output, this.add(SCRIPT_PARAM_STR_VAL));
        output
    }
}

// ScriptParam::UpdateValuesFromSocket
pub(crate) unsafe extern "C" fn script_param_update_values_from_socket(this: Ptr, data: Ptr) {
    unsafe {
        *this.add(80).add(F_VAL).cast::<f32>() = *data.add(80).add(F_VAL).cast::<f32>();
        ffi::basic_string_assign(
            this.add(SCRIPT_PARAM_STR_VAL),
            data.add(SCRIPT_PARAM_STR_VAL),
        );
        *this.add(SCRIPT_PARAM_TYPE).cast::<u32>() = *data.add(SCRIPT_PARAM_TYPE).cast::<u32>();
    }
}

// Complete and base constructors have the same layout for this plain value.

// ScriptParam::operator==
pub(crate) unsafe extern "C" fn script_param_equal(this: Ptr, other: Ptr) -> bool {
    unsafe {
        (((((*this.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32)
            == (*other.add(SCRIPT_PARAM_TYPE).cast::<u32>() as i32))
            && (*this.add(80).add(I_VAL).cast::<i32>()
                == *other.add(80).add(I_VAL).cast::<i32>()))
            && (*this.add(80).add(F_VAL).cast::<f32>() == *other.add(80).add(F_VAL).cast::<f32>()))
            && ffi::std_equal_3(
                this.add(SCRIPT_PARAM_STR_VAL),
                other.add(SCRIPT_PARAM_STR_VAL),
            ))
            && ffi::editor_equal(
                this.add(SCRIPT_PARAM_EDITOR),
                other.add(SCRIPT_PARAM_EDITOR),
            )
    }
}

// ScriptParam::operator!=

// ScriptParamParts::Editor::SetTextField
pub(crate) unsafe extern "C" fn editor_set_text_field(this: Ptr) {
    unsafe {
        *this.add(EDITOR_TYPE).cast::<u32>() = TEXTFIELD;
    }
}

// ScriptParamParts::Editor::SetDisplaySlider
pub(crate) unsafe extern "C" fn editor_set_display_slider(this: Ptr, details: Ptr) {
    unsafe {
        *this.add(EDITOR_TYPE).cast::<u32>() = DISPLAY_SLIDER;
        ffi::basic_string_assign(this.add(EDITOR_DETAILS), details);
    }
}

// ScriptParamParts::Editor::SetColorPicker
pub(crate) unsafe extern "C" fn editor_set_color_picker(this: Ptr) {
    unsafe {
        *this.add(EDITOR_TYPE).cast::<u32>() = COLOR_PICKER;
    }
}

// ScriptParamParts::Editor::SetCheckbox
pub(crate) unsafe extern "C" fn editor_set_checkbox(this: Ptr) {
    unsafe {
        *this.add(EDITOR_TYPE).cast::<u32>() = CHECKBOX;
    }
}

// ScriptParamParts::Editor::SetDetails
pub(crate) unsafe extern "C" fn editor_set_details(this: Ptr, details: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(EDITOR_DETAILS), details);
    }
}

// ScriptParamParts::Editor::SetCustomWindowLauncher
pub(crate) unsafe extern "C" fn editor_set_custom_window_launcher(this: Ptr) {
    unsafe {
        *this.add(EDITOR_TYPE).cast::<u32>() = CUSTOM_WINDOW_LAUNCHER;
    }
}

// ScriptParamParts::Editor::type
pub(crate) unsafe extern "C" fn editor_type(this: Ptr) -> u32 {
    unsafe { *this.add(EDITOR_TYPE).cast::<u32>() }
}

// ScriptParamParts::Editor::operator==
pub(crate) unsafe extern "C" fn editor_equal(this: Ptr, other: Ptr) -> bool {
    unsafe {
        ((*this.add(EDITOR_TYPE).cast::<u32>() as i32)
            == (*other.add(EDITOR_TYPE).cast::<u32>() as i32))
            && ffi::std_equal_3(this.add(EDITOR_DETAILS), other.add(EDITOR_DETAILS))
    }
}

// ScriptParamParts::Editor::operator!=

// ScriptParamParts::Editor::WriteToRAM
pub(crate) unsafe extern "C" fn editor_write_to_ram(this: Ptr, data: Ptr) {
    unsafe {
        let mut int_type: i32 = *this.add(EDITOR_TYPE).cast::<u32>() as i32;
        ffi::memwrite((&raw mut int_type).cast::<u8>(), 4u64, 1i32 as u64, data);
        let mut str_len: i32 = view::characters(this.add(EDITOR_DETAILS)).len() as i32;
        ffi::memwrite((&raw mut str_len).cast::<u8>(), 4u64, 1i32 as u64, data);
        ffi::memwrite(
            view::characters(this.add(EDITOR_DETAILS)).get(0i32 as u64),
            1u64,
            str_len as u64,
            data,
        );
    }
}

// ScriptParamParts::Editor::ReadFromRAM
pub(crate) unsafe extern "C" fn editor_read_from_ram(this: Ptr, data: Ptr, index: Ptr) {
    unsafe {
        ffi::memread(this.add(EDITOR_TYPE), 4u64, 1i32 as u64, data, index);
        let mut str_len: i32 = 0i32;
        ffi::memread(
            (&raw mut str_len).cast::<u8>(),
            4u64,
            1i32 as u64,
            data,
            index,
        );
        ffi::basic_string_resize(this.add(EDITOR_DETAILS), str_len as u64);
        ffi::memread(
            view::characters(this.add(EDITOR_DETAILS)).get(0i32 as u64),
            1u64,
            str_len as u64,
            data,
            index,
        );
    }
}

// testScriptParamsEqual
pub(crate) unsafe extern "C" fn test_script_params_equal(spm_a: Ptr, spm_b: Ptr) -> bool {
    unsafe {
        // proceed to compare maps here
        if ffi::map_size(spm_a) != ffi::map_size(spm_b) {
            return false;
        }
        let i_storage = std::pin::pin!(Storage::<8>::new(None));
        let i = i_storage.create(|dst| {
            ffi::init_rb_tree_const_iterator(dst);
        });
        let j_storage = std::pin::pin!(Storage::<8>::new(None));
        let j = j_storage.create(|dst| {
            ffi::init_rb_tree_const_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                {
                    ffi::rb_tree_const_iterator_assign(
                        i,
                        tmp.create(|dst| {
                            ffi::map_begin(dst, spm_a);
                        }),
                    );
                    ffi::rb_tree_const_iterator_assign(
                        j,
                        tmp_2.create(|dst| {
                            ffi::map_begin(dst, spm_b);
                        }),
                    )
                };
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    i,
                    tmp_3.create(|dst| {
                        ffi::map_end(dst, spm_a);
                    }),
                )
            } {
                {
                    if ffi::std_different_3(
                        ffi::rb_tree_const_iterator_star(i),
                        ffi::rb_tree_const_iterator_star(j),
                    ) {
                        return false;
                    }
                }
                {
                    ffi::rb_tree_const_iterator_next(i);
                    ffi::rb_tree_const_iterator_next(j)
                };
            }
        }
        true
    }
}

// Preserve the numeric return declared in the scripting interface.
unsafe extern "C" fn assign_script_float(this: Ptr, key: Ptr, value: f32) -> f32 {
    unsafe {
        script_params_as_set_float(this, key, value);
    }
    value
}

// Preserve the numeric return declared in the scripting interface.
unsafe extern "C" fn assign_script_int(this: Ptr, key: Ptr, value: i32) -> i32 {
    unsafe {
        script_params_as_set_int(this, key, value);
    }
    value
}
