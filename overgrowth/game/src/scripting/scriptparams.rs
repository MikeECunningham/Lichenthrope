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
pub(crate) mod export;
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
    unsafe { string_parameter(this, crate::text::bytes(val)) }
}

/// ScriptParams owns a unique-key map. A successful lookup borrows its
/// value up to the next erase or replacement, including during restoration.
#[inline]
unsafe fn parameter(this: Ptr, key: &[u8]) -> Option<Ptr> {
    unsafe {
        let map = this.add(SCRIPT_PARAMS_PARAMETER_MAP);
        let pair = view::tree::lookup::Key::unique_text_pair(map, key)?;
        Some(pair.add(PAIR_SECOND))
    }
}

#[cold]
fn missing_parameter(key: &[u8]) {
    let mut error = b"No parameter \"".to_vec();
    error.extend_from_slice(key);
    error.extend_from_slice(b"\" of correct type.\0");
    unsafe { ffi::display_error(c_text(c"Error"), error.as_mut_ptr()) };
}

/// Read a string only if it exists with the expected type. Keep the node
/// borrowed for the duration of the read, never across a script callback.
pub(crate) unsafe fn read_string<R>(
    this: Ptr,
    key: &[u8],
    read: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    unsafe {
        let value = parameter(this, key)?;
        ffi::script_param_is_string(value)
            .then(|| read(crate::text::bytes(value.add(SCRIPT_PARAM_STR_VAL))))
    }
}

pub(crate) unsafe fn string_parameter(this: Ptr, key: &[u8]) -> Ptr {
    unsafe {
        if let Some(value) = parameter(this, key) {
            ffi::script_param_get_string(value)
        } else {
            missing_parameter(key);
            ffi::global_null_str()
        }
    }
}

/// Borrow only for the lookup. A save distinguishes a missing field from
/// an explicitly stored zero. Neither case should create a map node.
#[inline]
pub(crate) unsafe fn contains(this: Ptr, key: &[u8]) -> bool {
    // SAFETY: the caller holds the live ScriptParams for this read.
    unsafe { parameter(this, key).is_some() }
}

#[inline]
pub(crate) unsafe fn read_int(this: Ptr, key: &[u8]) -> Option<i32> {
    // SAFETY: no callbacks or mutations occur between lookup and conversion.
    unsafe { parameter(this, key).map(|value| ffi::script_param_get_int(value)) }
}

pub(crate) unsafe extern "C" fn script_params_has_param(this: Ptr, val: Ptr) -> bool {
    unsafe { contains(this, crate::text::bytes(val)) }
}

pub(crate) unsafe extern "C" fn script_params_is_param_string(this: Ptr, val: Ptr) -> bool {
    unsafe {
        parameter(this, crate::text::bytes(val)).is_some_and(|p| ffi::script_param_is_string(p))
    }
}

pub(crate) unsafe extern "C" fn script_params_is_param_float(this: Ptr, val: Ptr) -> bool {
    unsafe {
        parameter(this, crate::text::bytes(val)).is_some_and(|p| ffi::script_param_is_float(p))
    }
}

pub(crate) unsafe extern "C" fn script_params_is_param_int(this: Ptr, val: Ptr) -> bool {
    unsafe {
        parameter(this, crate::text::bytes(val)).is_some_and(|p| ffi::script_param_is_int(p))
    }
}

pub(crate) unsafe extern "C" fn script_params_is_param_json(this: Ptr, val: Ptr) -> bool {
    unsafe {
        parameter(this, crate::text::bytes(val)).is_some_and(|p| ffi::script_param_is_json(p))
    }
}

pub(crate) unsafe extern "C" fn script_params_as_get_float(this: Ptr, key_value: Ptr) -> f32 {
    unsafe {
        let key = crate::text::bytes(key_value);
        if let Some(value) = parameter(this, key) {
            ffi::script_param_get_float(value)
        } else {
            missing_parameter(key);
            -1.0
        }
    }
}

pub(crate) unsafe extern "C" fn script_params_as_get_int(this: Ptr, key_value: Ptr) -> i32 {
    unsafe {
        let key = crate::text::bytes(key_value);
        read_int(this, key).unwrap_or_else(|| {
            missing_parameter(key);
            -1
        })
    }
}

// ScriptParams::ASRemove
pub(crate) unsafe extern "C" fn script_params_as_remove(this: Ptr, key_value: Ptr) {
    unsafe {
        export::writing(this);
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
        export::writing(this);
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
        let exporting = export::writing(this);
        let field = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::script_param_set_float(field, num);
        let online = ffi::online_instance();
        if !exporting && ffi::online_is_active(online) {
            ffi::online_send_int_float_script_param(
                online,
                this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>().read(),
                key_value,
                field,
            );
        }
    }
}

// ScriptParams::ASSetInt
pub(crate) unsafe extern "C" fn script_params_as_set_int(this: Ptr, key_value: Ptr, num: i32) {
    unsafe {
        let exporting = export::writing(this);
        let field = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::script_param_set_int(field, num);
        let online = ffi::online_instance();
        if !exporting && ffi::online_is_active(online) {
            ffi::online_send_int_float_script_param(
                online,
                this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>().read(),
                key_value,
                field,
            );
        }
    }
}

