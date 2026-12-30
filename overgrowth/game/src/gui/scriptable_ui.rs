//! GUI/scriptable_ui from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scriptable_ui.cpp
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
#[path = "bindings/scriptable_ui.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, c_text, view};

const SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE: usize = 25;
const SCRIPTABLE_UI_AS_CONTEXT: usize = 88;
const SCRIPTABLE_UI_HUD_IMAGES: usize = 8;
const AS_CONTEXT_DBG: usize = 48;
const ENGINE_SAVE_FILE: usize = 256;
const SCRIPTABLE_UI_AS_FUNCS: usize = 48;
const INITIALIZE: usize = 0;
const CAN_GO_BACK: usize = 4;
const DISPOSE: usize = 8;
const DRAW_GUI: usize = 12;
const UPDATE: usize = 16;
const MOD_ACTIVATION_RELOAD: usize = 20;
const RESIZE: usize = 24;
const SCRIPT_RELOADED: usize = 28;
const FINISH_POPUP_CLICK: usize = 36;
const QUEUE_BASIC_POPUP: usize = 32;
const SCRIPTABLE_UI_CURRENT_WINDOW_DIMS: usize = 40;
const SCRIPTABLE_UI_INITIALIZED: usize = 26;
const AS_ARG_TYPE: usize = 0;
const AS_ARG_DATA: usize = 8;
const SCRIPTABLE_UI_NOTIFICATION_CALLBACK: usize = 32;
const SCRIPTABLE_UI_CALLBACK_INSTANCE: usize = 16;
const SCRIPTABLE_UI_TO_DELETE: usize = 24;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const FATAL: u32 = 32u32;
const AS_BOOL: u32 = 7u32;
const LOG_INFO: u32 = 4u32;
const WARNING: u32 = 8u32;

// (anonymous namespace)::AttachScriptableUI
pub(crate) unsafe extern "C" fn anonymous_namespace_attach_scriptable_ui(
    as_context: Ptr,
    sui: Ptr,
) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"ScriptableUI"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(crate::gui::scriptable_ui::scriptable_ui_send_callback as *const ())
            .method(
                as_context,
                c"ScriptableUI",
                c"void SendCallback(const string &in)",
                None,
            );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_global_property(as_context, c_text(c"ScriptableUI this_ui"), sui);
    }
}

// ScriptableUI::Initialize
pub(crate) unsafe extern "C" fn scriptable_ui_initialize(
    this: Ptr,
    script_path: Ptr,
    as_data: Ptr,
    debug_break: bool,
    personal_menu: bool,
) {
    unsafe {
        *this.add(SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE).cast::<bool>() = false;
        if !((*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>()).is_null()
            && (*this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>()).is_null())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"scriptable_ui.cpp", 61)
                    .bytes(b"Failed assert \x22!as_context && !hud_images\x22")
                    .newline();
            }
        }
        // Construct all the components
        *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>() =
            ffi::new_as_context(c_text(c"scriptable_ui"), as_data);
        if debug_break {
            ffi::as_debugger_break(
                (*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>()).add(AS_CONTEXT_DBG),
            );
        }
        *this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>() = ffi::new_hud_images();
        // Attach necessary script functionality
        ffi::attach_text_canvas_texture_to_as_context(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
        );
        ffi::attach_string_convert(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_imui(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_screen_width(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::hud_images_attach_to_context(
            *this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>(),
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
        );
        ffi::attach_level_set(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_level_xml(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_ui_queries(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_token_iterator(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::anonymous_namespace_attach_scriptable_ui(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            this,
        );
        ffi::attach_simple_file(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_locale(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_imgui(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_imgui_modding(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_interlevel_data(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_engine(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_online(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_save_file(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            ffi::engine_instance().add(ENGINE_SAVE_FILE),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(INITIALIZE)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void Initialize()"));
                }),
                true,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(CAN_GO_BACK)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"bool CanGoBack()"));
                }),
                true,
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(DISPOSE).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void Dispose()"));
                    }),
                    true,
                );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(DRAW_GUI).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void DrawGUI()"));
                    }),
                    true,
                );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(UPDATE).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void Update()"));
                    }),
                    true,
                );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(MOD_ACTIVATION_RELOAD)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void ModActivationReload()"));
                }),
                false,
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(RESIZE).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void Resize()"));
                    }),
                    false,
                );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(SCRIPT_RELOADED)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void ScriptReloaded()"));
                }),
                false,
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(FINISH_POPUP_CLICK)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void FinishPopupClick()"));
                }),
                false,
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(QUEUE_BASIC_POPUP)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                tmp_11.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"void QueueBasicPopup(string title, string body)"),
                    );
                }),
                false,
            );
        }
        // Get screen dimensions so we can detect when things change
        *this.add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS).cast::<i32>() = ffi::player_menu_ui_width();
        *this
            .add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS)
            .wrapping_add(4)
            .cast::<i32>() = ffi::player_menu_ui_height();
        if !personal_menu {
            let path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let path = path_storage.zeroed();
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    path,
                    2048i32,
                    c_text(c"%sasscriptable_ui_docs.h"),
                    view::characters(tmp_12.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            }
            ffi::as_context_export_docs(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(), path);
        }
        // Load script and run init function
        *this.add(SCRIPTABLE_UI_INITIALIZED).cast::<bool>() = ffi::as_context_load_script(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            script_path,
        )
            && ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(SCRIPTABLE_UI_AS_FUNCS)
                    .add(INITIALIZE)
                    .cast::<i32>(),
            );
        ffi::mod_loading_register_callback(ffi::mod_loading_instance(), this);
    }
}

