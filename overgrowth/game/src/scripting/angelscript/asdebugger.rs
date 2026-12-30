//! Scripting/angelscript/asdebugger from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: asdebugger.cpp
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
#[path = "bindings/asdebugger.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};

const AS_DEBUGGER_AUTO_SCROLL: usize = 160;
const AS_DEBUGGER_BREAK_NEXT: usize = 161;
const AS_DEBUGGER_PAUSED: usize = 162;
const AS_DEBUGGER_SHOW_LOCAL_VARIABLES: usize = 164;
const AS_DEBUGGER_SHOW_GLOBAL_VARIABLES: usize = 165;
const AS_DEBUGGER_SHOW_STACK_TRACE: usize = 166;
const AS_DEBUGGER_CURRENT_LINE: usize = 4280;
const AS_DEBUGGER_CURRENT_STACK_LEVEL: usize = 4284;
const AS_DEBUGGER_CTX: usize = 4288;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const AS_CONTEXT_DBG: usize = 48;
const AS_DEBUGGER_MODULE: usize = 152;
const VARIABLE_PTR: usize = 16;
const VARIABLE_TYPE_ID: usize = 8;
const VARIABLE_NAME: usize = 0;
const AS_DEBUGGER_LOCAL_VARIABLES: usize = 4296;
const AS_DEBUGGER_GLOBAL_VARIABLES: usize = 4320;
const AS_DEBUGGER_BREAKPOINTS: usize = 104;
const PAIR_SECOND_2: usize = 32;
const AS_DEBUGGER_CURRENT_FILE: usize = 172;
const LINE_FILE_FILE: usize = 4;
const LINE_FILE_LINE_NUMBER: usize = 0;
const AS_DEBUGGER_CONTINUE_BREAK: usize = 163;
const INPUT_CURSOR: usize = 24;
const GRAPHICS_SDL_WINDOW: usize = 184;
const GRAPHICS_VIEWPORT_DIMS_STACK: usize = 1008;
const GRAPHICS_RENDER_TARGET_STACK: usize = 1520;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const SDL_EVENT_TYPE: usize = 0;
const SDL_EVENT_WINDOW: usize = 0;
const SDL_WINDOW_EVENT_EVENT: usize = 12;
const IM_GUI_TEXT_FILTER_INPUT_BUF: usize = 0;
const PATH_RESOLVED: usize = 2052;
const SCRIPT_FILE_FILE_PATH: usize = 72;
const SCRIPT_FILE_UNEXPANDED_CONTENTS: usize = 8;
const AS_TYPEID_OBJHANDLE: u32 = 1073741824u32;
const AS_TYPEID_SCRIPTOBJECT: u32 = 134217728u32;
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
const AS_TYPEID_DOUBLE: u32 = 11u32;
const CONTINUE_VALUE: u32 = 0u32;
const OVER: u32 = 1u32;
const INTO: u32 = 2u32;
const LEAVE: u32 = 3u32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_EXECUTION_FINISHED: u32 = 0u32;
const SDL_WINDOWEVENT: u32 = 512u32;
const SDL_QUIT: u32 = 256u32;
const SDL_MOUSEBUTTONDOWN: u32 = 1025u32;
const SDL_MOUSEWHEEL: u32 = 1027u32;
const SDL_KEYDOWN: u32 = 768u32;
const SDL_TEXTINPUT: u32 = 771u32;
const SDL_WINDOWEVENT_FOCUS_LOST: u32 = 13u32;
const SDL_WINDOWEVENT_FOCUS_GAINED: u32 = 12u32;
const IM_GUI_COND_FIRST_USE_EVER: u32 = 4u32;
const NONE: u32 = 4u32;
const IM_GUI_COL_BUTTON: u32 = 21u32;
const IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN: u32 = 23u32;
const IM_GUI_STYLE_VAR_FRAME_PADDING: u32 = 11u32;
const IM_GUI_BUTTON_FLAGS_ALIGN_TEXT_BASE_LINE: u32 = 32768u32;