/// Initialize defaults directly in their final storage. Existing editor
/// metadata and values are never overwritten by an Add operation.
unsafe fn vacant_parameter(this: Ptr, key: Ptr) -> Option<Ptr> {
    unsafe {
        export::writing(this);
        let map = this.add(SCRIPT_PARAMS_PARAMETER_MAP);
        let (value, inserted) = owned::AT.entry(view::tree::lookup::Key::Text, map, key);
        inserted.then_some(value)
    }
}

// ScriptParams::ASAddInt
pub(crate) unsafe extern "C" fn script_params_as_add_int(
    this: Ptr,
    key_value: Ptr,
    default_val: i32,
) {
    unsafe {
        if let Some(field) = vacant_parameter(this, key_value) {
            ffi::script_param_set_int(field, default_val);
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
        if let Some(field) = vacant_parameter(this, key_value) {
            ffi::script_param_set_float(field, default_val);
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
        if let Some(field) = vacant_parameter(this, key_value) {
            ffi::script_param_set_string(field, default_val);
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
        export::writing(this);
        let map = this.add(SCRIPT_PARAMS_PARAMETER_MAP);
        if let Some(value) = parameter(this, crate::text::bytes(key_value)) {
            // A remote edit of an existing field keeps the local widget.
            script_param_update_values_from_socket(value, sp);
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
        let exporting = export::writing(this);
        ffi::script_param_assign(
            ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value),
            param,
        );
        if !exporting && ffi::online_is_active(ffi::online_instance()) {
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
        if let Some(field) = vacant_parameter(this, key_value) {
            ffi::script_param_set_json_from_string(field, default_val);
        }
    }
}

// ScriptParams::ASAddJSON
pub(crate) unsafe extern "C" fn script_params_as_add_json(this: Ptr, key_value: Ptr, details: Ptr) {
    unsafe {
        if let Some(field) = vacant_parameter(this, key_value) {
            ffi::script_param_set_json(field, details);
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
        let key = crate::text::bytes(key_value);
        if let Some(value) = parameter(this, key) {
            ffi::script_param_get_json(output, value)
        } else {
            missing_parameter(key);
            ffi::init_simple_json_wrapper(output);
            output
        }
    }
}

// ScriptParams::GetParameterMap
pub(crate) unsafe extern "C" fn script_params_get_parameter_map(this: Ptr) -> Ptr {
    unsafe { this.add(SCRIPT_PARAMS_PARAMETER_MAP) }
}

// ScriptParams::SetParameterMap
pub(crate) unsafe extern "C" fn script_params_set_parameter_map(this: Ptr, spm: Ptr) {
    unsafe {
        export::writing(this);
        ffi::map_assign(this.add(SCRIPT_PARAMS_PARAMETER_MAP), spm);
    }
}

// ScriptParams::ASSetString
pub(crate) unsafe extern "C" fn script_params_as_set_string(this: Ptr, key_value: Ptr, val: Ptr) {
    unsafe {
        let exporting = export::writing(this);
        let field = ffi::map_at(this.add(SCRIPT_PARAMS_PARAMETER_MAP), key_value);
        ffi::script_param_set_string(field, val);
        let online = ffi::online_instance();
        if !exporting && ffi::online_is_active(online) {
            ffi::online_send_string_script_param(
                online,
                this.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>().read(),
                key_value,
                field,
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
        view::tree::visit(pm, |pair| {
            let param = ffi::new_ti_xml_element(c_text(c"parameter"));
            ffi::ti_xml_element_set_attribute(
                param,
                c_text(c"name"),
                view::characters(pair.add(PAIR_FIRST)).first,
            );
            ffi::script_param_write_to_xml(pair.add(PAIR_SECOND), param);
            ffi::ti_xml_node_link_end_child(params, param);
        });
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
        let mut count = view::tree::size(spm) as i32;
        ffi::memwrite((&raw mut count).cast(), 4, 1, data);
        view::tree::visit(spm, |pair| {
            let key = view::characters(pair.add(PAIR_FIRST));
            let mut len = key.len() as i32;
            ffi::memwrite((&raw mut len).cast(), 4, 1, data);
            ffi::memwrite(key.first, 1, len as u64, data);
            ffi::script_param_write_to_ram(pair.add(PAIR_SECOND), data);
        });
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
        // Construct the owned return value in place. The parser also
        // populates it on failure, just as it did for the temporary.
        ffi::init_simple_json_wrapper(output);
        if !ffi::simple_json_wrapper_parse_string(output, this.add(SCRIPT_PARAM_STR_VAL)) {
            ffi::display_error(c_text(c"Error"), c_text(c"Cannot parse JSON value."));
        }
        output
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
    unsafe { view::tree::same_by(spm_a, spm_b, |a, b| !ffi::std_different_3(a, b)) }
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