// ScriptableUI::CanGoBack
pub(crate) unsafe extern "C" fn scriptable_ui_can_go_back(this: Ptr) -> bool {
    unsafe {
        let ret_storage_2 = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_as_arg(dst);
        });
        let mut retvalue: u8 = 0u8;
        *ret.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
        *ret.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut retvalue).cast::<u8>();
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_context_call_script_function_2(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(CAN_GO_BACK)
                .cast::<i32>(),
            args,
            ret,
        );
        retvalue != 0u8
    }
}

// ScriptableUI::Dispose
pub(crate) unsafe extern "C" fn scriptable_ui_dispose(this: Ptr) {
    unsafe {
        ffi::mod_loading_de_register_callback(ffi::mod_loading_instance(), this);
        if (*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>() != NULL)
            && *this.add(SCRIPTABLE_UI_INITIALIZED).cast::<bool>()
        {
            ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this.add(SCRIPTABLE_UI_AS_FUNCS).add(DISPOSE).cast::<i32>(),
            );
        }
        ffi::delete_as_context(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>());
        ffi::delete_hud_images(*this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>());
        *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>() = NULL;
        *this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>() = NULL;
        *this.add(SCRIPTABLE_UI_INITIALIZED).cast::<bool>() = false;
    }
}

// ScriptableUI::Draw
pub(crate) unsafe extern "C" fn scriptable_ui_draw(this: Ptr) {
    unsafe {
        ffi::as_context_call_script_function(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(DRAW_GUI).cast::<i32>(),
        );
        {
            let _p146 = crate::graphics::frame_timers::gpu_zone(c"hud_images->Draw()");
            ffi::hud_images_draw(*this.add(SCRIPTABLE_UI_HUD_IMAGES).cast::<Ptr>());
        }
    }
}

// ScriptableUI::Update
pub(crate) unsafe extern "C" fn scriptable_ui_update(this: Ptr) {
    unsafe {
        if *this.add(SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE).cast::<bool>() {
            {
                crate::logging::Line::new(LOG_INFO, b"__", b"scriptable_ui.cpp", 153)
                    .bytes(b"ModActivation: ModActivationReload() called")
                    .newline();
            }
            ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(SCRIPTABLE_UI_AS_FUNCS)
                    .add(MOD_ACTIVATION_RELOAD)
                    .cast::<i32>(),
            );
            *this.add(SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE).cast::<bool>() = false;
        }
        // See if the window size has changed
        if (*this.add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS).cast::<i32>()
            != ffi::player_menu_ui_width())
            || (*this
                .add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>()
                != ffi::player_menu_ui_height())
        {
            *this.add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS).cast::<i32>() =
                ffi::player_menu_ui_width();
            *this
                .add(SCRIPTABLE_UI_CURRENT_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>() = ffi::player_menu_ui_height();
            ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this.add(SCRIPTABLE_UI_AS_FUNCS).add(RESIZE).cast::<i32>(),
            );
        }
        ffi::as_context_call_script_function(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            *this.add(SCRIPTABLE_UI_AS_FUNCS).add(UPDATE).cast::<i32>(),
        );
        if ffi::as_context_has_function(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(FINISH_POPUP_CLICK)
                .cast::<i32>(),
        ) {
            ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(SCRIPTABLE_UI_AS_FUNCS)
                    .add(FINISH_POPUP_CLICK)
                    .cast::<i32>(),
            );
        }
    }
}