// ASDebugger::ASDebugger
pub(crate) unsafe extern "C" fn initialize_as_debugger_as_debugger(this: Ptr) {
    unsafe {
        base::create(this);
        this.cast::<*const ()>().write(VIRTUALS);
        view::owners::tree(this.add(AS_DEBUGGER_BREAKPOINTS));
        this.add(AS_DEBUGGER_CURRENT_FILE)
            .cast::<crate::internal::path::AssetPath>()
            .write(Default::default());
        view::owners::vector(this.add(AS_DEBUGGER_LOCAL_VARIABLES));
        view::owners::vector(this.add(AS_DEBUGGER_GLOBAL_VARIABLES));
        *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_BREAK_NEXT).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_SHOW_LOCAL_VARIABLES).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_SHOW_GLOBAL_VARIABLES).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_SHOW_STACK_TRACE).cast::<bool>() = false;
        *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(AS_DEBUGGER_CURRENT_STACK_LEVEL).cast::<i32>() = 0i32;
        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>() = NULL;
        {
            let range1: Ptr = ffi::global_global_breakpoints();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let global_breakpoint: Ptr = view::cursor(begin1);
                    {
                        ffi::as_debugger_toggle_breakpoint(
                            this,
                            view::characters(global_breakpoint.add(PAIR_FIRST)).first,
                            *global_breakpoint.add(PAIR_SECOND).cast::<i32>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
    }
}

// ASDebugger::AddContext
pub(crate) unsafe extern "C" fn as_debugger_add_context(mut context: Ptr) {
    unsafe {
        let mut add: bool = true;
        {
            let range1: Ptr = ffi::global_active_contexts();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let active_context: Ptr = view::cursor(begin1);
                    {
                        if *active_context.cast::<Ptr>() == context {
                            add = false;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if add {
            ffi::vector_push_back(
                ffi::global_active_contexts(),
                (&raw mut context).cast::<u8>(),
            );
        }
    }
}

// ASDebugger::RemoveContext
pub(crate) unsafe extern "C" fn as_debugger_remove_context(context: Ptr) {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            'cycle_1: while i < view::elements::<8>(ffi::global_active_contexts()).len() {
                {
                    if *(view::elements::<8>(ffi::global_active_contexts()).get(i)).cast::<Ptr>()
                        == context
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    ffi::global_active_contexts(),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                ffi::global_active_contexts(),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// ASDebugger::GetActiveContexts
pub(crate) unsafe extern "C" fn as_debugger_get_active_contexts() -> Ptr {
    unsafe { ffi::global_active_contexts() }
}

// ASDebugger::AddGlobalBreakpoint
pub(crate) unsafe extern "C" fn as_debugger_add_global_breakpoint(mut file: Ptr, mut line: i32) {
    unsafe {
        let mut found: bool = false;
        {
            let range1: Ptr = ffi::global_global_breakpoints();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let global_breakpoint: Ptr = view::cursor(begin1);
                    {
                        if (ffi::strcmp(
                            view::characters(global_breakpoint.add(PAIR_FIRST)).first,
                            file,
                        ) == 0i32)
                            && (*global_breakpoint.add(PAIR_SECOND).cast::<i32>() == line)
                        {
                            found = true;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        if !found {
            {
                let tmp = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
                ffi::vector_push_back_2(
                    ffi::global_global_breakpoints(),
                    tmp.create(|dst| {
                        ffi::init_pair(
                            dst,
                            (&raw mut file).cast::<u8>(),
                            (&raw mut line).cast::<u8>(),
                        );
                    }),
                );
            }
            {
                let range2: Ptr = ffi::global_active_contexts();
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let active_context: Ptr = view::cursor(begin2);
                        {
                            ffi::as_debugger_add_breakpoint(
                                (*active_context.cast::<Ptr>()).add(AS_CONTEXT_DBG),
                                file,
                                line,
                            );
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
    }
}

// ASDebugger::RemoveGlobalBreakpoint
pub(crate) unsafe extern "C" fn as_debugger_remove_global_breakpoint(file: Ptr, line: i32) {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            'cycle_1: while i < view::elements::<40>(ffi::global_global_breakpoints()).len() {
                {
                    if (ffi::strcmp(
                        view::characters(
                            (view::elements::<40>(ffi::global_global_breakpoints()).get(i))
                                .add(PAIR_FIRST),
                        )
                        .first,
                        file,
                    ) == 0i32)
                        && (*((view::elements::<40>(ffi::global_global_breakpoints()).get(i))
                            .add(PAIR_SECOND))
                        .cast::<i32>()
                            == line)
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    ffi::global_global_breakpoints(),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator_2(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<40>(
                                                                ffi::global_global_breakpoints(),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i as i64) as isize).wrapping_mul(40),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                        {
                            let range3: Ptr = ffi::global_active_contexts();
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let active_context: Ptr = view::cursor(begin3);
                                    {
                                        ffi::as_debugger_remove_breakpoint(
                                            (*active_context.cast::<Ptr>()).add(AS_CONTEXT_DBG),
                                            file,
                                            line,
                                        );
                                    }
                                }
                                view::advance_cursor(begin3, 8);
                            }
                        }
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// ASDebugger::GetGlobalBreakpoints
pub(crate) unsafe extern "C" fn as_debugger_get_global_breakpoints() -> Ptr {
    unsafe { ffi::global_global_breakpoints() }
}

// ASDebugger::SetModule
pub(crate) unsafe extern "C" fn as_debugger_set_module(this: Ptr, module: Ptr) {
    unsafe {
        *this.add(AS_DEBUGGER_MODULE).cast::<Ptr>() = module;
    }
}

// ASDebugger::PrintCType
pub(crate) unsafe extern "C" fn as_debugger_print_c_type(this: Ptr, variable: Ptr, ctx: Ptr) {
    unsafe {
        let mut ptr_2: Ptr = *variable.add(VARIABLE_PTR).cast::<Ptr>();
        if (*variable.add(VARIABLE_TYPE_ID).cast::<i32>() & (AS_TYPEID_OBJHANDLE as i32)) != 0i32 {
            ptr_2 = *ptr_2.cast::<Ptr>();
            if ptr_2.is_null() {
                crate::gui::dimgui::format::text(format!(
                    "{} points to null",
                    crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>())
                ));
                return;
            }
        }
        if (*variable.add(VARIABLE_TYPE_ID).cast::<i32>() & (AS_TYPEID_SCRIPTOBJECT as i32)) != 0i32
        {
            if ffi::im_gui_tree_node_ex(*variable.add(VARIABLE_NAME).cast::<Ptr>(), 0i32) {
                let obj: Ptr = ptr_2;
                {
                    let mut i: u32 = 0i32 as u32;
                    while i < ffi::as_i_script_object_get_property_count(obj) {
                        {
                            let member_storage = std::pin::pin!(Storage::<24>::new(None));
                            let member = member_storage.create(|dst| {
                                zero_bytes(dst, 24);
                            });
                            *member.add(VARIABLE_TYPE_ID).cast::<i32>() =
                                ffi::as_i_script_object_get_property_type_id(obj, i);
                            *member.add(VARIABLE_NAME).cast::<Ptr>() =
                                ffi::as_i_script_object_get_property_name(obj, i);
                            *member.add(VARIABLE_PTR).cast::<Ptr>() =
                                ffi::as_i_script_object_get_address_of_property(obj, i);
                            ffi::as_debugger_print_var(this, member, ctx);
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                ffi::im_gui_tree_pop();
            }
            return;
        }
        let info: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            ffi::as_i_script_context_get_engine(ctx),
            *variable.add(VARIABLE_TYPE_ID).cast::<i32>(),
        );
        if ffi::strcmp(ffi::as_i_type_info_get_name(info), c_text(c"string")) == 0i32 {
            let string: Ptr = ptr_2;
            if !string.is_null() {
                crate::gui::dimgui::format::text(format!(
                    "{} = \x22{}\x22",
                    crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                    crate::gui::controls::string(view::characters(string).first)
                ));
            } else {
                crate::gui::dimgui::format::text(format!(
                    "{} = ?",
                    crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>())
                ));
            }
        } else {
            if ffi::strcmp(ffi::as_i_type_info_get_name(info), c_text(c"array")) == 0i32 {
                if ffi::im_gui_tree_node_ex(*variable.add(VARIABLE_NAME).cast::<Ptr>(), 0i32) {
                    let arr: Ptr = ptr_2;
                    let new_type_id: i32 = ffi::as_i_type_info_get_sub_type_id(info, 0i32 as u32);
                    {
                        let mut i_2: u64 = 0i32 as u64;
                        while i_2 < (ffi::c_script_array_get_size(arr) as u64) {
                            {
                                let buffer_storage = std::pin::pin!(Storage::<16>::new(None));
                                let buffer = buffer_storage.zeroed();
                                ffi::sprintf(buffer, c_text(c"[%d]"), i_2 as i32);
                                let variable_2_storage = std::pin::pin!(Storage::<24>::new(None));
                                let variable_2 = variable_2_storage.create(|dst| {
                                    zero_bytes(dst, 24);
                                });
                                *variable_2.add(VARIABLE_NAME).cast::<Ptr>() = buffer;
                                *variable_2.add(VARIABLE_TYPE_ID).cast::<i32>() = new_type_id;
                                *variable_2.add(VARIABLE_PTR).cast::<Ptr>() =
                                    ffi::c_script_array_at(arr, i_2 as u32);
                                ffi::as_debugger_print_var(this, variable_2, ctx);
                            }
                            i_2 = i_2.wrapping_add(1u64);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            } else {
                if ffi::as_i_type_info_get_property_count(info) > (0i32 as u32) {
                    if ffi::im_gui_tree_node_ex(*variable.add(VARIABLE_NAME).cast::<Ptr>(), 0i32) {
                        {
                            let mut i_3: u64 = 0i32 as u64;
                            while i_3 < (ffi::as_i_type_info_get_property_count(info) as u64) {
                                {
                                    let mut property_offset: i32 = 0i32;
                                    let property_storage = std::pin::pin!(Storage::<24>::new(None));
                                    let property = property_storage.create(|dst| {
                                        zero_bytes(dst, 24);
                                    });
                                    ffi::as_i_type_info_get_property(
                                        info,
                                        i_3 as u32,
                                        property.add(VARIABLE_NAME),
                                        property.add(VARIABLE_TYPE_ID),
                                        NULL,
                                        NULL,
                                        (&raw mut property_offset).cast::<u8>(),
                                    );
                                    *property.add(VARIABLE_PTR).cast::<Ptr>() =
                                        ptr_2.wrapping_offset(property_offset as isize);
                                    ffi::as_debugger_print_var(this, property, ctx);
                                }
                                i_3 = i_3.wrapping_add(1u64);
                            }
                        }
                        ffi::im_gui_tree_pop();
                    }
                } else {
                    crate::gui::dimgui::format::text(format!(
                        "{} is of unknown type {} and no members are registered",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        crate::gui::controls::string(ffi::as_i_type_info_get_name(info))
                    ));
                }
            }
        }
    }
}

// ASDebugger::PrintVar
pub(crate) unsafe extern "C" fn as_debugger_print_var(this: Ptr, variable: Ptr, ctx: Ptr) {
    unsafe {
        {
            match *variable.add(VARIABLE_TYPE_ID).cast::<i32>() {
                key if key == (AS_TYPEID_BOOL as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<bool>() as i32
                    ));
                }
                key if key == (AS_TYPEID_INT8 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<i8>() as i32
                    ));
                }
                key if key == (AS_TYPEID_INT16 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<i16>() as i32
                    ));
                }
                key if key == (AS_TYPEID_INT32 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<i32>() as i64
                    ));
                }
                key if key == (AS_TYPEID_INT64 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<i64>()
                    ));
                }
                key if key == (AS_TYPEID_UINT8 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<u8>() as u32
                    ));
                }
                key if key == (AS_TYPEID_UINT16 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<u16>() as u32
                    ));
                }
                key if key == (AS_TYPEID_UINT32 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<u32>() as u64
                    ));
                }
                key if key == (AS_TYPEID_UINT64 as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<u64>()
                    ));
                }
                key if key == (AS_TYPEID_FLOAT as i32) || key == (AS_TYPEID_DOUBLE as i32) => {
                    crate::gui::dimgui::format::text(format!(
                        "{} = {:.6}\x0a",
                        crate::gui::controls::string(*variable.add(VARIABLE_NAME).cast::<Ptr>()),
                        *(*variable.add(VARIABLE_PTR).cast::<Ptr>()).cast::<f32>() as f64
                    ));
                }
                _ => {
                    if *variable.add(VARIABLE_PTR).cast::<Ptr>() == NULL {
                        return;
                    }
                    ffi::as_debugger_print_c_type(this, variable, ctx);
                }
            }
        }
    }
}

