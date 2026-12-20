//! Scripting/angelscript/ascontext from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ascontext.cpp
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
#[path = "bindings/ascontext.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view};

pub(crate) const AS_CONTEXT_MODULE: usize = 4488;
const AS_CONTEXT_ANGELSCRIPT_ERROR_STRING: usize = 0;
const AS_CONTEXT_DBG: usize = 48;
const AS_CONTEXT_PROFILER: usize = 4392;
const AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS: usize = 8840;
const AS_CONTEXT_DOCUMENTATION: usize = 8848;
const AS_CONTEXT_GUI: usize = 8880;
const AS_DATA_GUI: usize = 8;
const AS_CONTEXT_MP_CALL_BACKS: usize = 8888;
const AS_CONTEXT_SCENEGRAPH: usize = 8944;
const AS_DATA_SCENEGRAPH: usize = 0;
const AS_CONTEXT_CONTEXT_NAME: usize = 8952;
const AS_CONTEXT_EXPECTED_FUNCTIONS: usize = 8984;
const AS_CONTEXT_CURRENT_SCRIPT: usize = 12064;
const AS_CONTEXT_ONLINE_LISTENERS: usize = 16176;
pub(crate) const AS_CONTEXT_ENGINE: usize = 40;
const AS_CONTEXT_CTX: usize = 32;
const AS_ARG_TYPE: usize = 0;
const AS_ARG_DATA: usize = 8;
const LINE_FILE_LINE_NUMBER: usize = 0;
const AS_ARG_STR_DATA: usize = 16;
const AS_ARG_JSON_DATA: usize = 48;
const PAIR_SECOND: usize = 32;
const AS_EXPECTED_FUNCTION_MANDATORY: usize = 40;
const AS_EXPECTED_FUNCTION_FUNC_PTR: usize = 32;
const AS_EXPECTED_FUNCTION_DEFINITION: usize = 0;
const AS_EXPECTED_FUNCTION_UNLOADED: usize = 41;
const LINE_FILE_FILE: usize = 4;
const AS_EP_ALLOW_MULTILINE_STRINGS: u32 = 6u32;
const AS_EP_ALLOW_UNSAFE_REFERENCES: u32 = 1u32;
const AS_EP_OPTIMIZE_BYTECODE: u32 = 2u32;
const AS_CALL_CDECL: u32 = 0u32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const AS_CHAR: u32 = 0u32;
const AS_BOOL: u32 = 7u32;
const AS_INT: u32 = 1u32;
const AS_UNSIGNED: u32 = 2u32;
const AS_FLOAT: u32 = 3u32;
const AS_DOUBLE: u32 = 4u32;
const AS_ADDRESS: u32 = 5u32;
const AS_OBJECT: u32 = 6u32;
const AS_STRING: u32 = 8u32;
const AS_JSON: u32 = 9u32;
const ERROR: u32 = 16u32;
const AS_EXECUTION_FINISHED: u32 = 0u32;
const AS_EXECUTION_ABORTED: u32 = 2u32;
const AS_EXECUTION_EXCEPTION: u32 = 3u32;
const AS_CONTEXT_NOT_PREPARED: i32 = -4i32;
const AS_EXECUTION_SUSPENDED: u32 = 1u32;
const OK: u32 = 2u32;
const OK_CANCEL: u32 = 1u32;
const FATAL: u32 = 32u32;
const OK_CANCEL_RETRY: u32 = 0u32;
const RETRY: u32 = 0u32;
const AS_INVALID_ARG: i32 = -5i32;
const AS_INVALID_NAME: i32 = -8i32;
const AS_ALREADY_REGISTERED: i32 = -13i32;
const AS_NAME_TAKEN: i32 = -9i32;
const AS_LOWER_ARRAY_DIMENSION_NOT_REGISTERED: i32 = -20i32;
const AS_INVALID_TYPE: i32 = -12i32;
const AS_NOT_SUPPORTED: i32 = -7i32;
const AS_WRONG_CONFIG_GROUP: i32 = -21i32;
const AS_INVALID_DECLARATION: i32 = -10i32;
const AS_WRONG_CALLING_CONV: i32 = -24i32;
const AS_INVALID_OBJECT: i32 = -11i32;
const INFO: u32 = 4u32;

// ASContext::CompileScript
pub(crate) unsafe extern "C" fn as_context_compile_script(this: Ptr, path: Ptr) -> i32 {
    unsafe { ffi::as_module_compile_script(this.add(AS_CONTEXT_MODULE), path) }
}

// ASContext::ASContext
pub(crate) unsafe fn initialize_as_context_as_context(this: Ptr, name: Ptr, as_data: Ptr) {
    unsafe {
        ffi::init_basic_string(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING));
        ffi::init_as_debugger(this.add(AS_CONTEXT_DBG));
        ffi::init_as_profiler(this.add(AS_CONTEXT_PROFILER));
        ffi::init_as_module(this.add(AS_CONTEXT_MODULE));
        *this.add(AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS).cast::<bool>() = false;
        ffi::init_basic_string(this.add(AS_CONTEXT_DOCUMENTATION));
        *this.add(AS_CONTEXT_GUI).cast::<Ptr>() = *as_data.add(AS_DATA_GUI).cast::<Ptr>();
        ffi::init_unordered_map(this.add(AS_CONTEXT_MP_CALL_BACKS));
        *this.add(AS_CONTEXT_SCENEGRAPH).cast::<Ptr>() =
            *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>();
        ffi::init_basic_string_2(this.add(AS_CONTEXT_CONTEXT_NAME), name);
        ffi::init_fixed_array(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS));
        ffi::init_path(this.add(AS_CONTEXT_CURRENT_SCRIPT));
        ffi::init_unordered_map_2(this.add(AS_CONTEXT_ONLINE_LISTENERS));
        *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>() = ffi::as_create_script_engine(23200i32 as u32);
        ffi::as_i_script_engine_set_engine_property(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            AS_EP_ALLOW_MULTILINE_STRINGS,
            true as u64,
        );
        ffi::as_i_script_engine_set_engine_property(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            AS_EP_ALLOW_UNSAFE_REFERENCES,
            true as u64,
        );
        ffi::as_i_script_engine_set_engine_property(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            AS_EP_OPTIMIZE_BYTECODE,
            true as u64,
        );
        // Configure the script engine with all the functions,
        // and variables that the script should be able to use.
        ffi::register_std_string(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>());
        ffi::register_script_array(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(), true);
        // The script compiler will write any compiler messages to the callback.
        {
            let tmp = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_i_script_engine_set_message_callback(
                *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                tmp.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::scripting::angelscript::asfuncs::message_callback as *const ()
                            as Ptr,
                    );
                }),
                this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING),
                AS_CALL_CDECL,
            );
        }
        HostCall::Method(
            crate::scripting::angelscript::add_on::scriptarray::scriptarray::push as *const (),
        )
        .method(this, c"array<T>", c"void push_back(const T&in)", None);
        HostCall::Method(
            crate::scripting::angelscript::add_on::scriptarray::scriptarray::len as *const (),
        )
        .method(this, c"array<T>", c"uint size() const", None);
        ffi::register_script_dictionary(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>());
        ffi::register_std_string_utils(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>());
        ffi::attach_stopwatch(this);
        if *ffi::global_asprofiler_enabled().cast::<bool>() {
            ffi::attach_profiler(this);
        } else {
            ffi::attach_telemetry(this);
        }
        ffi::attach_math_funcs(this);
        ffi::attach3_d_math_funcs(this);
        ffi::register_std_string_extend(this);
        ffi::attach_timer(this);
        ffi::attach_sound(this);
        ffi::attach_particles(this);
        ffi::attach_sky(this);
        ffi::attach_debug_draw(this);
        ffi::attach_decals(this);
        ffi::attach_error(this);
        ffi::attach_log(this);
        ffi::attach_info(this);
        ffi::attach_json(this);
        ffi::attach_config(this);
        ffi::attach_string_util(this);
        ffi::attach_io(this);
        ffi::attach_level_details(this);
        ffi::attach_modding(this);
        ffi::attach_storage(this);
        ffi::attach_debug(this);
        if {
            let tmp_4 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_i_script_engine_register_global_function(
                *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                c_text(c"void Print(string &in)"),
                tmp_4.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::scripting::angelscript::asfuncs::print_string as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
            ) < 0i32
        } {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Registration of Print function failed"),
            );
        }
        ffi::as_context_register_object_type(
            this,
            c_text(c"ASContext"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascontext::as_context_print_global_vars as *const (),
        )
        .method(this, c"ASContext", c"void PrintGlobalVars()", None);
        ffi::as_context_docs_close_brace(this);
        ffi::as_context_register_global_property(this, c_text(c"ASContext context"), this);
        ffi::as_module_attach_to_engine(
            this.add(AS_CONTEXT_MODULE),
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
        );
        ffi::as_module_set_error_string_destination(
            this.add(AS_CONTEXT_MODULE),
            this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING),
        );
        // Create a context that will execute the script.
        *this.add(AS_CONTEXT_CTX).cast::<Ptr>() =
            ffi::as_i_script_engine_create_context(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>());
        if *this.add(AS_CONTEXT_CTX).cast::<Ptr>() == NULL {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Failed to create the context."));
            return;
        }
        ffi::as_i_script_context_set_user_data(
            *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
            this,
            0i32 as u64,
        );
        if *ffi::global_asdebugger_enabled().cast::<bool>() {
            ffi::c_debugger_set_engine(
                this.add(AS_CONTEXT_DBG),
                *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            );
            ffi::as_debugger_set_module(this.add(AS_CONTEXT_DBG), this.add(AS_CONTEXT_MODULE));
            {
                let tmp_6 = std::pin::pin!(Storage::<40>::new(None));
                ffi::as_i_script_context_set_line_callback(
                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                    tmp_6.create(|dst| {
                        crate::scripting::angelscript::callable::virtual_method(
                            dst,
                            crate::scripting::angelscript::callable::DEBUG_LINE,
                        );
                    }),
                    this.add(AS_CONTEXT_DBG),
                    AS_CALL_THISCALL as i32,
                );
            }
        }
        ffi::register_angelscript_context(name, this);
    }
}