// ScriptableUI::QueueBasicPopup
pub(crate) unsafe extern "C" fn scriptable_ui_queue_basic_popup(this: Ptr, title: Ptr, body: Ptr) {
    unsafe {
        if ffi::as_context_has_function(
            *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(SCRIPTABLE_UI_AS_FUNCS)
                .add(QUEUE_BASIC_POPUP)
                .cast::<i32>(),
        ) {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_string(args, title);
            ffi::as_arglist_add_string(args, body);
            ffi::as_context_call_script_function_3(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(SCRIPTABLE_UI_AS_FUNCS)
                    .add(QUEUE_BASIC_POPUP)
                    .cast::<i32>(),
                args,
            );
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"scriptable_ui.cpp", 178)
                    .bytes(b"Attempted to send popup to scriptable UI, but ASContext has not specified void QueueBasicPopup(string title, string body)! This is usually included in menu_common.as")
                    .newline();
            }
            {
                crate::logging::Line::new(WARNING, b"__", b"scriptable_ui.cpp", 179)
                    .bytes(b"Failed to queue popup: \x22")
                    .text(title)
                    .bytes(b"\x22 \x22")
                    .text(body)
                    .bytes(b"\x22")
                    .newline();
            }
        }
    }
}

// ScriptableUI::SendCallback
pub(crate) unsafe extern "C" fn scriptable_ui_send_callback(this: Ptr, message: Ptr) {
    unsafe {
        if !(!(*this.add(SCRIPTABLE_UI_NOTIFICATION_CALLBACK).cast::<Ptr>()).is_null()
            && !(*this.add(SCRIPTABLE_UI_CALLBACK_INSTANCE).cast::<Ptr>()).is_null())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"scriptable_ui.cpp", 184)
                    .bytes(b"Failed assert \x22notification_callback_ && callback_instance_\x22")
                    .newline();
            }
        }
        ffi::invoke(
            *this.add(SCRIPTABLE_UI_NOTIFICATION_CALLBACK).cast::<Ptr>(),
            *this.add(SCRIPTABLE_UI_CALLBACK_INSTANCE).cast::<Ptr>(),
            message,
        );
    }
}

// ScriptableUI::Reload
pub(crate) unsafe extern "C" fn scriptable_ui_reload(this: Ptr, force: bool) {
    unsafe {
        if !(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>()).is_null()
            && ffi::as_context_reload(*this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>())
        {
            ffi::as_context_call_script_function(
                *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(SCRIPTABLE_UI_AS_FUNCS)
                    .add(SCRIPT_RELOADED)
                    .cast::<i32>(),
            );
        } else {
            if force {
                ffi::as_context_call_script_function(
                    *this.add(SCRIPTABLE_UI_AS_CONTEXT).cast::<Ptr>(),
                    *this
                        .add(SCRIPTABLE_UI_AS_FUNCS)
                        .add(SCRIPT_RELOADED)
                        .cast::<i32>(),
                );
            }
        }
    }
}

// ScriptableUI::IsDeleteScheduled
pub(crate) unsafe extern "C" fn scriptable_ui_is_delete_scheduled(this: Ptr) -> bool {
    unsafe { *this.add(SCRIPTABLE_UI_TO_DELETE).cast::<bool>() }
}

// ScriptableUI::ModActivationChange
pub(crate) unsafe extern "C" fn scriptable_ui_mod_activation_change(this: Ptr, _mod_value: Ptr) {
    unsafe {
        *this.add(SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE).cast::<bool>() = true;
    }
}

pub(crate) unsafe fn send(callback: Ptr, context: Ptr, message: Ptr) {
    type Callback = unsafe extern "C" fn(Ptr, Ptr);
    unsafe { std::mem::transmute::<Ptr, Callback>(callback)(context, message) }
}

crate::class::derived_class!("12ScriptableUI", crate::internal::modloading::callback_base::INFO;
    scriptable_ui_mod_activation_change,complete,delete);

unsafe fn delete_hud_images(p: Ptr) {
    if !p.is_null() {
        unsafe {
            crate::graphics::hudimage::release_images(p);
            crate::view::allocations::delete_scalar::<24>(p);
        }
    }
}
pub(crate) unsafe fn create(owner: Ptr, callback: Ptr) -> Ptr {
    unsafe {
        let p = crate::view::allocations::new_scalar::<96>();
        p.write_bytes(0, 96);
        p.cast::<*const ()>().write(VIRTUALS);
        p.add(SCRIPTABLE_UI_CALLBACK_INSTANCE)
            .cast::<Ptr>()
            .write(owner);
        p.add(SCRIPTABLE_UI_NOTIFICATION_CALLBACK)
            .cast::<Ptr>()
            .write(callback);
        p
    }
}
unsafe extern "C" fn complete(p: Ptr) {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        scriptable_ui_dispose(p);
        crate::internal::modloading::callback_base::complete(p);
    }
}
pub(crate) unsafe extern "C" fn delete(p: Ptr) {
    if !p.is_null() {
        unsafe {
            complete(p);
            crate::view::allocations::delete_scalar::<96>(p);
        }
    }
}