// ASDebugger::Print
pub(crate) unsafe extern "C" fn as_debugger_print(this: Ptr) {
    unsafe {
        let printed_variables_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let printed_variables = printed_variables_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let callstack_size: u32 =
            ffi::as_i_script_context_get_callstack_size(*this.add(AS_DEBUGGER_CTX).cast::<Ptr>());
        {
            let mut stack_level: u32 = 0i32 as u32;
            while stack_level < callstack_size {
                {
                    let variable_count: i32 = ffi::as_i_script_context_get_var_count(
                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                        stack_level,
                    );
                    {
                        let mut var_index: i32 = 0i32;
                        while var_index < variable_count {
                            'body_2: {
                                let variable_storage = std::pin::pin!(Storage::<24>::new(None));
                                let variable = variable_storage.create(|dst| {
                                    zero_bytes(dst, 24);
                                });
                                *variable.add(VARIABLE_NAME).cast::<Ptr>() =
                                    ffi::as_i_script_context_get_var_name(
                                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                        var_index as u32,
                                        stack_level,
                                    );
                                *variable.add(VARIABLE_TYPE_ID).cast::<i32>() =
                                    ffi::as_i_script_context_get_var_type_id(
                                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                        var_index as u32,
                                        stack_level,
                                    );
                                *variable.add(VARIABLE_PTR).cast::<Ptr>() =
                                    ffi::as_i_script_context_get_address_of_var(
                                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                        var_index as u32,
                                        stack_level,
                                    );
                                if {
                                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::std_different(
                                        tmp.create(|dst| {
                                            ffi::set_find(
                                                dst,
                                                printed_variables,
                                                variable.add(VARIABLE_PTR),
                                            );
                                        }),
                                        tmp_2.create(|dst| {
                                            ffi::set_end(dst, printed_variables);
                                        }),
                                    )
                                } {
                                    break 'body_2;
                                }
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_3.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            printed_variables,
                                            variable.add(VARIABLE_PTR),
                                        );
                                    });
                                }
                                ffi::vector_push_back_3(
                                    this.add(AS_DEBUGGER_LOCAL_VARIABLES),
                                    variable,
                                );
                            }
                            var_index = var_index.wrapping_add(1i32);
                        }
                    }
                }
                stack_level = stack_level.wrapping_add(1u32);
            }
        }
        let function: Ptr =
            ffi::as_i_script_context_get_function(*this.add(AS_DEBUGGER_CTX).cast::<Ptr>());
        if function.is_null() {
            return;
        }
        let script_mod: Ptr = ffi::as_i_script_function_get_module(function);
        if script_mod.is_null() {
            return;
        }
        {
            let mut variable_index: u32 = 0i32 as u32;
            while variable_index < ffi::as_i_script_module_get_global_var_count(script_mod) {
                'body_3: {
                    let variable_2_storage = std::pin::pin!(Storage::<24>::new(None));
                    let variable_2 = variable_2_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    ffi::as_i_script_module_get_global_var(
                        script_mod,
                        variable_index,
                        variable_2.add(VARIABLE_NAME),
                        NULL,
                        variable_2.add(VARIABLE_TYPE_ID),
                    );
                    *variable_2.add(VARIABLE_PTR).cast::<Ptr>() =
                        ffi::as_i_script_module_get_address_of_global_var(
                            script_mod,
                            variable_index,
                        );
                    if {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different(
                            tmp_4.create(|dst| {
                                ffi::set_find(dst, printed_variables, variable_2.add(VARIABLE_PTR));
                            }),
                            tmp_5.create(|dst| {
                                ffi::set_end(dst, printed_variables);
                            }),
                        )
                    } {
                        break 'body_3;
                    }
                    {
                        let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_6.create(|dst| {
                            ffi::set_insert(dst, printed_variables, variable_2.add(VARIABLE_PTR));
                        });
                    }
                    ffi::vector_push_back_3(this.add(AS_DEBUGGER_GLOBAL_VARIABLES), variable_2);
                }
                variable_index = variable_index.wrapping_add(1u32);
            }
        }
        let engine: Ptr =
            ffi::as_i_script_context_get_engine(*this.add(AS_DEBUGGER_CTX).cast::<Ptr>());
        {
            let mut variable_index_2: u32 = 0i32 as u32;
            while variable_index_2 < ffi::as_i_script_engine_get_global_property_count(engine) {
                'body_4: {
                    let variable_3_storage = std::pin::pin!(Storage::<24>::new(None));
                    let variable_3 = variable_3_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    ffi::as_i_script_engine_get_global_property_by_index(
                        engine,
                        variable_index_2,
                        variable_3.add(VARIABLE_NAME),
                        NULL,
                        variable_3.add(VARIABLE_TYPE_ID),
                        NULL,
                        NULL,
                        variable_3.add(VARIABLE_PTR),
                    );
                    if {
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different(
                            tmp_7.create(|dst| {
                                ffi::set_find(dst, printed_variables, variable_3.add(VARIABLE_PTR));
                            }),
                            tmp_8.create(|dst| {
                                ffi::set_end(dst, printed_variables);
                            }),
                        )
                    } {
                        break 'body_4;
                    }
                    {
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_9.create(|dst| {
                            ffi::set_insert(dst, printed_variables, variable_3.add(VARIABLE_PTR));
                        });
                    }
                    ffi::vector_push_back_3(this.add(AS_DEBUGGER_GLOBAL_VARIABLES), variable_3);
                }
                variable_index_2 = variable_index_2.wrapping_add(1u32);
            }
        }
    }
}