// ASContext::run
pub(crate) unsafe extern "C" fn as_context_run(
    this: Ptr,
    func: Ptr,
    args_ptr: Ptr,
    return_val: Ptr,
) {
    unsafe {
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::stack_push(ffi::global_active_context_stack(), tmp_3.put(this));
        }
        ffi::as_i_script_context_push_state(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        let mut r: i32 =
            ffi::as_i_script_context_prepare(*this.add(AS_CONTEXT_CTX).cast::<Ptr>(), func);
        if r < 0i32 {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Failed to prepare the context for function: \x22%s\x22"),
                ffi::as_i_script_function_get_name(func),
            );
        }
        // Set args
        if !args_ptr.is_null() {
            let args: Ptr = args_ptr;
            {
                let mut i: u32 = 0i32 as u32;
                while i < ffi::as_arglist_size(args) {
                    {
                        let type_value: Ptr = (ffi::as_arglist_at(args, i as i32)).add(AS_ARG_TYPE);
                        {
                            match *type_value.cast::<u32>() as i32 {
                                key if key == (AS_CHAR as i32) || key == (AS_BOOL as i32) => {
                                    ffi::as_i_script_context_set_arg_byte(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *(*((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>())
                                        .cast::<u8>(),
                                    );
                                }
                                key if key == (AS_INT as i32) => {
                                    ffi::as_i_script_context_set_arg_d_word(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *(*((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>())
                                        .cast::<u32>(),
                                    );
                                }
                                key if key == (AS_UNSIGNED as i32) => {
                                    ffi::as_i_script_context_set_arg_d_word(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *(*((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>())
                                        .cast::<u32>(),
                                    );
                                }
                                key if key == (AS_FLOAT as i32) => {
                                    ffi::as_i_script_context_set_arg_float(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *(*((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>())
                                        .cast::<f32>(),
                                    );
                                }
                                key if key == (AS_DOUBLE as i32) => {
                                    ffi::as_i_script_context_set_arg_double(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *(*((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>())
                                        .cast::<f64>(),
                                    );
                                }
                                key if key == (AS_ADDRESS as i32) => {
                                    ffi::as_i_script_context_set_arg_address(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>(),
                                    );
                                }
                                key if key == (AS_OBJECT as i32) => {
                                    ffi::as_i_script_context_set_arg_object(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>(),
                                    );
                                }
                                key if key == (AS_STRING as i32) => {
                                    ffi::as_i_script_context_set_arg_object(
                                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                        i,
                                        *((ffi::as_arglist_at(args, i as i32)).add(AS_ARG_DATA))
                                            .cast::<Ptr>(),
                                    );
                                }
                                key if key == (AS_JSON as i32) => {
                                    crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 191)
                                        .bytes(b"Unhandled _as_json case")
                                        .newline();
                                }
                                _ => {}
                            }
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        crate::job::check("a script call");
        ffi::sampler_push_script(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        r = ffi::as_i_script_context_execute(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        ffi::sampler_pop_script();
        if r != (AS_EXECUTION_FINISHED as i32) {
            // The execution didn't finish as we had planned. Determine why.
            if r == (AS_EXECUTION_ABORTED as i32) {
                {
                    crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 204)
                        .bytes(b"The script was aborted before it could finish. Probably it timed out.")
                        .newline();
                }
            } else {
                if r == (AS_EXECUTION_EXCEPTION as i32) {
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 206)
                            .bytes(b"The script ended with an exception.")
                            .newline();
                    }
                    // Write some information about the script exception
                    let func_2: Ptr = ffi::as_i_script_context_get_exception_function(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                    );
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 210)
                            .bytes(b"context: ")
                            .text(this.add(AS_CONTEXT_CONTEXT_NAME))
                            .newline();
                    }
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 211)
                            .bytes(b"func: ")
                            .c_string(ffi::as_i_script_function_get_declaration(func_2))
                            .newline();
                    }
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 212)
                            .bytes(b"modl: ")
                            .c_string(ffi::as_i_script_function_get_module_name(func_2))
                            .newline();
                    }
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 213)
                            .bytes(b"sect: ")
                            .c_string(ffi::as_i_script_function_get_script_section_name(func_2))
                            .newline();
                    }
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 214)
                            .bytes(b"About to get ctx line number")
                            .newline();
                    }
                    let line_num: i32 = ffi::as_i_script_context_get_exception_line_number(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                    );
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 216)
                            .bytes(b"uncorrected line: ")
                            .number((line_num) as i32)
                            .newline();
                    }
                    let corrected_line_storage = std::pin::pin!(Storage::<4112>::new(None));
                    let corrected_line = corrected_line_storage.create(|dst| {
                        ffi::as_module_get_corrected_line(
                            dst,
                            this.add(AS_CONTEXT_MODULE),
                            line_num,
                        );
                    });
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 218)
                            .bytes(b"line: ")
                            .number(
                                (corrected_line.add(LINE_FILE_LINE_NUMBER))
                                    .cast::<u32>()
                                    .read(),
                            )
                            .newline();
                    }
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 219)
                            .bytes(b"desc: ")
                            .c_string(ffi::as_i_script_context_get_exception_string(
                                *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                            ))
                            .newline();
                    }
                } else {
                    if r == AS_CONTEXT_NOT_PREPARED {
                        {
                            crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 221)
                                .bytes(b"Context is not prepared")
                                .newline();
                        }
                    } else {
                        if r != (AS_EXECUTION_SUSPENDED as i32) {
                            {
                                crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 223)
                                    .bytes(b"The script ended for some unforeseen reason (")
                                    .number((r) as i32)
                                    .bytes(b").")
                                    .newline();
                            }
                        }
                    }
                }
            }
        } else {
            if !return_val.is_null() {
                {
                    match *return_val.add(AS_ARG_TYPE).cast::<u32>() as i32 {
                        key if key == (AS_CHAR as i32) || key == (AS_BOOL as i32) => {
                            *(*return_val.add(AS_ARG_DATA).cast::<Ptr>()).cast::<u8>() =
                                ffi::as_i_script_context_get_return_byte(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_INT as i32) => {
                            *(*return_val.add(AS_ARG_DATA).cast::<Ptr>()).cast::<u32>() =
                                ffi::as_i_script_context_get_return_d_word(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_UNSIGNED as i32) => {
                            *(*return_val.add(AS_ARG_DATA).cast::<Ptr>()).cast::<u32>() =
                                ffi::as_i_script_context_get_return_d_word(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_FLOAT as i32) => {
                            *(*return_val.add(AS_ARG_DATA).cast::<Ptr>()).cast::<f32>() =
                                ffi::as_i_script_context_get_return_float(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_DOUBLE as i32) => {
                            *(*return_val.add(AS_ARG_DATA).cast::<Ptr>()).cast::<f64>() =
                                ffi::as_i_script_context_get_return_double(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_ADDRESS as i32) => {
                            *return_val.add(AS_ARG_DATA).cast::<Ptr>() =
                                ffi::as_i_script_context_get_return_address(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_OBJECT as i32) => {
                            *return_val.add(AS_ARG_DATA).cast::<Ptr>() =
                                ffi::as_i_script_context_get_return_object(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                );
                        }
                        key if key == (AS_STRING as i32) => {
                            ffi::basic_string_assign(
                                return_val.add(AS_ARG_STR_DATA),
                                ffi::as_i_script_context_get_return_object(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                ),
                            );
                        }
                        key if key == (AS_JSON as i32) => {
                            ffi::simple_json_wrapper_assign(
                                return_val.add(AS_ARG_JSON_DATA),
                                ffi::as_i_script_context_get_return_object(
                                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                                ),
                            );
                        }
                        _ => {
                            ffi::display_error(
                                c_text(c"Error"),
                                c_text(c"Angelscript function has unknown return type"),
                            );
                        }
                    }
                }
            }
        }
        ffi::as_i_script_context_pop_state(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        ffi::stack_pop(ffi::global_active_context_stack());
    }
}

// (anonymous namespace)::OnlineListeningContexts
pub(crate) unsafe extern "C" fn anonymous_namespace_online_listening_contexts() -> Ptr {
    unsafe {
        static ONCE_CONTEXTS: OnceValue<8> = OnceValue::new(None);
        let contexts = ONCE_CONTEXTS.get(|dst| {
            *dst.cast::<Ptr>() = ffi::new_vector();
        });
        let contexts = *contexts.cast::<Ptr>();
        contexts
    }
}

// (anonymous namespace)::IsOnlineListening
pub(crate) unsafe extern "C" fn anonymous_namespace_is_online_listening(mut context: Ptr) -> bool {
    unsafe {
        let contexts: Ptr = ffi::anonymous_namespace_online_listening_contexts();
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(tmp_3.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(contexts).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(contexts).last);
                    }),
                    (&raw mut context).cast::<u8>(),
                );
            })) != view::cursor(tmp_4.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(contexts).last);
            }))
        }
    }
}

