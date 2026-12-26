//! Register AngelScript 2.32 native functions on x86-64 SysV. Altered
//! from as_callfunc.cpp. Copyright (c) 2003–2017 Andreas Jonsson, see LICENSE.
use super::{Ptr, sdk::*};
use std::mem::{MaybeUninit, align_of, size_of};

// SysV passes this aggregate by value on the stack. asSFuncPtr can have
// padding and never-initialized union bytes. Only the detector reads it.
#[repr(C)]
pub(super) struct Function([MaybeUninit<u64>; 5]);
const _: () =
    assert!(size_of::<Function>() == CALLBACK_SIZE && align_of::<Function>() == CALLBACK_ALIGN);

const UNSUPPORTED: i32 = -7;
const BAD_ARG: i32 = -5;
const WRONG_CONVENTION: i32 = -24;

// Public convention numbers in angelscript.h differ from the internal
// dispatch numbers. For methods, bit zero of the Itanium member pointer
// selects a vtable offset. The second word adjusts the receiver.
#[unsafe(export_name = "_Z23DetectCallingConventionbRK10asSFuncPtriPvP26asSSystemFunctionInterface")]
pub(super) unsafe extern "C-unwind" fn detect(
    method: bool,
    callback: *const Function,
    convention: i32,
    auxiliary: Ptr,
    native: Ptr,
) -> i32 {
    unsafe {
        // The SDK provides a fresh descriptor, or a debugger descriptor
        // without parameters. Clear all registration flags before reuse.
        native.write_bytes(0, NATIVE_BYTES);
        let data = callback.cast_mut().cast::<u8>();
        let address = field::<usize>(data, CALLBACK_DATA);
        native.add(FUNCTION).cast::<usize>().write(address);
        if address != 0 {
            let valid = match field::<u8>(data, CALLBACK_FLAG) {
                1 => convention == 6,
                2 => !matches!(convention, 2 | 3 | 6..=8),
                3 => matches!(convention, 2 | 3 | 7 | 8),
                _ => true,
            };
            if !valid {
                return WRONG_CONVENTION;
            }
        }
        let code: u32 = match (method, convention) {
            (false, 0) => 2,
            (false, 1) => 4,
            (true, 4) => 10,
            (true, 5) => 12,
            (_, 6) => {
                native.add(AUXILIARY).cast::<Ptr>().write(auxiliary);
                if method { 14 } else { 0 }
            }
            (false, 2) | (true, 3 | 7 | 8) => {
                if convention == 3 {
                    if !auxiliary.is_null() {
                        return BAD_ARG;
                    }
                } else {
                    if auxiliary.is_null() {
                        return BAD_ARG;
                    }
                    native.add(AUXILIARY).cast::<Ptr>().write(auxiliary);
                }
                let base = field::<usize>(data, CALLBACK_DATA + 8) as i32;
                native.add(ADJUST).cast::<i32>().write(base);
                let kind = match convention {
                    7 => 16,
                    8 => 20,
                    _ => 6,
                };
                kind + 2 * (address as u32 & 1)
            }
            _ => return UNSUPPORTED,
        };
        native.add(CONVENTION).cast::<u32>().write(code);
        0
    }
}

use super::metadata::Type;

unsafe extern "C-unwind" {
    fn lich_as_grow_cleanup(table: Ptr, count: u32);
    fn lich_as_registration_error(f: Ptr, ty: Ptr, engine: Ptr, kind: i32);
}

#[repr(C)]
pub(super) struct Cleanup {
    pub ty: Ptr,
    pub operation: i16,
    pub offset: i16,
}
const RELEASE_REF: i16 = 0;
const FREE_VALUE: i16 = 1;
const DESTROY_VALUE: i16 = 2;

unsafe fn cleanup(native: Ptr, ty: Ptr, operation: i16, offset: u32) {
    unsafe {
        let table = native.add(CLEANUP);
        let n = field::<u32>(table, LENGTH);
        if n >= field::<u32>(table, CAPACITY) {
            lich_as_grow_cleanup(table, n.saturating_mul(2).max(1));
            if n >= field::<u32>(table, CAPACITY) {
                return;
            }
        }
        field::<Ptr>(table, DATA)
            .cast::<Cleanup>()
            .add(n as usize)
            .write(Cleanup {
                ty,
                operation,
                offset: offset as i16,
            });
        table.add(LENGTH).cast::<u32>().write(n + 1);
    }
}

const KNOWN: u32 = APP_CLASS | APP_ARRAY | APP_FLOAT | APP_PRIMITIVE;
const LANES: u32 = CLASS_INTS | CLASS_FLOATS;

// Classification and cleanup must agree about who owns an argument's
// backing storage. Win64 passes aggregates by reference except exact
// 1/2/4/8-byte values, which occupy one integer slot.
pub(super) fn indirect_value(bytes: u32) -> bool {
    if cfg!(windows) {
        !matches!(bytes, 1 | 2 | 4 | 8)
    } else {
        bytes > 16
    }
}