// ASDebugger::Break
pub(crate) unsafe extern "C" fn as_debugger_break(this: Ptr) {
    unsafe {
        *this.add(AS_DEBUGGER_BREAK_NEXT).cast::<bool>() = true;
        *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
    }
}

// ASDebugger::ToggleBreakpoint
pub(crate) unsafe extern "C" fn as_debugger_toggle_breakpoint(
    this: Ptr,
    file_name: Ptr,
    mut line: i32,
) {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_string(dst, file_name);
        });
        let breakpoint_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let breakpoint_iter = breakpoint_iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AS_DEBUGGER_BREAKPOINTS), file);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                breakpoint_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AS_DEBUGGER_BREAKPOINTS));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let tmp_3 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_pair_2)));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                tmp_4.create(|dst| {
                    ffi::map_insert(
                        dst,
                        this.add(AS_DEBUGGER_BREAKPOINTS),
                        tmp_3.create(|dst| {
                            ffi::init_pair_2(
                                dst,
                                file,
                                tmp_2.create(|dst| {
                                    ffi::init_vector(
                                        dst,
                                        1i32 as u64,
                                        (&raw mut line).cast::<u8>(),
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        } else {
            let lines: Ptr = ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2);
            {
                let mut i: u64 = 0i32 as u64;
                while i < view::elements::<4>(lines).len() {
                    {
                        if *(view::elements::<4>(lines).get(i)).cast::<i32>() == line {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_8.create(|dst| {
                                    ffi::vector_erase_3(
                                        dst,
                                        lines,
                                        tmp_7.create(|dst| {
                                            ffi::init_normal_iterator_3(
                                                dst,
                                                tmp_6.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::cursor(tmp_5.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<4>(lines).first,
                                                            );
                                                        }))
                                                        .wrapping_offset(
                                                            ((i as i64) as isize).wrapping_mul(4),
                                                        ),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                });
                            }
                            return;
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
            ffi::vector_push_back_4(
                ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2),
                (&raw mut line).cast::<u8>(),
            );
        }
    }
}

// ASDebugger::AddBreakpoint
pub(crate) unsafe extern "C" fn as_debugger_add_breakpoint(
    this: Ptr,
    file_name: Ptr,
    mut line: i32,
) {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_string(dst, file_name);
        });
        let breakpoint_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let breakpoint_iter = breakpoint_iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AS_DEBUGGER_BREAKPOINTS), file);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                breakpoint_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AS_DEBUGGER_BREAKPOINTS));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let tmp_3 = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_pair_2)));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                tmp_4.create(|dst| {
                    ffi::map_insert(
                        dst,
                        this.add(AS_DEBUGGER_BREAKPOINTS),
                        tmp_3.create(|dst| {
                            ffi::init_pair_2(
                                dst,
                                file,
                                tmp_2.create(|dst| {
                                    ffi::init_vector(
                                        dst,
                                        1i32 as u64,
                                        (&raw mut line).cast::<u8>(),
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        } else {
            let lines: Ptr = ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2);
            {
                let range2: Ptr = lines;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            if i == line {
                                return;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            ffi::vector_push_back_4(
                ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2),
                (&raw mut line).cast::<u8>(),
            );
        }
    }
}

// ASDebugger::RemoveBreakpoint
pub(crate) unsafe extern "C" fn as_debugger_remove_breakpoint(
    this: Ptr,
    file_name: Ptr,
    line: i32,
) {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_string(dst, file_name);
        });
        let breakpoint_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let breakpoint_iter = breakpoint_iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AS_DEBUGGER_BREAKPOINTS), file);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                breakpoint_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AS_DEBUGGER_BREAKPOINTS));
                }),
            )
        } {
            let lines: Ptr = ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2);
            {
                let mut i: u64 = 0i32 as u64;
                while i < view::elements::<4>(lines).len() {
                    {
                        if *(view::elements::<4>(lines).get(i)).cast::<i32>() == line {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::vector_erase_3(
                                        dst,
                                        lines,
                                        tmp_4.create(|dst| {
                                            ffi::init_normal_iterator_3(
                                                dst,
                                                tmp_3.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::cursor(tmp_2.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<4>(lines).first,
                                                            );
                                                        }))
                                                        .wrapping_offset(
                                                            ((i as i64) as isize).wrapping_mul(4),
                                                        ),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                });
                            }
                            return;
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
    }
}

// ASDebugger::GetBreakpoints
pub(crate) unsafe extern "C" fn as_debugger_get_breakpoints(this: Ptr, file_name: Ptr) -> Ptr {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_string(dst, file_name);
        });
        let breakpoint_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let breakpoint_iter = breakpoint_iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AS_DEBUGGER_BREAKPOINTS), file);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                breakpoint_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AS_DEBUGGER_BREAKPOINTS));
                }),
            )
        } {
            ffi::rb_tree_iterator_get(breakpoint_iter).add(PAIR_SECOND_2)
        } else {
            NULL
        }
    }
}

// ASDebugger::LineCallback
pub(crate) unsafe extern "C" fn as_debugger_line_callback(this: Ptr, ctx: Ptr) {
    unsafe {
        if *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() {
            // After suspending, the line callback is called once again
            ffi::vector_clear(this.add(AS_DEBUGGER_LOCAL_VARIABLES));
            ffi::vector_clear(this.add(AS_DEBUGGER_GLOBAL_VARIABLES));
            ffi::as_debugger_print(this);
            ffi::as_debugger_debug_loop(this);
            return;
        }
        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>() = ctx;
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            as_debugger_get_lf(dst, this, ctx);
        });
        ffi::path_assign(this.add(AS_DEBUGGER_CURRENT_FILE), lf.add(LINE_FILE_FILE));
        *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() =
            *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32;
        if *this.add(AS_DEBUGGER_BREAK_NEXT).cast::<bool>() {
            *this.add(AS_DEBUGGER_BREAK_NEXT).cast::<bool>() = false;
            *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
            ffi::as_i_script_context_suspend(ctx);
            return;
        }
        let file_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_path = file_path_storage.create(|dst| {
            ffi::path_get_original_path_str(dst, lf.add(LINE_FILE_FILE));
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                file_path,
                tmp.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        file_path,
                        (ffi::basic_string_find_last_of(file_path, c_text(c"\x5c/")))
                            .wrapping_add(1i32 as u64),
                    );
                }),
            );
        }
        let breakpoints: Ptr =
            ffi::as_debugger_get_breakpoints(this, view::characters(file_path).first);
        if breakpoints == NULL {
        } else {
            {
                let range2: Ptr = breakpoints;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let breakpoint: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            if breakpoint == *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() {
                                *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
                                *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
                                ffi::as_i_script_context_suspend(ctx);
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
    }
}

// ASDebugger::StepOver
pub(crate) unsafe extern "C" fn as_debugger_step_over(this: Ptr, ctx: Ptr) {
    unsafe {
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            as_debugger_get_lf(dst, this, ctx);
        });
        let stack_level: i32 = ffi::as_i_script_context_get_callstack_size(ctx) as i32;
        if stack_level <= *this.add(AS_DEBUGGER_CURRENT_STACK_LEVEL).cast::<i32>() {
            ffi::path_assign(this.add(AS_DEBUGGER_CURRENT_FILE), lf.add(LINE_FILE_FILE));
            *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() =
                *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32;
            ffi::as_i_script_context_suspend(ctx);
            *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
            *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
        } else {
            ffi::as_debugger_continue(this, ctx);
        }
    }
}

