//! Public host-to-script arguments. Altered from AngelScript 2.32
//! as_context.cpp. Copyright (c) 2003–2017 Andreas Jonsson, see LICENSE.
use super::{NULL, Ptr, Registers, context::PREPARED, host::*, metadata::Type, sdk::*, signals};

const ERROR: i32 = 7;
const NOT_PREPARED: i32 = -4;
const BAD_INDEX: i32 = -5;
const BAD_TYPE: i32 = -12;

// A prepared method reserves a receiver pointer before the hidden result
// pointer, then the visible arguments. Each offset is in 32-bit words.
// Native references may be 64 bits at an unaligned address.
struct Argument {
    dest: Ptr,
    ty: Type,
}

unsafe fn frame(c: Ptr) -> Ptr {
    unsafe { (*c.add(REGS).cast::<Registers>()).frame.cast() }
}

unsafe fn locate(c: Ptr, index: u32) -> Result<Argument, i32> {
    unsafe {
        if signals::state(c) != PREPARED {
            return Err(NOT_PREPARED);
        }
        let func: Ptr = field(c, INITIAL);
        let (parameters, count) = array(func, PARAMETERS);
        if index >= count {
            return Err(BAD_INDEX);
        }
        let mut words = usize::from(!field::<Ptr>(func, OWNER).is_null()) * 2
            + usize::from(field::<i32>(c, RESULT_SIZE) != 0) * 2;
        let mut param = parameters;
        for _ in 0..index {
            words += Type::read(param).stack_words() as usize;
            param = param.add(TYPE_BYTES);
        }
        Ok(Argument {
            dest: frame(c).add(words * 4),
            ty: Type::read(param),
        })
    }
}

unsafe fn rejected(c: Ptr, error: i32) -> i32 {
    if error != NOT_PREPARED {
        unsafe { signals::set_state(c, ERROR) };
    }
    error
}

#[unsafe(export_name = "_ZN10asCContext15GetAddressOfArgEj")]
pub(super) unsafe extern "C" fn address(c: Ptr, index: u32) -> Ptr {
    unsafe { locate(c, index).map_or(NULL, |arg| arg.dest) }
}

#[unsafe(export_name = "_ZN10asCContext9SetObjectEPv")]
pub(super) unsafe extern "C" fn receiver(c: Ptr, obj: Ptr) -> i32 {
    unsafe {
        if signals::state(c) != PREPARED {
            return NOT_PREPARED;
        }
        let func: Ptr = field(c, INITIAL);
        let owner: Ptr = field(func, OWNER);
        if owner.is_null() {
            return rejected(c, -1);
        }
        frame(c).cast::<Ptr>().write_unaligned(obj);
        if !obj.is_null() && field::<u32>(owner, FLAGS) & SCRIPT_OBJECT != 0 {
            lich_as_retain(obj);
        }
        0
    }
}

unsafe fn assign(c: Ptr, index: u32, write: impl FnOnce(Argument) -> bool) -> i32 {
    unsafe {
        let arg = match locate(c, index) {
            Ok(arg) => arg,
            Err(code) => return rejected(c, code),
        };
        if write(arg) { 0 } else { rejected(c, BAD_TYPE) }
    }
}

// Preserve AngelScript's distinct validation rules: the narrow integral
// setters test exact storage size, the remaining setters test stack size.
macro_rules! scalar {
    ($name:ident,$symbol:literal,$type:ty,$width:expr) => {
        #[unsafe(export_name=$symbol)]
        pub(super) unsafe extern "C" fn $name(c: Ptr, index: u32, value: $type) -> i32 {
            unsafe {
                assign(c, index, |arg| {
                    let ty = arg.ty;
                    if ty.reference || ty.object_or_function() || !($width)(ty) {
                        return false;
                    }
                    arg.dest.cast::<$type>().write_unaligned(value);
                    true
                })
            }
        }
    };
}
scalar!(set_byte, "_ZN10asCContext10SetArgByteEjh", u8, |t: Type| t
    .size
    == 1);
scalar!(
    set_word,
    "_ZN10asCContext10SetArgWordEjt",
    u16,
    |t: Type| t.size == 2
);
scalar!(
    set_dword,
    "_ZN10asCContext11SetArgDWordEjj",
    u32,
    |t: Type| t.size == 4
);
scalar!(
    set_qword,
    "_ZN10asCContext11SetArgQWordEjm",
    u64,
    |t: Type| t.stack_words() == 2
);
scalar!(
    set_float,
    "_ZN10asCContext11SetArgFloatEjf",
    f32,
    |t: Type| t.stack_words() == 1
);
scalar!(
    set_double,
    "_ZN10asCContext12SetArgDoubleEjd",
    f64,
    |t: Type| t.stack_words() == 2
);

#[unsafe(export_name = "_ZN10asCContext13SetArgAddressEjPv")]
pub(super) unsafe extern "C" fn set_address(c: Ptr, index: u32, value: Ptr) -> i32 {
    unsafe {
        assign(c, index, |arg| {
            if !arg.ty.reference && !arg.ty.handle {
                return false;
            }
            arg.dest.cast::<Ptr>().write_unaligned(value);
            true
        })
    }
}

#[unsafe(export_name = "_ZN10asCContext12SetArgObjectEjPv")]
pub(super) unsafe extern "C" fn set_object(c: Ptr, index: u32, mut object: Ptr) -> i32 {
    unsafe {
        assign(c, index, |arg| {
            let ty = arg.ty;
            if !ty.object_or_function() {
                return false;
            }
            if !ty.reference {
                if !ty.handle {
                    object = lich_as_copy_value(c, object, ty.info);
                } else if !object.is_null() {
                    if ty.flags & FUNCDEF != 0 {
                        lich_as_retain_function(object);
                    } else if !ty.info.is_null() {
                        let retain = field::<i32>(ty.info, ADDREF);
                        if retain != 0 {
                            lich_as_behavior(c, object, retain);
                        }
                    }
                }
            }
            arg.dest.cast::<Ptr>().write_unaligned(object);
            true
        })
    }
}

#[unsafe(export_name = "_ZN10asCContext13SetArgVarTypeEjPvi")]
pub(super) unsafe extern "C" fn set_var(c: Ptr, index: u32, p: Ptr, type_id: i32) -> i32 {
    unsafe {
        assign(c, index, |arg| {
            if arg.ty.token != ANY {
                return false;
            }
            arg.dest.cast::<Ptr>().write_unaligned(p);
            arg.dest
                .add(size_of::<Ptr>())
                .cast::<i32>()
                .write_unaligned(type_id);
            true
        })
    }
}