// ASContext::ListenOnline
pub(crate) unsafe extern "C" fn as_context_listen_online(
    this: Ptr,
    channel: Ptr,
    function: Ptr,
) -> bool {
    unsafe {
        let decl_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let decl = decl_storage.create(|dst| {
            ffi::init_basic_string_3(dst, function);
        });
        if ffi::basic_string_find(decl, 40i8) == 18446744073709551615u64 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    decl,
                    tmp_2.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp.create(|dst| {
                                ffi::std_add(dst, c_text(c"void "), decl);
                            }),
                            c_text(c"(int, const string &in)"),
                        );
                    }),
                );
            }
        }
        let handle: i32 = ffi::as_context_register_expected_function(this, decl, false);
        ffi::as_context_load_expected_functions(this);
        if !ffi::as_context_has_function(this, handle) {
            {
                crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 287)
                    .bytes(b"Online_Listen(\x22")
                    .text(channel)
                    .bytes(b"\x22): this script has no \x22")
                    .text(decl)
                    .bytes(b"\x22")
                    .newline();
            }
            return false;
        }
        *(ffi::unordered_map_at(this.add(AS_CONTEXT_ONLINE_LISTENERS), channel)).cast::<i32>() =
            handle;
        if !ffi::anonymous_namespace_is_online_listening(this) {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back(
                    ffi::anonymous_namespace_online_listening_contexts(),
                    tmp_4.put(this),
                );
            }
        }
        true
    }
}

// ASContext::StopListeningOnline
pub(crate) unsafe extern "C" fn as_context_stop_listening_online(this: Ptr, channel: Ptr) {
    unsafe {
        ffi::unordered_map_erase(this.add(AS_CONTEXT_ONLINE_LISTENERS), channel);
    }
}

// ASContext::DeliverOnlineMessage
pub(crate) unsafe extern "C" fn as_context_deliver_online_message(
    mut from: i32,
    channel: Ptr,
    text: Ptr,
) {
    unsafe {
        let contexts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let contexts = contexts_storage.create(|dst| {
            ffi::init_vector(dst, ffi::anonymous_namespace_online_listening_contexts());
        });
        {
            let range1: Ptr = contexts;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let context: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if !ffi::anonymous_namespace_is_online_listening(context) {
                            break 'body_1;
                        }
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = found_storage.create(|dst| {
                            ffi::unordered_map_find(
                                dst,
                                context.add(AS_CONTEXT_ONLINE_LISTENERS),
                                channel,
                            );
                        });
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_equal(
                                found,
                                tmp.create(|dst| {
                                    ffi::unordered_map_end(
                                        dst,
                                        context.add(AS_CONTEXT_ONLINE_LISTENERS),
                                    );
                                }),
                            ) || !(ffi::as_context_has_function(
                                context,
                                *ffi::node_iterator_get(found).add(PAIR_SECOND).cast::<i32>(),
                            ))
                        } {
                            break 'body_1;
                        }
                        let args_storage =
                            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                        let args = args_storage.create(|dst| {
                            ffi::init_as_arglist(dst);
                        });
                        ffi::as_arglist_add(args, (&raw mut from).cast::<u8>());
                        let text_arg_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let text_arg = text_arg_storage.create(|dst| {
                            ffi::init_basic_string_3(dst, text);
                        });
                        ffi::as_arglist_add_string(args, text_arg);
                        ffi::as_context_call_script_function(
                            context,
                            *ffi::node_iterator_get(found).add(PAIR_SECOND).cast::<i32>(),
                            args,
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// ASContext::~ASContext
#[unsafe(export_name = "_ZN9ASContextD1Ev")]
pub(crate) unsafe extern "C" fn destroy_as_context_as_context(this: Ptr) {
    unsafe {
        crate::script_state::forget_layout(this.add(AS_CONTEXT_MODULE));
        {
            let contexts: Ptr = ffi::anonymous_namespace_online_listening_contexts();
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                tmp_8.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        contexts,
                        tmp_5.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_4.create(|dst| {
                                    ffi::std_remove(
                                        dst,
                                        tmp.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(contexts).first,
                                            );
                                        }),
                                        tmp_2.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(contexts).last,
                                            );
                                        }),
                                        tmp_3.put(this),
                                    );
                                }),
                            );
                        }),
                        tmp_7.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_6.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(contexts).last);
                                }),
                            );
                        }),
                    );
                });
            }
        }
        if *ffi::global_asdebugger_enabled().cast::<bool>() {
            ffi::as_debugger_remove_context(this);
        }
        if *ffi::global_asprofiler_enabled().cast::<bool>() {
            ffi::as_profiler_remove_context(this);
        }
        ffi::deregister_angelscript_context(this);
        ffi::basic_string_clear(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING));
        // Saved native values and reconstructed handles belong to this engine.
        ffi::as_module_clear_saved_vars(this.add(AS_CONTEXT_MODULE));
        // We must release the contexts when no longer using them
        ffi::as_i_script_context_release(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        // Release the engine
        ffi::as_i_script_engine_shut_down_and_release(*this.add(AS_CONTEXT_ENGINE).cast::<Ptr>());

        // VM-backed objects were cleared while the engine was still alive.
        // The remaining members own containers, strings, and debug state.
        use view::nodes::{Int, Pair, Text};
        Pair::<Text, Int>::HASH_ACCESS.release(this.add(AS_CONTEXT_ONLINE_LISTENERS));
        for i in (0..EXPECTED_CAPACITY).rev() {
            let record = expected_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), i);
            crate::text::destroy(record.add(AS_EXPECTED_FUNCTION_DEFINITION));
        }
        crate::text::destroy(this.add(AS_CONTEXT_CONTEXT_NAME));
        Pair::<Int, Int>::HASH_ACCESS.release(this.add(AS_CONTEXT_MP_CALL_BACKS));
        crate::text::destroy(this.add(AS_CONTEXT_DOCUMENTATION));
        super::asmodule::release_module(this.add(AS_CONTEXT_MODULE));
        super::asprofiler::destroy_as_profiler_as_profiler(this.add(AS_CONTEXT_PROFILER));
        super::asdebugger::complete(this.add(AS_CONTEXT_DBG));
        crate::text::destroy(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING));
    }
}

