//! Game/scriptablecampaign from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scriptablecampaign.cpp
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
#[path = "bindings/scriptablecampaign.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};

const SCENE_GRAPH_LEVEL: usize = 40;
const SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID: usize = 0;
const SCRIPTABLE_CAMPAIGN_AS_CONTEXT: usize = 32;
const SCRIPTABLE_CAMPAIGN_AS_FUNCS: usize = 40;
const ENGINE_SAVE_FILE: usize = 256;
const WARNING: u32 = 8;
const AS_CALL_CDECL: u32 = 0;

mod lifecycle;
use crate::{
    calls,
    scripting::angelscript::{arguments, asfuncs},
};
pub use lifecycle::CHECKS;
use lifecycle::{Call, Event, Hooks};
use std::ffi::CStr;

// ASSendLevelMessage
pub(crate) unsafe extern "C" fn as_send_level_message(msg: Ptr) {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            ffi::level_message(*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), msg);
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"campaign.cpp", 50)
                    .bytes(b"Sending message from campaign to level, but there is no scenegraph, going to the void, it was: ")
                    .text(msg)
                    .newline();
            }
        }
    }
}

// ScriptableCampaign::ScriptableCampaign
pub(crate) unsafe fn initialize_scriptable_campaign_scriptable_campaign(this: Ptr) {
    unsafe {
        ffi::init_basic_string(this.add(SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID));
        *this.add(SCRIPTABLE_CAMPAIGN_AS_CONTEXT).cast::<Ptr>() = NULL;
        zero_bytes(this.add(SCRIPTABLE_CAMPAIGN_AS_FUNCS), 36);
    }
}

// ScriptableCampaign::Initialize
pub(crate) unsafe extern "C" fn scriptable_campaign_initialize(
    this: Ptr,
    mut script_path: crate::AssetPath,
    id: Ptr,
) {
    let script_path = (&raw mut script_path).cast::<u8>();
    unsafe {
        ffi::basic_string_assign(this.add(SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID), id);
        let data_storage = std::pin::pin!(Storage::<16>::new(None));
        let data = data_storage.create(|dst| {
            ffi::init_as_data(dst);
        });
        *this.add(SCRIPTABLE_CAMPAIGN_AS_CONTEXT).cast::<Ptr>() =
            ffi::new_as_context(c_text(c"scriptable_campaign"), data);
        lifecycle::initialize(&mut Context {
            owner: this,
            ctx: this
                .add(SCRIPTABLE_CAMPAIGN_AS_CONTEXT)
                .cast::<Ptr>()
                .read(),
            script_path,
        });
    }
}

// A synchronous borrow during initialization. The VM is allowed to call
// back into the campaign, so we retain no Rust reference to the owner.
struct Context {
    owner: Ptr,
    ctx: Ptr,
    script_path: Ptr,
}
impl lifecycle::Setup for Context {
    fn bind(&mut self, declaration: &CStr) {
        unsafe {
            let ctx = self.ctx;
            let function = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function(
                ctx,
                declaration.as_ptr().cast_mut().cast(),
                function.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        as_send_level_message as *const () as Ptr,
                    )
                }),
                AS_CALL_CDECL,
            );
            crate::game::levelset_script::attach_level_set(ctx);
            crate::internal::levelxml_script::attach_level_xml(ctx);
            asfuncs::attach_ui_queries(ctx);
            asfuncs::attach_token_iterator(ctx);
            asfuncs::attach_simple_file(ctx);
            asfuncs::attach_interlevel_data(ctx);
            asfuncs::attach_engine(ctx);
            asfuncs::attach_online(ctx);
            ffi::attach_save_file(ctx, ffi::engine_instance().add(ENGINE_SAVE_FILE));
        }
    }

    fn register(&mut self, declaration: &CStr, required: bool) -> i32 {
        unsafe {
            let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let decl = text.create(|dst| {
                ffi::init_basic_string_2(dst, declaration.as_ptr().cast_mut().cast())
            });
            ffi::as_context_register_expected_function(self.ctx, decl, required)
        }
    }

    fn publish(&mut self, hooks: Hooks) {
        unsafe {
            self.owner
                .add(SCRIPTABLE_CAMPAIGN_AS_FUNCS)
                .cast::<Hooks>()
                .write(hooks);
        }
    }

    fn docs(&mut self, file: &CStr) {
        unsafe {
            let path = std::pin::pin!(Storage::<2048>::new(None));
            let path = path.zeroed();
            let root = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let dir = root.create(|dst| {
                ffi::get_write_path(dst, ffi::global_core_game_mod_id());
            });
            ffi::format_string(
                path,
                2048,
                c_text(c"%s%s"),
                view::characters(dir).first,
                file.as_ptr().cast_mut().cast(),
            );
            ffi::as_context_export_docs(self.ctx, path);
        }
    }

    fn load(&mut self) {
        unsafe {
            ffi::as_context_load_script(self.ctx, self.script_path);
        }
    }
    fn init(&mut self, handle: i32) {
        unsafe {
            calls::as_context_call_script_function(self.ctx, handle);
        }
    }
}