// ASDebugger::StepInto
pub(crate) unsafe extern "C" fn as_debugger_step_into(this: Ptr, ctx: Ptr) {
    unsafe {
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            as_debugger_get_lf(dst, this, ctx);
        });
        if (*lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32)
            != *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>()
        {
            ffi::path_assign(this.add(AS_DEBUGGER_CURRENT_FILE), lf.add(LINE_FILE_FILE));
            *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() =
                *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32;
            ffi::as_i_script_context_suspend(ctx);
            *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
            *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
        }
    }
}

// ASDebugger::StepOut
pub(crate) unsafe extern "C" fn as_debugger_step_out(this: Ptr, ctx: Ptr) {
    unsafe {
        let stack_level: i32 = ffi::as_i_script_context_get_callstack_size(ctx) as i32;
        if stack_level < *this.add(AS_DEBUGGER_CURRENT_STACK_LEVEL).cast::<i32>() {
            let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
            let lf = lf_storage.create(|dst| {
                as_debugger_get_lf(dst, this, ctx);
            });
            ffi::path_assign(this.add(AS_DEBUGGER_CURRENT_FILE), lf.add(LINE_FILE_FILE));
            *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() =
                *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32;
            ffi::as_i_script_context_suspend(ctx);
            *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
            *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
        }
    }
}

// ASDebugger::Continue
pub(crate) unsafe extern "C" fn as_debugger_continue(this: Ptr, ctx: Ptr) {
    unsafe {
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            as_debugger_get_lf(dst, this, ctx);
        });
        if (*lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32)
            != *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>()
        {
            *this.add(AS_DEBUGGER_CONTINUE_BREAK).cast::<bool>() = true;
        }
        if *this.add(AS_DEBUGGER_CONTINUE_BREAK).cast::<bool>() {
            let file_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let file_path = file_path_storage.create(|dst| {
                ffi::path_get_original_path_str(dst, lf.add(LINE_FILE_FILE));
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    file_path,
                    tmp.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            file_path,
                            (ffi::basic_string_find_last_of(file_path, c_text(c"\x5c/")))
                                .wrapping_add(1i32 as u64),
                        );
                    }),
                );
            }
            let breakpoints: Ptr =
                ffi::as_debugger_get_breakpoints(this, view::characters(file_path).first);
            if breakpoints == NULL {
            } else {
                {
                    let range3: Ptr = breakpoints;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let breakpoint: i32 = *view::cursor(begin3).cast::<i32>();
                            {
                                if breakpoint
                                    == (*lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32)
                                {
                                    ffi::path_assign(
                                        this.add(AS_DEBUGGER_CURRENT_FILE),
                                        lf.add(LINE_FILE_FILE),
                                    );
                                    *this.add(AS_DEBUGGER_CURRENT_LINE).cast::<i32>() =
                                        *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>() as i32;
                                    ffi::as_i_script_context_suspend(ctx);
                                    *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = true;
                                    *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = true;
                                }
                            }
                        }
                        view::advance_cursor(begin3, 4);
                    }
                }
            }
        }
    }
}