// ASContext::LoadScript
pub(crate) unsafe extern "C" fn as_context_load_script(this: Ptr, path: Ptr) -> bool {
    unsafe {
        // Compile the script code
        let r: i32 = ffi::as_context_compile_script(this, path);
        if r < 0i32 {
            ffi::display_format_error(
                OK,
                true,
                c_text(c"Error"),
                c_text(c"Could not compile script: %s"),
                ffi::path_get_full_path(path),
            );
            return false;
        }
        if (ffi::as_context_load_expected_functions(this) as i32) == (false as i32) {
            let ss_storage =
                std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
            let ss = ss_storage.create(|dst| {
                ffi::init_basic_stringstream(dst);
            });
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS)) {
                    {
                        if *((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_MANDATORY))
                        .cast::<bool>()
                            && (*((ffi::fixed_array_at(
                                this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                i as u64,
                            ))
                            .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
                            .cast::<Ptr>()
                                == NULL)
                        {
                            ffi::basic_ostream_append(
                                ffi::std_append(
                                    ss.add(16),
                                    (ffi::fixed_array_at(
                                        this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                        i as u64,
                                    ))
                                    .add(AS_EXPECTED_FUNCTION_DEFINITION),
                                ),
                                ffi::pointer_std_endl(),
                            );
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_format_error_2(
                    OK_CANCEL,
                    true,
                    c_text(c"Error"),
                    c_text(c"Could not initialize script %s, missing expected functions:\x0a%s"),
                    ffi::path_get_full_path(path),
                    view::characters(tmp.create(|dst| {
                        ffi::basic_stringstream_str(dst, ss);
                    }))
                    .first,
                );
            }
            return false;
        }
        if false {
            {
                let tmp_2 = std::pin::pin!(Storage::<40>::new(None));
                ffi::as_i_script_context_set_line_callback(
                    *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                    tmp_2.create(|dst| {
                        crate::scripting::angelscript::callable::global(
                            dst,
                            crate::scripting::angelscript::ascontext::debug_line_callback
                                as *const () as Ptr,
                        );
                    }),
                    this.add(AS_CONTEXT_MODULE),
                    AS_CALL_CDECL as i32,
                );
            }
        }
        ffi::path_assign(this.add(AS_CONTEXT_CURRENT_SCRIPT), path);
        if *ffi::global_asdebugger_enabled().cast::<bool>() {
            ffi::as_debugger_add_context(this);
        }
        if *ffi::global_asprofiler_enabled().cast::<bool>() {
            ffi::as_profiler_add_context(this);
            ffi::as_profiler_set_context(this.add(AS_CONTEXT_PROFILER), this);
        }
        true
    }
}

// ASContext::Reload
pub(crate) unsafe extern "C" fn as_context_reload(this: Ptr) -> bool {
    unsafe {
        let _p399 = crate::graphics::frame_timers::zone(c"Live update check");
        if ffi::as_module_source_changed(this.add(AS_CONTEXT_MODULE)) {
            ffi::as_module_recompile(this.add(AS_CONTEXT_MODULE));
            if (ffi::as_context_load_expected_functions(this) as i32) == (false as i32) {
                let ss_storage =
                    std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                let ss = ss_storage.create(|dst| {
                    ffi::init_basic_stringstream(dst);
                });
                {
                    let mut i: u32 = 0i32 as u32;
                    while (i as u64)
                        < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS))
                    {
                        {
                            if *((ffi::fixed_array_at(
                                this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                i as u64,
                            ))
                            .add(AS_EXPECTED_FUNCTION_MANDATORY))
                            .cast::<bool>()
                                && (*((ffi::fixed_array_at(
                                    this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                    i as u64,
                                ))
                                .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
                                .cast::<Ptr>()
                                    == NULL)
                            {
                                ffi::basic_ostream_append(
                                    ffi::std_append(
                                        ss.add(16),
                                        (ffi::fixed_array_at(
                                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                            i as u64,
                                        ))
                                        .add(AS_EXPECTED_FUNCTION_DEFINITION),
                                    ),
                                    ffi::pointer_std_endl(),
                                );
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::display_format_error(
                        OK_CANCEL,
                        true,
                        c_text(c"Error"),
                        c_text(c"Could not fully reload script, missing expected functions:\x0a%s"),
                        view::characters(tmp.create(|dst| {
                            ffi::basic_stringstream_str(dst, ss);
                        }))
                        .first,
                    );
                }
                return false;
            }
            true
        } else {
            false
        }
    }
}

// ASContext::LoadExpectedFunctions
pub(crate) unsafe extern "C" fn as_context_load_expected_functions(this: Ptr) -> bool {
    unsafe {
        let mut ok: bool = true;
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS)) {
                {
                    let func: Ptr = ffi::as_module_get_function_id(
                        this.add(AS_CONTEXT_MODULE),
                        (ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), i as u64))
                            .add(AS_EXPECTED_FUNCTION_DEFINITION),
                    );
                    *((ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), i as u64))
                        .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
                    .cast::<Ptr>() = NULL;
                    *((ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), i as u64))
                        .add(AS_EXPECTED_FUNCTION_UNLOADED))
                    .cast::<bool>() = false;
                    if !func.is_null() {
                        *((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
                        .cast::<Ptr>() = func;
                    } else {
                        if *((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_MANDATORY))
                        .cast::<bool>()
                        {
                            {
                                crate::logging::Line::new(FATAL, b"as", b"ascontext.cpp", 428)
                                    .bytes(b"Could not load mandatory function ")
                                    .text(
                                        (ffi::fixed_array_at(
                                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                            i as u64,
                                        ))
                                        .add(AS_EXPECTED_FUNCTION_DEFINITION),
                                    )
                                    .newline();
                            }
                            ok = false;
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ok
    }
}

// ASContext::HasFunction
pub(crate) unsafe extern "C" fn as_context_has_function(this: Ptr, handle: i32) -> bool {
    unsafe {
        if handle < 0i32 {
            return false;
        }
        !(*((ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
            .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
        .cast::<Ptr>())
        .is_null()
    }
}

// ASContext::CallScriptFunction
pub(crate) unsafe extern "C" fn as_context_call_script_function(
    this: Ptr,
    handle: i32,
    args: Ptr,
    return_val: Ptr,
) -> bool {
    unsafe {
        if handle >= 0i32 {
            let func: Ptr =
                *((ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
                    .add(AS_EXPECTED_FUNCTION_FUNC_PTR))
                .cast::<Ptr>();
            let definition: Ptr =
                (ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
                    .add(AS_EXPECTED_FUNCTION_DEFINITION);
            if !func.is_null() {
                ffi::as_profiler_call_script_function(
                    this.add(AS_CONTEXT_PROFILER),
                    view::characters(definition).first,
                );
                ffi::as_context_run(this, func, args, return_val);
                ffi::as_profiler_leave_script_function(this.add(AS_CONTEXT_PROFILER));
                true
            } else {
                if *((ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
                    .add(AS_EXPECTED_FUNCTION_UNLOADED))
                .cast::<bool>()
                {
                    {
                        crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 454)
                            .bytes(b"Expected function ")
                            .text(
                                (ffi::fixed_array_at(
                                    this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                    handle as u64,
                                ))
                                .add(AS_EXPECTED_FUNCTION_DEFINITION),
                            )
                            .bytes(b" was not pre-loaded.")
                            .newline();
                    }
                }
                false
            }
        } else {
            {
                crate::logging::Line::new(FATAL, b"as", b"ascontext.cpp", 459)
                    .bytes(b"Invalid handle")
                    .newline();
            }
            false
        }
    }
}

// ASContext::HasFunction
pub(crate) unsafe extern "C" fn as_context_has_function_2(
    this: Ptr,
    function_definition: Ptr,
) -> bool {
    unsafe {
        let func: Ptr =
            ffi::as_module_get_function_id(this.add(AS_CONTEXT_MODULE), function_definition);
        func != NULL
    }
}

// ASContext::CallScriptFunction
pub(crate) unsafe extern "C" fn as_context_call_script_function_2(
    this: Ptr,
    function_name: Ptr,
    args: Ptr,
    return_val: Ptr,
    fail_message: bool,
) -> bool {
    unsafe {
        // Find the function id for the function we want to execute.
        let func: Ptr = ffi::as_module_get_function_id(this.add(AS_CONTEXT_MODULE), function_name);
        if func.is_null() {
            if fail_message {
                let response: u32 = {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::display_error_2(
                        c_text(c"Error"),
                        view::characters(tmp_4.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_2.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                tmp.create(|dst| {
                                                    ffi::std_add(
                                                        dst,
                                                        c_text(c"Function: "),
                                                        function_name,
                                                    );
                                                }),
                                                c_text(c" not found in file: \x22"),
                                            );
                                        }),
                                        ffi::path_get_full_path(ffi::as_module_get_script_path(
                                            this.add(AS_CONTEXT_MODULE),
                                        )),
                                    );
                                }),
                                c_text(c"\x22."),
                            );
                        }))
                        .first,
                        OK_CANCEL_RETRY,
                    )
                };
                if (response as i32) == (RETRY as i32) {
                    if ffi::as_module_source_changed(this.add(AS_CONTEXT_MODULE)) {
                        while (ffi::as_context_reload(this) as i32) == (false as i32) {}
                        return ffi::as_context_call_script_function_2(
                            this,
                            function_name,
                            args,
                            return_val,
                            fail_message,
                        );
                    }
                }
            }
            return false;
        }
        ffi::as_context_run(this, func, args, return_val);
        true
    }
}

