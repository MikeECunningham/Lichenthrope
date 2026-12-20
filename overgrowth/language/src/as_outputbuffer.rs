//! Altered Rust implementation of AngelScript 2.32 as_outputbuffer.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
#![allow(
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_imports,
    unused_parens,
    unused_variables,
    unused_assignments,
    unused_must_use,
    path_statements
)]
use super::*;
const AS_C_OUTPUT_BUFFER_MESSAGES: usize = 0;
const MESSAGE_T_SECTION: usize = 0;
const AS_S_MESSAGE_INFO_SECTION: usize = 0;
const AS_S_MESSAGE_INFO_ROW: usize = 8;
const MESSAGE_T_ROW: usize = 24;
const AS_S_MESSAGE_INFO_COL: usize = 12;
const MESSAGE_T_COL: usize = 28;
const AS_S_MESSAGE_INFO_TYPE: usize = 16;
const MESSAGE_T_TYPE: usize = 32;
const MESSAGE_T_MSG: usize = 40;
const AS_S_MESSAGE_INFO_MESSAGE: usize = 24;
const AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV: usize = 12;
const ICC_THISCALL: u32 = 6u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvS0_P26asSSystemFunctionInterfaceP17asCScriptFunction"]
        pub(super) fn as_c_script_engine_call_object_method(
            object: Ptr,
            a0: Ptr,
            a1: Ptr,
            a2: Ptr,
            a3: Ptr,
        );
    }
}
// asCOutputBuffer::~asCOutputBuffer
unsafe extern "C" fn destroy_as_c_output_buffer_as_c_output_buffer(this: Ptr) {
    unsafe {
        self::as_c_output_buffer_clear(this);
    }
}

// asCOutputBuffer::Clear
#[unsafe(export_name = "_ZN15asCOutputBuffer5ClearEv")]
pub(crate) unsafe extern "C" fn as_c_output_buffer_clear(this: Ptr) {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OUTPUT_BUFFER_MESSAGES))) {
                {
                    if (!(*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                        .cast::<Ptr>())
                    .is_null())
                    {
                        {
                            let mut tmp: Ptr = *(array::Array::<Ptr>::at(
                                this.add(AS_C_OUTPUT_BUFFER_MESSAGES),
                                n,
                            ))
                            .cast::<Ptr>();
                            super::records::drop_message(
                                *(array::Array::<Ptr>::at(
                                    this.add(AS_C_OUTPUT_BUFFER_MESSAGES),
                                    n,
                                ))
                                .cast::<Ptr>(),
                            );
                            as_memory::release(tmp);
                        }
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), (0i32 as u32));
    }
}

// asCOutputBuffer::Callback
#[unsafe(export_name = "_ZN15asCOutputBuffer8CallbackEP14asSMessageInfo")]
pub(super) unsafe extern "C" fn as_c_output_buffer_callback(this: Ptr, mut msg: Ptr) {
    unsafe {
        let mut msg_info: Ptr = {
            let placement = as_memory::allocate(64u64);
            super::records::init_message(placement);
            placement
        };
        if msg_info.is_null() {
            return;
        }
        super::as_string::assign_c(
            msg_info.add(MESSAGE_T_SECTION),
            *msg.add(AS_S_MESSAGE_INFO_SECTION).cast::<Ptr>(),
        );
        *msg_info.add(MESSAGE_T_ROW).cast::<i32>() = *msg.add(AS_S_MESSAGE_INFO_ROW).cast::<i32>();
        *msg_info.add(MESSAGE_T_COL).cast::<i32>() = *msg.add(AS_S_MESSAGE_INFO_COL).cast::<i32>();
        *msg_info.add(MESSAGE_T_TYPE).cast::<u32>() =
            *msg.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>();
        super::as_string::assign_c(
            msg_info.add(MESSAGE_T_MSG),
            *msg.add(AS_S_MESSAGE_INFO_MESSAGE).cast::<Ptr>(),
        );
        array::Array::<Ptr>::push_last(
            this.add(AS_C_OUTPUT_BUFFER_MESSAGES),
            (&raw mut msg_info).cast::<u8>(),
        );
    }
}

// asCOutputBuffer::Append
#[unsafe(export_name = "_ZN15asCOutputBuffer6AppendERS_")]
pub(crate) unsafe extern "C" fn as_c_output_buffer_append(this: Ptr, mut in_value: Ptr) {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(in_value.add(AS_C_OUTPUT_BUFFER_MESSAGES))) {
                {
                    array::Array::<Ptr>::push_last(
                        this.add(AS_C_OUTPUT_BUFFER_MESSAGES),
                        array::Array::<Ptr>::at(in_value.add(AS_C_OUTPUT_BUFFER_MESSAGES), n),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(in_value.add(AS_C_OUTPUT_BUFFER_MESSAGES), (0i32 as u32));
    }
}

// asCOutputBuffer::SendToCallback
#[unsafe(export_name = "_ZN15asCOutputBuffer14SendToCallbackEP15asCScriptEngineP26asSSystemFunctionInterfacePv")]
pub(crate) unsafe extern "C" fn as_c_output_buffer_send_to_callback(
    this: Ptr,
    mut engine: Ptr,
    mut func: Ptr,
    mut obj: Ptr,
) {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_OUTPUT_BUFFER_MESSAGES))) {
                {
                    let mut msg_storage = std::pin::pin!(Storage::<32>::new(None));
                    let msg = msg_storage.create(|dst| {
                        zero_bytes(dst, 32);
                    });
                    *msg.add(AS_S_MESSAGE_INFO_SECTION).cast::<Ptr>() = super::as_string::address(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                            .cast::<Ptr>())
                        .add(MESSAGE_T_SECTION),
                    );
                    *msg.add(AS_S_MESSAGE_INFO_ROW).cast::<i32>() =
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                            .cast::<Ptr>())
                        .add(MESSAGE_T_ROW))
                        .cast::<i32>();
                    *msg.add(AS_S_MESSAGE_INFO_COL).cast::<i32>() =
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                            .cast::<Ptr>())
                        .add(MESSAGE_T_COL))
                        .cast::<i32>();
                    *msg.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>() =
                        *((*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                            .cast::<Ptr>())
                        .add(MESSAGE_T_TYPE))
                        .cast::<u32>();
                    *msg.add(AS_S_MESSAGE_INFO_MESSAGE).cast::<Ptr>() = super::as_string::address(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_OUTPUT_BUFFER_MESSAGES), n))
                            .cast::<Ptr>())
                        .add(MESSAGE_T_MSG),
                    );
                    if ((*func
                        .add(AS_S_SYSTEM_FUNCTION_INTERFACE_CALL_CONV)
                        .cast::<u32>() as i32)
                        < (ICC_THISCALL as i32))
                    {
                        super::as_scriptengine::as_c_script_engine_call_global_function(
                            engine,
                            msg,
                            obj,
                            func,
                            null_mut::<u8>(),
                        );
                    } else {
                        ffi::as_c_script_engine_call_object_method(
                            engine,
                            obj,
                            msg,
                            func,
                            null_mut::<u8>(),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        self::as_c_output_buffer_clear(this);
    }
}

// asCOutputBuffer member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN15asCOutputBufferD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_output_buffer(this: Ptr) {
    unsafe {
        destroy_as_c_output_buffer_as_c_output_buffer(this);
        super::array::Array::<Ptr>::destroy(this);
    }
}
#[unsafe(export_name = "_ZN15asCOutputBufferD2Ev")]
unsafe extern "C" fn base_dispose_as_c_output_buffer(this: Ptr) {
    unsafe { dispose_as_c_output_buffer(this) }
}