// ASDebugger::DebugLoop
pub(crate) unsafe extern "C" fn as_debugger_debug_loop(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let input: Ptr = ffi::input_instance();
        ffi::game_cursor_set_visible(*input.add(INPUT_CURSOR).cast::<Ptr>(), true);
        ffi::input_set_grab_mouse(input, false);
        while *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() {
            ffi::as_i_script_context_clear_line_callback(*this.add(AS_DEBUGGER_CTX).cast::<Ptr>());
            ffi::as_debugger_poll_events(this);
            let imgui_begun: bool = true;
            if imgui_begun {
                ffi::im_gui_end_frame();
            }
            ffi::im_gui_impl_sdl_gl3_new_frame(
                *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                ffi::input_get_grab_mouse(input),
            );
            let mut update_variables: bool = true;
            {
                match ffi::as_debugger_update_gui(this) as i32 {
                    key if key == (CONTINUE_VALUE as i32) => {
                        *this.add(AS_DEBUGGER_CONTINUE_BREAK).cast::<bool>() = false;
                        {
                            let tmp = std::pin::pin!(Storage::<40>::new(None));
                            ffi::as_i_script_context_set_line_callback(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                tmp.create(|dst| {
                                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asdebugger::as_debugger_continue as *const () as Ptr);
                                }),
                                this,
                                AS_CALL_THISCALL as i32,
                            );
                        }
                        *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = false;
                        loop {
                            {
                                let ret: i32 = ffi::as_i_script_context_execute(
                                    *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                );
                                if ret == (AS_EXECUTION_FINISHED as i32) {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<40>::new(None));
                                        ffi::as_i_script_context_set_line_callback(
                                            *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                            tmp_2.create(|dst| {
                                                crate::scripting::angelscript::callable::virtual_method(dst,crate::scripting::angelscript::callable::DEBUG_LINE,
                                                );
                                            }),
                                            this,
                                            AS_CALL_THISCALL as i32,
                                        );
                                    }
                                    ffi::im_gui_render();
                                    if imgui_begun {
                                        ffi::im_gui_impl_sdl_gl3_new_frame(
                                            *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                                            ffi::input_get_grab_mouse(input),
                                        );
                                    }
                                    return;
                                }
                            }
                            if !(!(*this.add(AS_DEBUGGER_PAUSED).cast::<bool>())) {
                                break;
                            }
                        }
                    }
                    key if key == (OVER as i32) => {
                        *this.add(AS_DEBUGGER_CURRENT_STACK_LEVEL).cast::<i32>() =
                            ffi::as_i_script_context_get_callstack_size(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                            ) as i32;
                        {
                            let tmp_3 = std::pin::pin!(Storage::<40>::new(None));
                            ffi::as_i_script_context_set_line_callback(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                tmp_3.create(|dst| {
                                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asdebugger::as_debugger_step_over as *const () as Ptr);
                                }),
                                this,
                                AS_CALL_THISCALL as i32,
                            );
                        }
                        *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = false;
                        loop {
                            {
                                let ret_2: i32 = ffi::as_i_script_context_execute(
                                    *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                );
                                if ret_2 == (AS_EXECUTION_FINISHED as i32) {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<40>::new(None));
                                        ffi::as_i_script_context_set_line_callback(
                                            *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                            tmp_4.create(|dst| {
                                                crate::scripting::angelscript::callable::virtual_method(dst,crate::scripting::angelscript::callable::DEBUG_LINE,
                                                );
                                            }),
                                            this,
                                            AS_CALL_THISCALL as i32,
                                        );
                                    }
                                    ffi::im_gui_render();
                                    if imgui_begun {
                                        ffi::im_gui_impl_sdl_gl3_new_frame(
                                            *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                                            ffi::input_get_grab_mouse(input),
                                        );
                                    }
                                    return;
                                }
                            }
                            if !(!(*this.add(AS_DEBUGGER_PAUSED).cast::<bool>())) {
                                break;
                            }
                        }
                    }
                    key if key == (INTO as i32) => {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<40>::new(None));
                            ffi::as_i_script_context_set_line_callback(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                tmp_5.create(|dst| {
                                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asdebugger::as_debugger_step_into as *const () as Ptr);
                                }),
                                this,
                                AS_CALL_THISCALL as i32,
                            );
                        }
                        *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = false;
                        loop {
                            {
                                let ret_3: i32 = ffi::as_i_script_context_execute(
                                    *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                );
                                if ret_3 == (AS_EXECUTION_FINISHED as i32) {
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<40>::new(None));
                                        ffi::as_i_script_context_set_line_callback(
                                            *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                            tmp_6.create(|dst| {
                                                crate::scripting::angelscript::callable::virtual_method(dst,crate::scripting::angelscript::callable::DEBUG_LINE,
                                                );
                                            }),
                                            this,
                                            AS_CALL_THISCALL as i32,
                                        );
                                    }
                                    ffi::im_gui_render();
                                    if imgui_begun {
                                        ffi::im_gui_impl_sdl_gl3_new_frame(
                                            *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                                            ffi::input_get_grab_mouse(input),
                                        );
                                    }
                                    return;
                                }
                            }
                            if !(!(*this.add(AS_DEBUGGER_PAUSED).cast::<bool>())) {
                                break;
                            }
                        }
                    }
                    key if key == (LEAVE as i32) => {
                        *this.add(AS_DEBUGGER_CURRENT_STACK_LEVEL).cast::<i32>() =
                            ffi::as_i_script_context_get_callstack_size(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                            ) as i32;
                        {
                            let tmp_7 = std::pin::pin!(Storage::<40>::new(None));
                            ffi::as_i_script_context_set_line_callback(
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                tmp_7.create(|dst| {
                                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asdebugger::as_debugger_step_out as *const () as Ptr);
                                }),
                                this,
                                AS_CALL_THISCALL as i32,
                            );
                        }
                        *this.add(AS_DEBUGGER_PAUSED).cast::<bool>() = false;
                        loop {
                            {
                                let ret_4: i32 = ffi::as_i_script_context_execute(
                                    *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                );
                                if ret_4 == (AS_EXECUTION_FINISHED as i32) {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<40>::new(None));
                                        ffi::as_i_script_context_set_line_callback(
                                            *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                            tmp_8.create(|dst| {
                                                crate::scripting::angelscript::callable::virtual_method(dst,crate::scripting::angelscript::callable::DEBUG_LINE,
                                                );
                                            }),
                                            this,
                                            AS_CALL_THISCALL as i32,
                                        );
                                    }
                                    ffi::im_gui_render();
                                    if imgui_begun {
                                        ffi::im_gui_impl_sdl_gl3_new_frame(
                                            *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                                            ffi::input_get_grab_mouse(input),
                                        );
                                    }
                                    return;
                                }
                            }
                            if !(!(*this.add(AS_DEBUGGER_PAUSED).cast::<bool>())) {
                                break;
                            }
                        }
                    }
                    _ => {
                        update_variables = false;
                    }
                }
            }
            if update_variables {
                ffi::vector_clear(this.add(AS_DEBUGGER_LOCAL_VARIABLES));
                ffi::vector_clear(this.add(AS_DEBUGGER_GLOBAL_VARIABLES));
                ffi::as_debugger_print(this);
            }
            // Back up state
            let viewport_dims_stack_storage =
                std::pin::pin!(Storage::<80>::new(Some(ffi::drop_stack)));
            let viewport_dims_stack = viewport_dims_stack_storage.create(|dst| {
                ffi::init_stack(dst);
            });
            let render_target_stack_storage =
                std::pin::pin!(Storage::<80>::new(Some(ffi::drop_stack_2)));
            let render_target_stack = render_target_stack_storage.create(|dst| {
                ffi::init_stack_2(dst);
            });
            ffi::graphics_push_viewport(graphics);
            ffi::graphics_push_render_target(graphics);
            // Back these up to temporarily so no assertions fail/states change
            ffi::stack_assign(
                viewport_dims_stack,
                graphics.add(GRAPHICS_VIEWPORT_DIMS_STACK),
            );
            ffi::stack_assign_2(
                render_target_stack,
                graphics.add(GRAPHICS_RENDER_TARGET_STACK),
            );
            {
                let tmp_9 = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_stack)));
                ffi::stack_assign_3(
                    graphics.add(GRAPHICS_VIEWPORT_DIMS_STACK),
                    tmp_9.create(|dst| {
                        ffi::init_stack(dst);
                    }),
                );
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_stack_2)));
                ffi::stack_assign_4(
                    graphics.add(GRAPHICS_RENDER_TARGET_STACK),
                    tmp_10.create(|dst| {
                        ffi::init_stack_2(dst);
                    }),
                );
            }
            // Changes states
            ffi::graphics_set_viewport(
                graphics,
                0i32,
                0i32,
                *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                *graphics
                    .add(GRAPHICS_WINDOW_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
            );
            ffi::graphics_bind_window(graphics);
            ffi::graphics_clear(graphics, true);
            ffi::im_gui_render();
            ffi::game_cursor_draw(*input.add(INPUT_CURSOR).cast::<Ptr>());
            ffi::graphics_swap_to_screen(graphics);
            // Restore state
            ffi::stack_assign(
                graphics.add(GRAPHICS_VIEWPORT_DIMS_STACK),
                viewport_dims_stack,
            );
            ffi::stack_assign_2(
                graphics.add(GRAPHICS_RENDER_TARGET_STACK),
                render_target_stack,
            );
            ffi::graphics_pop_render_target(graphics);
            ffi::graphics_pop_viewport(graphics);
            static ONCE_LAST_TIME: OnceValue<4> = OnceValue::new(None);
            let last_time = ONCE_LAST_TIME.get(|dst| {
                *dst.cast::<u32>() = 0i32 as u32;
            });
            let mut diff: u32 = ((16i32 as u32)
                .wrapping_sub(ffi::sdl_ts_get_ticks().wrapping_sub(*last_time.cast::<u32>())))
            .wrapping_sub(1i32 as u32);
            if diff > (15i32 as u32) {
                diff = 15i32 as u32;
            }
            ffi::sdl_delay(diff);
            *last_time.cast::<u32>() = ffi::sdl_ts_get_ticks();
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_i_script_context_set_line_callback(
                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                tmp_11.create(|dst| {
                    crate::scripting::angelscript::callable::virtual_method(
                        dst,
                        crate::scripting::angelscript::callable::DEBUG_LINE,
                    );
                }),
                this,
                AS_CALL_THISCALL as i32,
            );
        }
    }
}