// ASContext::Execute
pub(crate) unsafe extern "C" fn as_context_execute(this: Ptr, code: Ptr, new_context: bool) {
    unsafe {
        if new_context {
            ffi::execute_string(
                *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                view::characters(code).first,
                ffi::as_module_get_internal_script_module(this.add(AS_CONTEXT_MODULE)),
                NULL,
            );
        } else {
            ffi::execute_string(
                *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                view::characters(code).first,
                ffi::as_module_get_internal_script_module(this.add(AS_CONTEXT_MODULE)),
                *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
            );
        }
    }
}

// ASContext::RegisterGlobalFunction
pub(crate) unsafe extern "C" fn as_context_register_global_function(
    this: Ptr,
    declaration: Ptr,
    func_pointer: Ptr,
    callconv: u32,
    comment: Ptr,
) {
    unsafe {
        ffi::basic_string_clear(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING));
        let r: i32 = ffi::as_i_script_engine_register_global_function(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            declaration,
            func_pointer,
            callconv,
        );
        if r < 0i32 {
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Error registering function: \x22%s\x22\x0a%s"),
                declaration,
                view::characters(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING)).first,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"%s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"%s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterGlobalFunctionThis
pub(crate) unsafe extern "C" fn as_context_register_global_function_this(
    this: Ptr,
    declaration: Ptr,
    func_pointer: Ptr,
    callconv: u32,
    ptr_2: Ptr,
    comment: Ptr,
) {
    unsafe {
        ffi::basic_string_clear(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING));
        let r: i32 = ffi::as_i_script_engine_register_global_function_2(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            declaration,
            func_pointer,
            callconv,
            ptr_2,
        );
        if r < 0i32 {
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Error registering function: \x22%s\x22\x0a%s"),
                declaration,
                view::characters(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING)).first,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"%s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"%s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterGlobalProperty
pub(crate) unsafe extern "C" fn as_context_register_global_property(
    this: Ptr,
    declaration: Ptr,
    pointer: Ptr,
    comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_global_property(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            declaration,
            pointer,
        );
        if r < 0i32 {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Error registering property: \x22%s\x22"),
                declaration,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"%s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"%s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterObjectType
pub(crate) unsafe extern "C" fn as_context_register_object_type(
    this: Ptr,
    obj: Ptr,
    byte_size: i32,
    flags: u32,
    comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_object_type(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            obj,
            byte_size,
            flags,
        );
        if r < 0i32 {
            let mut error: Ptr = NULL;
            {
                match r {
                    key if key == (AS_INVALID_ARG) => {
                        error = c_text(c"asINVALID_ARG");
                    }
                    key if key == (AS_INVALID_NAME) => {
                        error = c_text(c"asINVALID_NAME");
                    }
                    key if key == (AS_ALREADY_REGISTERED) => {
                        error = c_text(c"asALREADY_REGISTERED");
                    }
                    key if key == (AS_NAME_TAKEN) => {
                        error = c_text(c"asNAME_TAKEN");
                    }
                    key if key == (AS_LOWER_ARRAY_DIMENSION_NOT_REGISTERED) => {
                        error = c_text(c"asLOWER_ARRAY_DIMENSION_NOT_REGISTERED");
                    }
                    key if key == (AS_INVALID_TYPE) => {
                        error = c_text(c"asINVALID_TYPE");
                    }
                    key if key == (AS_NOT_SUPPORTED) => {
                        error = c_text(c"asNOT_SUPPORTED");
                    }
                    _ => {}
                }
            }
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Error registering type \x22%s\x22 %s"),
                obj,
                error,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"class %s { // %s\x0a"),
                obj,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"class %s {\x0a"), obj);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::ExportDocs
pub(crate) unsafe extern "C" fn as_context_export_docs(this: Ptr, path: Ptr) {
    unsafe {
        let file: Ptr = ffi::my_fopen(path, c_text(c"w"));
        if !file.is_null() {
            ffi::fprintf(file, c_text(c"//Mandatory functions in script\x0a"));
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS)) {
                    {
                        if *((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_MANDATORY))
                        .cast::<bool>()
                        {
                            ffi::fprintf_2(
                                file,
                                c_text(c"%s\x0a"),
                                view::characters(
                                    (ffi::fixed_array_at(
                                        this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                        i as u64,
                                    ))
                                    .add(AS_EXPECTED_FUNCTION_DEFINITION),
                                )
                                .first,
                            );
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            ffi::fprintf(file, c_text(c"\x0a//Optional functions in script\x0a"));
            {
                let mut i_2: u32 = 0i32 as u32;
                while (i_2 as u64) < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS))
                {
                    {
                        if (*((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i_2 as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_MANDATORY))
                        .cast::<bool>() as i32)
                            == (false as i32)
                        {
                            ffi::fprintf_2(
                                file,
                                c_text(c"%s\x0a"),
                                view::characters(
                                    (ffi::fixed_array_at(
                                        this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                        i_2 as u64,
                                    ))
                                    .add(AS_EXPECTED_FUNCTION_DEFINITION),
                                )
                                .first,
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
            ffi::fprintf(file, c_text(c"\x0a//Interface\x0a"));
            ffi::fwrite(
                view::characters(this.add(AS_CONTEXT_DOCUMENTATION)).first,
                1u64,
                view::characters(this.add(AS_CONTEXT_DOCUMENTATION)).len(),
                file,
            );
            ffi::fclose(file);
        }
    }
}

// ASContext::RegisterFuncdef
pub(crate) unsafe extern "C" fn as_context_register_funcdef(
    this: Ptr,
    declaration: Ptr,
    comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_funcdef(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            declaration,
        );
        if r < 0i32 {
            let mut error: Ptr = NULL;
            {
                match r {
                    key if key == (AS_WRONG_CONFIG_GROUP) => {
                        error = c_text(c"asWRONG_CONFIG_GROUP");
                    }
                    key if key == (AS_NOT_SUPPORTED) => {
                        error = c_text(c"asNOT_SUPPORTED");
                    }
                    key if key == (AS_INVALID_TYPE) => {
                        error = c_text(c"asINVALID_TYPE");
                    }
                    key if key == (AS_INVALID_DECLARATION) => {
                        error = c_text(c"asINVALID_DECLARATION");
                    }
                    key if key == (AS_NAME_TAKEN) => {
                        error = c_text(c"asNAME_TAKEN");
                    }
                    key if key == (AS_WRONG_CALLING_CONV) => {
                        error = c_text(c"asWRONG_CALLING_CONV");
                    }
                    _ => {}
                }
            }
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Error registering funcdef of \x22%s\x22 %s"),
                declaration,
                error,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"    %s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"    %s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterObjectMethod
pub(crate) unsafe extern "C" fn as_context_register_object_method(
    this: Ptr,
    obj: Ptr,
    declaration: Ptr,
    func_pointer: Ptr,
    call_conv: u32,
    comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_object_method(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            obj,
            declaration,
            func_pointer,
            call_conv,
        );
        if r < 0i32 {
            let mut error: Ptr = NULL;
            {
                match r {
                    key if key == (AS_WRONG_CONFIG_GROUP) => {
                        error = c_text(c"asWRONG_CONFIG_GROUP");
                    }
                    key if key == (AS_NOT_SUPPORTED) => {
                        error = c_text(c"asNOT_SUPPORTED");
                    }
                    key if key == (AS_INVALID_TYPE) => {
                        error = c_text(c"asINVALID_TYPE");
                    }
                    key if key == (AS_INVALID_DECLARATION) => {
                        error = c_text(c"asINVALID_DECLARATION");
                    }
                    key if key == (AS_NAME_TAKEN) => {
                        error = c_text(c"asNAME_TAKEN");
                    }
                    key if key == (AS_WRONG_CALLING_CONV) => {
                        error = c_text(c"asWRONG_CALLING_CONV");
                    }
                    _ => {}
                }
            }
            ffi::fatal_error_4(
                c_text(c"Error"),
                c_text(c"Error registering method of \x22%s\x22 \x22%s\x22 %s"),
                obj,
                declaration,
                error,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"    %s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"    %s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterObjectProperty
pub(crate) unsafe extern "C" fn as_context_register_object_property(
    this: Ptr,
    obj: Ptr,
    declaration: Ptr,
    byte_offset: i32,
    _comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_object_property(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            obj,
            declaration,
            byte_offset,
        );
        if r < 0i32 {
            let mut error: Ptr = NULL;
            {
                match r {
                    key if key == (AS_WRONG_CONFIG_GROUP) => {
                        error = c_text(c"asWRONG_CONFIG_GROUP");
                    }
                    key if key == (AS_INVALID_OBJECT) => {
                        error = c_text(c"asINVALID_OBJECT");
                    }
                    key if key == (AS_INVALID_TYPE) => {
                        error = c_text(c"asINVALID_TYPE");
                    }
                    key if key == (AS_INVALID_DECLARATION) => {
                        error = c_text(c"asINVALID_DECLARATION");
                    }
                    key if key == (AS_NAME_TAKEN) => {
                        error = c_text(c"asNAME_TAKEN");
                    }
                    _ => {}
                }
            }
            ffi::fatal_error_4(
                c_text(c"Error"),
                c_text(c"Error registering property of \x22%s\x22 \x22%s\x22 %s"),
                obj,
                declaration,
                error,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        ffi::format_string_2(doc_buf, buf_size, c_text(c"    %s;\x0a"), declaration);
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterObjectBehaviour
pub(crate) unsafe extern "C" fn as_context_register_object_behaviour(
    this: Ptr,
    obj: Ptr,
    behaviour: u32,
    declaration: Ptr,
    func_pointer: Ptr,
    call_conv: u32,
    comment: Ptr,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_object_behaviour(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            obj,
            behaviour,
            declaration,
            func_pointer,
            call_conv,
        );
        if r < 0i32 {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"Error registering object behaviour: \x22%s\x22"),
                obj,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        if !comment.is_null() {
            ffi::format_string(
                doc_buf,
                buf_size,
                c_text(c"    %s; // %s\x0a"),
                declaration,
                comment,
            );
        } else {
            ffi::format_string_2(doc_buf, buf_size, c_text(c"    %s;\x0a"), declaration);
        }
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterExpectedFunction
pub(crate) unsafe extern "C" fn as_context_register_expected_function(
    this: Ptr,
    function_decl: Ptr,
    mandatory: bool,
) -> i32 {
    unsafe {
        // First check to see if we already have this function registered.
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < ffi::fixed_array_size(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS)) {
                {
                    if ffi::std_equal(
                        (ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), i as u64))
                            .add(AS_EXPECTED_FUNCTION_DEFINITION),
                        function_decl,
                    ) {
                        if (*((ffi::fixed_array_at(
                            this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                            i as u64,
                        ))
                        .add(AS_EXPECTED_FUNCTION_MANDATORY))
                        .cast::<bool>() as i32)
                            == (false as i32)
                        {
                            *((ffi::fixed_array_at(
                                this.add(AS_CONTEXT_EXPECTED_FUNCTIONS),
                                i as u64,
                            ))
                            .add(AS_EXPECTED_FUNCTION_MANDATORY))
                            .cast::<bool>() = mandatory;
                        }
                        return i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        let f_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_as_expected_function)));
        let f = f_storage.create(|dst| {
            ffi::init_as_expected_function(dst);
        });
        ffi::basic_string_assign(f.add(AS_EXPECTED_FUNCTION_DEFINITION), function_decl);
        *f.add(AS_EXPECTED_FUNCTION_MANDATORY).cast::<bool>() = mandatory;
        *f.add(AS_EXPECTED_FUNCTION_FUNC_PTR).cast::<Ptr>() = NULL;
        *f.add(AS_EXPECTED_FUNCTION_UNLOADED).cast::<bool>() = true;
        let id: i32 = ffi::fixed_array_push_back(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), f);
        if id >= 0i32 {
            id
        } else {
            {
                crate::logging::Line::new(FATAL, b"as", b"ascontext.cpp", 747)
                    .bytes(b"Not enough slots for external functions")
                    .newline();
            }
            1i32.wrapping_neg()
        }
    }
}

// ASContext::ResetGlobals
pub(crate) unsafe extern "C" fn as_context_reset_globals(this: Ptr) {
    unsafe {
        ffi::as_module_reset_globals(this.add(AS_CONTEXT_MODULE));
    }
}

// ASContext::PrintGlobalVars
pub(crate) unsafe extern "C" fn as_context_print_global_vars(this: Ptr) {
    unsafe {
        ffi::as_module_print_global_vars(this.add(AS_CONTEXT_MODULE));
    }
}

// ASContext::SaveGlobalVars
pub(crate) unsafe extern "C" fn as_context_save_global_vars(this: Ptr) {
    unsafe {
        ffi::as_module_save_global_vars(this.add(AS_CONTEXT_MODULE));
    }
}

// ASContext::LoadGlobalVars
pub(crate) unsafe extern "C" fn as_context_load_global_vars(this: Ptr) {
    unsafe {
        ffi::as_module_load_global_vars(this.add(AS_CONTEXT_MODULE));
    }
}

// ASContext::GetVarPtr
pub(crate) unsafe extern "C" fn as_context_get_var_ptr(this: Ptr, name: Ptr) -> Ptr {
    unsafe { ffi::as_module_get_var_ptr(this.add(AS_CONTEXT_MODULE), name) }
}

// ASContext::GetCallstack
pub(crate) unsafe extern "C" fn as_context_get_callstack(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        // Show the call stack
        {
            let mut n: u32 = 0i32 as u32;
            while n < ffi::as_i_script_context_get_callstack_size(
                *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
            ) {
                {
                    let mut func: Ptr = NULL;
                    let mut script_section: Ptr = NULL;
                    let mut line: i32 = 0i32;
                    let mut column: i32 = 0i32;
                    func = ffi::as_i_script_context_get_function(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                        n,
                    );
                    line = ffi::as_i_script_context_get_line_number(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                        n,
                        (&raw mut column).cast::<u8>(),
                        (&raw mut script_section).cast::<u8>(),
                    );
                    let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
                    let lf = lf_storage.create(|dst| {
                        ffi::as_module_get_corrected_line(dst, this.add(AS_CONTEXT_MODULE), line);
                    });
                    ffi::std_append_2(
                        ffi::std_append_2(
                            ffi::std_append_2(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append_2(
                                        ffi::append_9(oss, lf.add(LINE_FILE_FILE)),
                                        c_text(c" line "),
                                    ),
                                    *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>(),
                                ),
                                c_text(c" \x22"),
                            ),
                            ffi::as_i_script_function_get_declaration(func),
                        ),
                        c_text(c"\x22\x0a"),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        ffi::basic_ostringstream_str(output, oss);
        output
    }
}

// ASContext::DumpCallstack
pub(crate) unsafe extern "C" fn as_context_dump_callstack(this: Ptr, out_value: Ptr) {
    unsafe {
        ffi::as_module_log_global_vars(this.add(AS_CONTEXT_MODULE));
        let sz: u32 =
            ffi::as_i_script_context_get_callstack_size(*this.add(AS_CONTEXT_CTX).cast::<Ptr>());
        {
            let mut n: u32 = 0i32 as u32;
            while n < sz {
                {
                    let mut func: Ptr = NULL;
                    let mut script_section: Ptr = NULL;
                    let mut line: i32 = 0i32;
                    let mut column: i32 = 0i32;
                    func = ffi::as_i_script_context_get_function(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                        n,
                    );
                    line = ffi::as_i_script_context_get_line_number(
                        *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
                        n,
                        (&raw mut column).cast::<u8>(),
                        (&raw mut script_section).cast::<u8>(),
                    );
                    let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
                    let lf = lf_storage.create(|dst| {
                        ffi::as_module_get_corrected_line(dst, this.add(AS_CONTEXT_MODULE), line);
                    });
                    ffi::std_append_2(
                        ffi::std_append_2(
                            ffi::std_append_2(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append_2(
                                        ffi::append_9(out_value, lf.add(LINE_FILE_FILE)),
                                        c_text(c" line "),
                                    ),
                                    *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>(),
                                ),
                                c_text(c" \x22"),
                            ),
                            ffi::as_i_script_function_get_declaration(func),
                        ),
                        c_text(c"\x22\x0a"),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// ASContext::RegisterEnum
pub(crate) unsafe extern "C" fn as_context_register_enum(this: Ptr, declaration: Ptr) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_enum(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            declaration,
        );
        if r < 0i32 {
            ffi::fatal_error_3(
                c_text(c"Error"),
                c_text(c"Error registering enum: \x22%s\x22\x0a%s"),
                declaration,
                view::characters(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING)).first,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        ffi::format_string_2(doc_buf, buf_size, c_text(c"enum %s {\x0a"), declaration);
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::RegisterEnumValue
pub(crate) unsafe extern "C" fn as_context_register_enum_value(
    this: Ptr,
    enum_declaration: Ptr,
    enum_val_string: Ptr,
    enum_val: i32,
) {
    unsafe {
        let r: i32 = ffi::as_i_script_engine_register_enum_value(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            enum_declaration,
            enum_val_string,
            enum_val,
        );
        if r < 0i32 {
            ffi::fatal_error_4(
                c_text(c"Error"),
                c_text(c"Error registering enum: \x22%s::%s\x22\x0a%s"),
                enum_declaration,
                enum_val_string,
                view::characters(this.add(AS_CONTEXT_ANGELSCRIPT_ERROR_STRING)).first,
            );
        }
        let buf_size: i32 = 512i32;
        let doc_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let doc_buf = doc_buf_storage.zeroed();
        ffi::format_string_3(
            doc_buf,
            buf_size,
            c_text(c"    %s = %d,\x0a"),
            enum_val_string,
            enum_val,
        );
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), doc_buf);
    }
}

// ASContext::TypeExists
pub(crate) unsafe extern "C" fn as_context_type_exists(this: Ptr, decl: Ptr) -> bool {
    unsafe {
        ffi::as_i_script_engine_get_type_id_by_decl(
            *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
            view::characters(decl).first,
        ) >= 0i32
    }
}

// ASContext::DocsCloseBrace
pub(crate) unsafe extern "C" fn as_context_docs_close_brace(this: Ptr) {
    unsafe {
        ffi::basic_string_add_assign(this.add(AS_CONTEXT_DOCUMENTATION), c_text(c"};\x0a"));
    }
}

// ASContext::ActivateKeyboardEvents
pub(crate) unsafe extern "C" fn as_context_activate_keyboard_events(this: Ptr) {
    unsafe {
        *this.add(AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS).cast::<bool>() = true;
    }
}

// ASContext::DeactivateKeyboardEvents
pub(crate) unsafe extern "C" fn as_context_deactivate_keyboard_events(this: Ptr) {
    unsafe {
        *this.add(AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS).cast::<bool>() = false;
    }
}

// DebugLineCallback
pub(crate) unsafe extern "C" fn debug_line_callback(ctx: Ptr, asmod: Ptr) {
    unsafe {
        let mut script_section: Ptr = NULL;
        let line: i32 = ffi::as_i_script_context_get_line_number(
            ctx,
            0i32 as u32,
            NULL,
            (&raw mut script_section).cast::<u8>(),
        );
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            ffi::as_module_get_corrected_line(dst, asmod, line);
        });
        ffi::format_string_4(
            ffi::global_debug_line_info(),
            512i32,
            c_text(c"Executing line %d in %s\x0a"),
            *lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>(),
            ffi::path_get_full_path(lf.add(LINE_FILE_FILE)),
        );
    }
}

// ASContext::GetCallFile
pub(crate) unsafe extern "C" fn as_context_get_call_file(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut script_section: Ptr = NULL;
        let mut line: i32 = 0i32;
        let mut column: i32 = 0i32;
        line = ffi::as_i_script_context_get_line_number(
            *this.add(AS_CONTEXT_CTX).cast::<Ptr>(),
            0i32 as u32,
            (&raw mut column).cast::<u8>(),
            (&raw mut script_section).cast::<u8>(),
        );
        let lf_storage = std::pin::pin!(Storage::<4112>::new(None));
        let lf = lf_storage.create(|dst| {
            ffi::as_module_get_corrected_line(dst, this.add(AS_CONTEXT_MODULE), line);
        });
        // LineFile stores the number first. Reverse the fields for the
        // debugger's (Path, int) result. Copy the fixed buffers as raw bytes.
        std::ptr::copy_nonoverlapping(lf.add(LINE_FILE_FILE), output, 4108);
        output
            .add(4108)
            .cast::<i32>()
            .write(lf.add(LINE_FILE_LINE_NUMBER).cast::<u32>().read() as i32);
        output
    }
}

// ASContext::GetASFunctionNameFromMPState
pub(crate) unsafe extern "C" fn as_context_get_as_function_name_from_mp_state(
    output: Ptr,
    this: Ptr,
    mut state: u32,
) -> Ptr {
    unsafe {
        if ffi::as_context_has_function(
            this,
            *(ffi::unordered_map_at_2(
                this.add(AS_CONTEXT_MP_CALL_BACKS),
                (&raw mut state).cast::<u8>(),
            ))
            .cast::<i32>(),
        ) {
            let handle: i32 = *(ffi::unordered_map_at_2(
                this.add(AS_CONTEXT_MP_CALL_BACKS),
                (&raw mut state).cast::<u8>(),
            ))
            .cast::<i32>();
            ffi::init_basic_string_3(
                output,
                (ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
                    .add(AS_EXPECTED_FUNCTION_DEFINITION),
            );
            return output;
        }
        ffi::init_basic_string_2(output, c_text(c""));
        output
    }
}

// ASContext::RegisterMPStateCallback
pub(crate) unsafe extern "C" fn as_context_register_mp_state_callback(
    this: Ptr,
    mut state: u32,
    callback_function: Ptr,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                tmp.create(|dst| {
                    ffi::unordered_map_find_2(
                        dst,
                        this.add(AS_CONTEXT_MP_CALL_BACKS),
                        (&raw mut state).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_2(dst, this.add(AS_CONTEXT_MP_CALL_BACKS));
                }),
            )
        } {
            return;
        }
        let handle: i32 =
            ffi::as_context_register_expected_function(this, callback_function, false);
        let func: Ptr = ffi::as_module_get_function_id(
            this.add(AS_CONTEXT_MODULE),
            (ffi::fixed_array_at(this.add(AS_CONTEXT_EXPECTED_FUNCTIONS), handle as u64))
                .add(AS_EXPECTED_FUNCTION_DEFINITION),
        );
        if func != NULL {
            *(ffi::unordered_map_at_2(
                this.add(AS_CONTEXT_MP_CALL_BACKS),
                (&raw mut state).cast::<u8>(),
            ))
            .cast::<i32>() = handle;
            {
                crate::logging::Line::new(INFO, b"as", b"ascontext.cpp", 893)
                    .bytes(b" STATE: ")
                    .number((state) as u32)
                    .bytes(b" is now connected to ")
                    .text(callback_function)
                    .bytes(b" via expected function handle: ")
                    .number((handle) as i32)
                    .newline();
            }
            ffi::as_context_load_expected_functions(this);
        } else {
            {
                crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 896)
                    .bytes(b"FAILED TO BIND YOUR STATE: ")
                    .number((state) as u32)
                    .bytes(b" TO ")
                    .text(callback_function)
                    .bytes(b". CHECK DEFINITION OF FUNCTION AND SCOPE OF CONTEXT")
                    .newline();
            }
        }
    }
}

// ASContext::CallMPCallBack
pub(crate) unsafe extern "C" fn as_context_call_mp_call_back(
    this: Ptr,
    mut state: u32,
    data: Ptr,
) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                tmp.create(|dst| {
                    ffi::unordered_map_find_2(
                        dst,
                        this.add(AS_CONTEXT_MP_CALL_BACKS),
                        (&raw mut state).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_2(dst, this.add(AS_CONTEXT_MP_CALL_BACKS));
                }),
            )
        } {
            if ffi::as_context_has_function(
                this,
                *(ffi::unordered_map_at_2(
                    this.add(AS_CONTEXT_MP_CALL_BACKS),
                    (&raw mut state).cast::<u8>(),
                ))
                .cast::<i32>(),
            ) {
                let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                let args = args_storage.create(|dst| {
                    ffi::init_as_arglist(dst);
                });
                let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
                    *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                    ffi::as_i_script_engine_get_type_id_by_decl(
                        *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                        c_text(c"array<uint8>"),
                    ),
                );
                let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
                ffi::c_script_array_reserve(array, view::elements::<1>(data).len() as u32);
                {
                    let range3: Ptr = data;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<1>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<1>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let i: Ptr = view::cursor(begin3);
                            {
                                ffi::c_script_array_insert_last(array, i);
                            }
                        }
                        view::advance_cursor(begin3, 1);
                    }
                }
                ffi::as_arglist_add_address(args, array);
                ffi::as_context_call_script_function(
                    this,
                    *(ffi::unordered_map_at_2(
                        this.add(AS_CONTEXT_MP_CALL_BACKS),
                        (&raw mut state).cast::<u8>(),
                    ))
                    .cast::<i32>(),
                    args,
                );
                ffi::c_script_array_release(array);
                return true;
            } else {
                {
                    crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 919)
                        .pointer((this) as *mut u8)
                        .bytes(b" Failed to call function, state does not have a binded function. Handle ID: ")
                        .number((ffi::unordered_map_at_2(this.add(AS_CONTEXT_MP_CALL_BACKS), (&raw mut state).cast::<u8>())).cast::<i32>().read())
                        .newline();
                }
                return false;
            }
            return false;
        }
        false
    }
}

// ASContext::CallMPCallBack
pub(crate) unsafe extern "C" fn as_context_call_mp_call_back_2(
    this: Ptr,
    mut state: u32,
    data: Ptr,
) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                tmp.create(|dst| {
                    ffi::unordered_map_find_2(
                        dst,
                        this.add(AS_CONTEXT_MP_CALL_BACKS),
                        (&raw mut state).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::unordered_map_end_2(dst, this.add(AS_CONTEXT_MP_CALL_BACKS));
                }),
            )
        } {
            if ffi::as_context_has_function(
                this,
                *(ffi::unordered_map_at_2(
                    this.add(AS_CONTEXT_MP_CALL_BACKS),
                    (&raw mut state).cast::<u8>(),
                ))
                .cast::<i32>(),
            ) {
                let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                let args = args_storage.create(|dst| {
                    ffi::init_as_arglist(dst);
                });
                let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
                    *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                    ffi::as_i_script_engine_get_type_id_by_decl(
                        *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>(),
                        c_text(c"array<uint>"),
                    ),
                );
                let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
                ffi::c_script_array_reserve(array, view::elements::<4>(data).len() as u32);
                {
                    let range3: Ptr = data;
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
                            let i: Ptr = view::cursor(begin3);
                            {
                                ffi::c_script_array_insert_last(array, i);
                            }
                        }
                        view::advance_cursor(begin3, 4);
                    }
                }
                ffi::as_arglist_add_address(args, array);
                ffi::as_context_call_script_function(
                    this,
                    *(ffi::unordered_map_at_2(
                        this.add(AS_CONTEXT_MP_CALL_BACKS),
                        (&raw mut state).cast::<u8>(),
                    ))
                    .cast::<i32>(),
                    args,
                );
                ffi::c_script_array_release(array);
                return true;
            } else {
                {
                    crate::logging::Line::new(ERROR, b"as", b"ascontext.cpp", 950)
                        .pointer((this) as *mut u8)
                        .bytes(b" Failed to call function, state does not have a binded function. Handle ID: ")
                        .number((ffi::unordered_map_at_2(this.add(AS_CONTEXT_MP_CALL_BACKS), (&raw mut state).cast::<u8>())).cast::<i32>().read())
                        .newline();
                }
                return false;
            }
            {
                crate::logging::Line::new(INFO, b"as", b"ascontext.cpp", 953)
                    .bytes(b"MPCALLBACKS are aware of:")
                    .number((state) as u32)
                    .bytes(b" but not ASCONTEXT")
                    .newline();
            }
            return false;
        }
        {
            crate::logging::Line::new(INFO, b"as", b"ascontext.cpp", 956)
                .bytes(b"MPCALLBACKS are NOT aware of:")
                .number((state) as u32)
                .newline();
        }
        false
    }
}

