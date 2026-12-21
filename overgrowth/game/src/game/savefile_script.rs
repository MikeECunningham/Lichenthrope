//! Game/savefile_script from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: savefile_script.cpp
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
#[path = "bindings/savefile_script.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, view};

const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;

// AS_GetArray
pub(crate) unsafe extern "C" fn as_get_array(save_file: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        // Array type IDs belong to the calling script engine. The last
        // script to attach a save may already have been unloaded.
        let ctx = ffi::as_get_active_context();
        if ctx.is_null() {
            return crate::NULL;
        }
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let source_arr_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let source_arr = source_arr_storage.create(|dst| {
            ffi::saved_level_get_array(dst, save_file, key_value);
        });
        ffi::c_script_array_reserve(array, view::elements::<32>(source_arr).len() as u32);
        let layerit_storage = std::pin::pin!(Storage::<8>::new(None));
        let layerit = layerit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(source_arr).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(layerit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(source_arr).last);
                }))
        } {
            {
                ffi::c_script_array_insert_last(array, view::cursor(layerit));
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, layerit, 0i32);
                });
            }
        }
        array
    }
}

// BeginHonourCampaignSave
pub(crate) unsafe extern "C" fn begin_honour_campaign_save(original: Ptr) {
    unsafe {
        ffi::save_file_assign(ffi::global_honour_campaign_save(), original);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::save_file_set_write_file(
                ffi::global_honour_campaign_save(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
            );
        }
    }
}

// AttachSaveFile
pub(crate) unsafe extern "C" fn attach_save_file(ctx: Ptr, mut save_file: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_lobby_honour_mode(online) && !ffi::online_lobby_waiting(online) {
            save_file = ffi::global_honour_campaign_save();
        }
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"SavedLevel"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::game::savefile::saved_level_set_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"void SetValue(const string &in key, const string &in value)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_get_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"const string& GetValue(const string &in key)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_set_array_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"void SetArrayValue(const string &in key, const int32 index, const string &in value)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_delete_array_value as *const ())
            .method(
                ctx,
                c"SavedLevel",
                c"void DeleteArrayValue(const string &in key, const int32 index)",
                None,
            );
        HostCall::Method(
            crate::game::savefile::saved_level_append_array_value_if_unique as *const (),
        )
        .method(
            ctx,
            c"SavedLevel",
            c"void AppendArrayValueIfUnique(const string &in key, const string &in val)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_append_array_value as *const ())
            .method(
                ctx,
                c"SavedLevel",
                c"void AppendArrayValue(const string &in key, const string &in val)",
                None,
            );
        HostCall::Method(crate::game::savefile::saved_level_get_array_size as *const ()).method(
            ctx,
            c"SavedLevel",
            c"uint32 GetArraySize(const string &in key)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_get_array_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"string GetArrayValue(const string &in key, const int32 index)",
            None,
        );
        HostCall::ObjectFirst(crate::game::savefile_script::as_get_array as *const ()).method(
            ctx,
            c"SavedLevel",
            c"array<string>@ GetArray(const string &in key)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_set_int32_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"void SetInt32Value(const string &in key, const int32 value)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_get_int32_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"int32 GetInt32Value(const string &in key)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_has_int32_value as *const ()).method(
            ctx,
            c"SavedLevel",
            c"bool HasInt32Value(const string &in key)",
            None,
        );
        HostCall::Method(crate::game::savefile::saved_level_set_key as *const ()).method(
            ctx,
            c"SavedLevel",
            c"void SetKey(const string &in modsource_id, const string &in campaign_name, const string &in level_name)",
            None,
        );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"SaveFile"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(crate::game::savefile::save_file_get_saved_level_deprecated as *const ())
            .method(
                ctx,
                c"SaveFile",
                c"SavedLevel& GetSavedLevel(const string &in name)",
                None,
            );
        HostCall::Method(crate::game::savefile::save_file_get_save as *const ()).method(
            ctx,
            c"SaveFile",
            c"SavedLevel& GetSave(const string campaign_id, const string save_category, const string save_name)",
            None,
        );
        HostCall::Method(crate::game::savefile::save_file_save_exist as *const ()).method(
            ctx,
            c"SaveFile",
            c"bool SaveExist(const string modsource_id, const string save_category, const string save_name)",
            None,
        );
        HostCall::Method(crate::game::savefile::save_file_write_in_place as *const ()).method(
            ctx,
            c"SaveFile",
            c"bool WriteInPlace()",
            None,
        );
        HostCall::Method(crate::game::savefile::save_file_queue_write_in_place as *const ())
            .method(ctx, c"SaveFile", c"void QueueWriteInPlace()", None);
        HostCall::Method(crate::game::savefile::save_file_get_loaded_version as *const ()).method(
            ctx,
            c"SaveFile",
            c"uint GetLoadedVersion()",
            None,
        );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_global_property(ctx, c_text(c"SaveFile save_file"), save_file);
    }
}