// ASDebugger::PollEvents
pub(crate) unsafe extern "C" fn as_debugger_poll_events(_this: Ptr) {
    unsafe {
        let _graphics: Ptr = ffi::graphics_instance();
        let input: Ptr = ffi::input_instance();
        let event_storage = std::pin::pin!(Storage::<56>::new(None));
        let event = event_storage.create(|dst| {
            zero_bytes(dst, 56);
        });
        while ffi::sdl_poll_event(event) != 0i32 {
            ffi::process_event_im_gui(event);
            // Redirect input events to the controller
            {
                match *event.add(SDL_EVENT_TYPE).cast::<u32>() {
                    key if key == (SDL_WINDOWEVENT) => {
                        match *event
                            .add(SDL_EVENT_WINDOW)
                            .add(SDL_WINDOW_EVENT_EVENT)
                            .cast::<u8>() as i32
                        {
                            key if key == (SDL_WINDOWEVENT_FOCUS_LOST as i32) => {
                                ffi::input_handle_event(input, event);
                            }
                            key if key == (SDL_WINDOWEVENT_FOCUS_GAINED as i32) => {
                                ffi::input_handle_event(input, event);
                            }
                            _ => {}
                        }
                    }
                    key if key == (SDL_QUIT) => {
                        ffi::input_request_quit(input);
                        return;
                    }
                    key if key == (SDL_MOUSEBUTTONDOWN) || key == (SDL_MOUSEWHEEL) => {
                        if !ffi::want_mouse_im_gui() {
                            ffi::input_handle_event(input, event);
                        }
                    }
                    key if key == (SDL_KEYDOWN) || key == (SDL_TEXTINPUT) => {
                        if !ffi::want_keyboard_im_gui() {
                            ffi::input_handle_event(input, event);
                        }
                    }
                    _ => {
                        ffi::input_handle_event(input, event);
                    }
                }
            }
        }
    }
}

// ASDebugger::VariablesMenu
pub(crate) unsafe extern "C" fn as_debugger_variables_menu(
    this: Ptr,
    window_name: Ptr,
    filter: Ptr,
    variables: Ptr,
    show_variables: Ptr,
) {
    unsafe {
        if *show_variables.cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin(window_name, show_variables);
            if ffi::im_gui_input_text(
                c_text(c"Filters:"),
                filter.add(IM_GUI_TEXT_FILTER_INPUT_BUF),
                (256u64.wrapping_div(1u64) as i32) as u64,
            ) {
                ffi::im_gui_text_filter_build(filter);
            }
            if ffi::im_gui_text_filter_is_active(filter) {
                {
                    let mut i: u64 = 0i32 as u64;
                    while i < view::elements::<24>(variables).len() {
                        {
                            if ffi::im_gui_text_filter_pass_filter(
                                filter,
                                *((view::elements::<24>(variables).get(i)).add(VARIABLE_NAME))
                                    .cast::<Ptr>(),
                            ) {
                                ffi::im_gui_push_id(i as i32);
                                ffi::as_debugger_print_var(
                                    this,
                                    view::elements::<24>(variables).get(i),
                                    *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                );
                                ffi::im_gui_pop_id();
                            }
                        }
                        i = i.wrapping_add(1u64);
                    }
                }
            } else {
                {
                    let mut i_2: u64 = 0i32 as u64;
                    while i_2 < view::elements::<24>(variables).len() {
                        {
                            ffi::im_gui_push_id(i_2 as i32);
                            ffi::as_debugger_print_var(
                                this,
                                view::elements::<24>(variables).get(i_2),
                                *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                            );
                            ffi::im_gui_pop_id();
                        }
                        i_2 = i_2.wrapping_add(1u64);
                    }
                }
            }
            ffi::im_gui_end();
        }
    }
}