// ASContext::GetEngine
pub(crate) unsafe extern "C" fn as_context_get_engine(this: Ptr) -> Ptr {
    unsafe { *this.add(AS_CONTEXT_ENGINE).cast::<Ptr>() }
}

// Scripts register up to 64 expected functions. All string owners must
// exist from construction (including unused slots) because the
// context destructor visits the complete inline array.
const EXPECTED_CAPACITY: u64 = 64;
const EXPECTED_STRIDE: usize = 48;

pub(crate) unsafe extern "C" fn initialize_expected(this: Ptr) {
    unsafe {
        this.cast::<u64>().write(0);
        for index in 0..EXPECTED_CAPACITY {
            ffi::init_as_expected_function(expected_at(this, index));
        }
    }
}

pub(crate) unsafe extern "C" fn expected_count(this: Ptr) -> u64 {
    unsafe { this.cast::<u64>().read() }
}

pub(crate) unsafe extern "C" fn expected_at(this: Ptr, index: u64) -> Ptr {
    unsafe {
        debug_assert!(index < EXPECTED_CAPACITY);
        this.add(size_of::<u64>() + index as usize * EXPECTED_STRIDE)
    }
}

pub(crate) unsafe extern "C" fn push_expected(this: Ptr, source: Ptr) -> i32 {
    unsafe {
        let index = expected_count(this);
        if index >= EXPECTED_CAPACITY {
            return -1;
        }
        let entry = expected_at(this, index);
        crate::text::assign(
            entry.add(AS_EXPECTED_FUNCTION_DEFINITION),
            source.add(AS_EXPECTED_FUNCTION_DEFINITION),
        );
        entry
            .add(AS_EXPECTED_FUNCTION_FUNC_PTR)
            .cast::<Ptr>()
            .write(
                source
                    .add(AS_EXPECTED_FUNCTION_FUNC_PTR)
                    .cast::<Ptr>()
                    .read(),
            );
        for offset in [
            AS_EXPECTED_FUNCTION_MANDATORY,
            AS_EXPECTED_FUNCTION_UNLOADED,
        ] {
            entry.add(offset).write(source.add(offset).read());
        }
        this.cast::<u64>().write(index + 1);
        index as i32
    }
}