unsafe fn with_args(ctx: Ptr, hook: i32, fill: impl FnOnce(Ptr)) {
    unsafe {
        let storage = std::pin::pin!(Storage::<144>::new(Some(arguments::destroy)));
        let list = storage.create(|dst| arguments::init(dst));
        fill(list);
        calls::as_context_call_script_function_with_args(ctx, hook, list);
    }
}

unsafe fn dispatch(this: Ptr, event: Event) {
    unsafe {
        let slot = this.add(SCRIPTABLE_CAMPAIGN_AS_CONTEXT).cast::<Ptr>();
        let ctx = slot.read();
        if ctx.is_null() {
            return;
        }
        // Copy handles before calling scripts. No object borrow crosses a VM call.
        let hooks = this
            .add(SCRIPTABLE_CAMPAIGN_AS_FUNCS)
            .cast::<Hooks>()
            .read();
        hooks.dispatch(event, |call| match call {
            Call::Run(id) => {
                calls::as_context_call_script_function(ctx, id);
            }
            Call::Message(id, text) => with_args(ctx, id, |args| arguments::object(args, text)),
            Call::Resize(id, mut width, mut height) => with_args(ctx, id, |args| {
                arguments::integer(args, (&raw mut width).cast());
                arguments::integer(args, (&raw mut height).cast());
            }),
            Call::Destroy => {
                slot.write(NULL);
                crate::view::allocations::context::delete(ctx);
            }
        });
    }
}

// ScriptableCampaign::Update
pub(crate) unsafe extern "C" fn scriptable_campaign_update(this: Ptr) {
    unsafe { dispatch(this, Event::Update) }
}

// ScriptableCampaign::EnterCampaign
pub(crate) unsafe extern "C" fn scriptable_campaign_enter_campaign(this: Ptr) {
    unsafe { dispatch(this, Event::EnterCampaign) }
}

// ScriptableCampaign::EnterLevel
pub(crate) unsafe extern "C" fn scriptable_campaign_enter_level(this: Ptr) {
    unsafe { dispatch(this, Event::EnterLevel) }
}

// ScriptableCampaign::LeaveCampaign
pub(crate) unsafe extern "C" fn scriptable_campaign_leave_campaign(this: Ptr) {
    unsafe { dispatch(this, Event::LeaveCampaign) }
}

// ScriptableCampaign::LeaveLevel
pub(crate) unsafe extern "C" fn scriptable_campaign_leave_level(this: Ptr) {
    unsafe { dispatch(this, Event::LeaveLevel) }
}

// ScriptableCampaign::ReceiveMessage
pub(crate) unsafe extern "C" fn scriptable_campaign_receive_message(this: Ptr, message: Ptr) {
    unsafe { dispatch(this, Event::Message(message)) }
}

// ScriptableCampaign::WindowResized
pub(crate) unsafe extern "C" fn scriptable_campaign_window_resized(
    this: Ptr,
    mut value: crate::view::WindowSize,
) {
    let value = (&raw mut value).cast::<u8>();
    unsafe {
        dispatch(
            this,
            Event::Resize(
                *ffi::ivec2_at(value, 0).cast::<i32>(),
                *ffi::ivec2_at(value, 1).cast::<i32>(),
            ),
        )
    }
}

// ScriptableCampaign::GetCampaignID
pub(crate) unsafe extern "C" fn scriptable_campaign_get_campaign_id(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_3(output, this.add(SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID));
        output
    }
}

// Dispose closes the VM at the campaign transition. The reference counted
// shell can outlive it, so its destructor only owns the campaign id.
pub(crate) unsafe extern "C" fn destroy_campaign(dst: Ptr) {
    unsafe { crate::text::destroy(dst.add(SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID)) }
}