// ASDebugger::UpdateGUI
pub(crate) unsafe extern "C" fn as_debugger_update_gui(this: Ptr) -> u32 {
    unsafe {
        let mut action: u32 = NONE;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_size(
                tmp.create(|dst| {
                    ffi::init_im_vec2(dst, 1024.0f32, 768.0f32);
                }),
                IM_GUI_COND_FIRST_USE_EVER as i32,
            );
        }
        crate::gui::controls::begin_window("Angelscript debugger", &crate::globals::SHOW_PERFORMANCE, 0);
        crate::gui::dimgui::format::text(format!(
            "Currently executing {}",
            crate::gui::controls::string(this.add(AS_DEBUGGER_CURRENT_FILE).add(PATH_RESOLVED))
        ));
        if ffi::im_gui_button(c_text(c"Continue")) {
            action = CONTINUE_VALUE;
        }
        ffi::im_gui_same_line();
        if ffi::im_gui_button(c_text(c"Step over")) {
            action = OVER;
        }
        ffi::im_gui_same_line();
        if ffi::im_gui_button(c_text(c"Step into")) {
            action = INTO;
        }
        ffi::im_gui_same_line();
        if ffi::im_gui_button(c_text(c"Step out")) {
            action = LEAVE;
        }
        ffi::im_gui_checkbox(
            c_text(c"Show local variables"),
            this.add(AS_DEBUGGER_SHOW_LOCAL_VARIABLES),
        );
        ffi::im_gui_same_line();
        ffi::im_gui_checkbox(
            c_text(c"Show global variables"),
            this.add(AS_DEBUGGER_SHOW_GLOBAL_VARIABLES),
        );
        ffi::im_gui_same_line();
        ffi::im_gui_checkbox(
            c_text(c"Show stack trace"),
            this.add(AS_DEBUGGER_SHOW_STACK_TRACE),
        );
        let script: Ptr = ffi::script_file_util_get_script_file(this.add(AS_DEBUGGER_CURRENT_FILE));
        let mut file_name: Ptr = ffi::path_get_full_path(script.add(SCRIPT_FILE_FILE_PATH));
        let mut last_slash: i32 = 0i32;
        {
            let mut i: u64 = 0i32 as u64;
            while i < ffi::strlen(file_name) {
                {
                    if ((*(array_element::<1>(file_name, i as isize)).cast::<i8>() as i32)
                        == (92i8 as i32))
                        || ((*(array_element::<1>(file_name, i as isize)).cast::<i8>() as i32)
                            == (47i8 as i32))
                    {
                        last_slash = i as i32;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        file_name = file_name.wrapping_offset(last_slash.wrapping_add(1i32) as isize);
        let script_source: Ptr = script.add(SCRIPT_FILE_UNEXPANDED_CONTENTS);
        let mut start_index: i32 = 0i32;
        let mut end_index: i32 = 0i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_begin_child(
                c_text(c"ASSourceMain"),
                tmp_2.create(|dst| {
                    ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                }),
                false,
                0i32,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_gui_push_style_color(
                IM_GUI_COL_BUTTON as i32,
                tmp_3.create(|dst| {
                    ffi::init_im_vec4(dst, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
                }),
            );
        }
        ffi::im_gui_columns(2i32);
        let mut line_nr: i32 = 1i32;
        let max_line_length: i32 = 255i32;
        let line_storage = std::pin::pin!(Storage::<256>::new(None));
        let line = line_storage.zeroed();
        let breakpoints: Ptr = ffi::as_debugger_get_breakpoints(this, file_name);
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_push_style_var(
                IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN as i32,
                tmp_4.create(|dst| {
                    ffi::init_im_vec2(dst, 0.0f32, 0.5f32);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_push_style_var(
                IM_GUI_STYLE_VAR_FRAME_PADDING as i32,
                tmp_5.create(|dst| {
                    ffi::init_im_vec2(dst, 0.0f32, 0.0f32);
                }),
            );
        }
        while end_index != (view::characters(script_source).len() as i32) {
            {
                end_index = crate::math::scalar::minimum::<u64>(
                    ffi::basic_string_find(script_source, 10i8, start_index as u64),
                    view::characters(script_source).len(),
                ) as i32;
            }
            let copy_length: i32 = {
                crate::math::scalar::minimum::<i32>(
                    max_line_length,
                    end_index.wrapping_sub(start_index),
                )
            };
            ffi::memcpy(
                line,
                (view::characters(script_source).first).wrapping_offset(start_index as isize),
                copy_length as u64,
            );
            *(array_element::<1>(line, copy_length as isize)).cast::<i8>() = 0i8;
            start_index = end_index.wrapping_add(1i32);
            let mut is_breakpoint: bool = false;
            if breakpoints != NULL {
                {
                    let range3: Ptr = breakpoints;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).last);
                    });
                    'cycle_3: while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let breakpoint: i32 = *view::cursor(begin3).cast::<i32>();
                            {
                                if breakpoint == line_nr {
                                    is_breakpoint = true;
                                    break 'cycle_3;
                                }
                            }
                        }
                        view::advance_cursor(begin3, 4);
                    }
                }
            }
            let mut is_current_line: bool = false;
            if line_nr == ffi::as_debugger_get_current_line(this) {
                is_current_line = true;
            }
            if is_current_line {
                if is_breakpoint {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::im_gui_push_style_color(
                            IM_GUI_COL_BUTTON as i32,
                            tmp_9.create(|dst| {
                                ffi::init_im_vec4(dst, 0.8_f32, 0.4_f32, 0.0f32, 0.5f32);
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::im_gui_push_style_color(
                            IM_GUI_COL_BUTTON as i32,
                            tmp_10.create(|dst| {
                                ffi::init_im_vec4(dst, 0.8_f32, 0.8_f32, 0.0f32, 0.5f32);
                            }),
                        );
                    }
                }
                if *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() {
                    ffi::im_gui_set_scroll_here_y();
                    *this.add(AS_DEBUGGER_AUTO_SCROLL).cast::<bool>() = false;
                }
            } else {
                if is_breakpoint {
                    {
                        let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::im_gui_push_style_color(
                            IM_GUI_COL_BUTTON as i32,
                            tmp_11.create(|dst| {
                                ffi::init_im_vec4(dst, 0.8_f32, 0.0f32, 0.0f32, 0.5f32);
                            }),
                        );
                    }
                }
            }
            crate::gui::dimgui::format::text(format!("{}", line_nr));
            ffi::im_gui_next_column();
            ffi::im_gui_push_id(line_nr);
            ffi::im_gui_set_column_offset(1i32.wrapping_neg(), 36_f32);
            if {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_button_ex(
                    line,
                    tmp_12.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            ffi::im_gui_get_window_width() - 36_f32,
                            0i32 as f32,
                        );
                    }),
                    IM_GUI_BUTTON_FLAGS_ALIGN_TEXT_BASE_LINE as i32,
                )
            } {
                ffi::as_debugger_toggle_breakpoint(this, file_name, line_nr);
            }
            ffi::im_gui_next_column();
            ffi::im_gui_pop_id();
            if is_current_line || is_breakpoint {
                ffi::im_gui_pop_style_color();
            }
            line_nr = line_nr.wrapping_add(1i32);
        }
        ffi::im_gui_pop_style_var(2i32);
        ffi::im_gui_pop_style_color();
        ffi::im_gui_end_child();
        ffi::im_gui_end();
        if *this.add(AS_DEBUGGER_SHOW_STACK_TRACE).cast::<bool>() {
            let mut file: Ptr = NULL;
            {
                let mut i_2: u32 = 0i32 as u32;
                while i_2
                    < ffi::as_i_script_context_get_callstack_size(
                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                    )
                {
                    {
                        let line_2: i32 = ffi::as_i_script_context_get_line_number(
                            *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                            i_2,
                            NULL,
                            (&raw mut file).cast::<u8>(),
                        );
                        let line_file_storage = std::pin::pin!(Storage::<4112>::new(None));
                        let line_file = line_file_storage.create(|dst| {
                            ffi::as_module_get_corrected_line(
                                dst,
                                *this.add(AS_DEBUGGER_MODULE).cast::<Ptr>(),
                                line_2,
                            );
                        });
                        crate::gui::dimgui::format::text(format!(
                            "{}:{} {}",
                            crate::gui::controls::string(ffi::path_get_original_path(
                                line_file.add(LINE_FILE_FILE)
                            )),
                            *line_file.add(LINE_FILE_LINE_NUMBER).cast::<u32>(),
                            crate::gui::controls::string(
                                ffi::as_i_script_function_get_declaration(
                                    ffi::as_i_script_context_get_function_2(
                                        *this.add(AS_DEBUGGER_CTX).cast::<Ptr>(),
                                        i_2,
                                    ),
                                )
                            )
                        ));
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
        }
        ffi::as_debugger_variables_menu(
            this,
            c_text(c"Angelscript local variables"),
            ffi::global_local_filter(),
            this.add(AS_DEBUGGER_LOCAL_VARIABLES),
            this.add(AS_DEBUGGER_SHOW_LOCAL_VARIABLES),
        );
        ffi::as_debugger_variables_menu(
            this,
            c_text(c"Angelscript global variables"),
            ffi::global_global_filter(),
            this.add(AS_DEBUGGER_GLOBAL_VARIABLES),
            this.add(AS_DEBUGGER_SHOW_GLOBAL_VARIABLES),
        );
        action
    }
}

// ASDebugger::GetLF
pub(crate) unsafe extern "C" fn as_debugger_get_lf(output: Ptr, this: Ptr, ctx: Ptr) -> Ptr {
    unsafe {
        let mut script_section: Ptr = NULL;
        let line: i32 = ffi::as_i_script_context_get_line_number(
            ctx,
            0i32 as u32,
            NULL,
            (&raw mut script_section).cast::<u8>(),
        );
        ffi::as_module_get_corrected_line(
            output,
            *this.add(AS_DEBUGGER_MODULE).cast::<Ptr>(),
            line,
        );
        output
    }
}

use super::add_on::debugger as base;
crate::class::derived_class!("10ASDebugger", crate::scripting::angelscript::add_on::debugger::INFO; @table 21, {
    let mut methods=base::methods();
    methods[0]=complete as *const ();
    methods[1]=delete as *const ();
    methods[5]=as_debugger_line_callback as *const ();
    methods
});

pub(crate) unsafe extern "C" fn complete(p: Ptr) {
    use view::nodes::{Array, Field, Ordered, Text};
    unsafe {
        view::records::live::VARIABLES.free(p.add(AS_DEBUGGER_GLOBAL_VARIABLES));
        view::records::live::VARIABLES.free(p.add(AS_DEBUGGER_LOCAL_VARIABLES));
        Ordered::<Text, Array<4>>::release(p.add(AS_DEBUGGER_BREAKPOINTS));
        base::complete(p);
    }
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        complete(p);
        view::allocations::delete_scalar::<4344>(p);
    }
}