unsafe fn result(f: Ptr, native: Ptr, engine: Ptr) {
    unsafe {
        let desc = f.add(RESULT);
        let ty = Type::read(desc);
        let flags = ty.flags;
        let words = ty.size.div_ceil(4);
        // The script may use a hidden return pointer even when the native
        // ABI returns an aggregate entirely in integer or SSE registers.
        let (memory, size, float) = if ty.reference || ty.handle {
            (false, 2, false)
        } else if flags & (REF | VALUE | LIST) != 0 {
            if flags & KNOWN == 0 {
                lich_as_registration_error(f, desc, engine, 0);
                return;
            }
            if flags & APP_ARRAY != 0
                || (flags & APP_CLASS != 0 && (indirect_value(ty.size) || flags & COMPLEX != 0))
            {
                (true, 2, false)
            } else if flags & APP_CLASS != 0 {
                if flags & LANES == 0 {
                    lich_as_registration_error(f, desc, engine, 1);
                }
                (false, words, !cfg!(windows) && flags & CLASS_FLOATS != 0)
            } else {
                (
                    false,
                    words,
                    flags & APP_PRIMITIVE == 0 && flags & APP_FLOAT != 0,
                )
            }
        } else {
            let words = match words {
                1 | 2 | 4 => words,
                _ => 0,
            };
            (
                false,
                words,
                matches!(ty.token, FLOAT | DOUBLE) && ty.info.is_null(),
            )
        };
        native.add(MEMORY).cast::<bool>().write(memory);
        native.add(RETURN_WORDS).cast::<u32>().write(size);
        native.add(FLOAT_RESULT).cast::<bool>().write(float);
    }
}

unsafe fn arguments(f: Ptr, native: Ptr, engine: Ptr, generic: bool) {
    unsafe {
        let (types, count) = array(f, PARAMETERS);
        let (automatic, handles) = array(native, AUTO_HANDLES);
        native.add(CLEANUP + LENGTH).cast::<u32>().write(0);
        let mut by_value = false;
        let mut offset = 0;
        for i in 0..count {
            let desc = types.add(i as usize * TYPE_BYTES);
            let ty = Type::read(desc);
            let flags = ty.flags;
            let value = !ty.reference && !ty.handle && flags & (VALUE | REF | LIST) != 0;
            if !generic && value && !by_value {
                // The SDK diagnoses the first by-value argument only.
                by_value = true;
                if flags & KNOWN == 0 {
                    lich_as_registration_error(f, desc, engine, 2);
                }
                if flags & (COMPLEX | APP_PRIMITIVE | APP_FLOAT | LANES) == 0 {
                    lich_as_registration_error(f, desc, engine, 3);
                }
            }
            let behavior = if flags & FUNCDEF != 0 {
                engine.add(FUNCTION_BEHAVIOURS)
            } else {
                ty.info
            };
            if generic && ty.object_result() && (flags & FUNCDEF != 0 || flags & REF != 0) {
                if flags & FUNCDEF != 0 || field::<i32>(ty.info, RELEASE) != 0 {
                    cleanup(native, behavior, RELEASE_REF, offset);
                }
            } else if value && (generic || flags & COMPLEX != 0 || indirect_value(ty.size)) {
                let op = if field::<i32>(ty.info, DESTRUCT) != 0 {
                    DESTROY_VALUE
                } else {
                    FREE_VALUE
                };
                cleanup(native, behavior, op, offset);
            }
            if !generic && i < handles && automatic.cast::<bool>().add(i as usize).read() {
                cleanup(native, behavior, RELEASE_REF, offset);
            }
            offset += ty.stack_words();
        }
        native.add(PARAM_SIZE).cast::<u32>().write(offset);
        if !generic {
            native.add(OBJECT_ARGUMENT).cast::<bool>().write(by_value);
        }
    }
}

#[unsafe(export_name = "_Z28PrepareSystemFunctionGenericP17asCScriptFunctionP26asSSystemFunctionInterfaceP15asCScriptEngine")]
unsafe extern "C-unwind" fn prepare_generic(f: Ptr, native: Ptr, engine: Ptr) -> i32 {
    unsafe {
        lichenthrope_language::binding::reset(engine, field(f, ID));
        lichenthrope_language::binding::invalidate(native.cast());
        arguments(f, native, engine, true);
    }
    0
}

#[unsafe(export_name = "_Z21PrepareSystemFunctionP17asCScriptFunctionP26asSSystemFunctionInterfaceP15asCScriptEngine")]
unsafe extern "C-unwind" fn prepare_native(f: Ptr, native: Ptr, engine: Ptr) -> i32 {
    unsafe {
        lichenthrope_language::binding::reset(engine, field(f, ID));
        lichenthrope_language::binding::invalidate(native.cast());
        result(f, native, engine);
        arguments(f, native, engine, false);
    }
    0
}
