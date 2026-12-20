//! Generic plug-in calls, altered from AngelScript 2.32 as_generic.cpp.
//! Copyright (c) 2003–2017 Andreas Jonsson. See LICENSE. Arguments are
//! unaligned VM words. The pointer to a value result precedes argument 0.
use super::{metadata::Type, sdk::*, *};

const INVALID_TYPE: i32 = -12;
pub(super) mod lifetime;
unsafe extern "C-unwind" {
    #[link_name = "_ZNK11asCDataType10IsReadOnlyEv"]
    fn read_only(ty: Ptr) -> bool;
    #[link_name = "_ZNK17asCScriptFunction15GetReturnTypeIdEPj"]
    fn return_id(f: Ptr, flags: *mut u32) -> i32;
    #[link_name = "_ZN15asCScriptEngine25ConstructScriptObjectCopyEPvS0_P13asCObjectType"]
    fn construct(engine: Ptr, dest: Ptr, object: Ptr, ty: Ptr);
    #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvi"]
    fn behavior(engine: Ptr, object: Ptr, id: i32);
}

#[unsafe(export_name = "_ZNK10asCGeneric11GetFunctionEv")]
unsafe extern "C-unwind" fn function(g: Ptr) -> Ptr {
    unsafe { field(g, GENERIC_FUNCTION) }
}
#[unsafe(export_name = "_ZNK10asCGeneric12GetAuxiliaryEv")]
unsafe extern "C-unwind" fn auxiliary(g: Ptr) -> Ptr {
    unsafe {
        let native = field::<Ptr>(function(g), NATIVE);
        if native.is_null() {
            NULL
        } else {
            field(native, AUXILIARY)
        }
    }
}
#[unsafe(export_name = "_ZN10asCGeneric9GetObjectEv")]
unsafe extern "C-unwind" fn object(g: Ptr) -> Ptr {
    unsafe { field(g, GENERIC_RECEIVER) }
}
#[unsafe(export_name = "_ZNK10asCGeneric15GetObjectTypeIdEv")]
unsafe extern "C-unwind" fn receiver_id(g: Ptr) -> i32 {
    unsafe {
        let owner = field::<Ptr>(function(g), OWNER);
        if owner.is_null() {
            -1
        } else {
            locals::object_id(owner)
        }
    }
}
#[unsafe(export_name = "_ZNK10asCGeneric11GetArgCountEv")]
unsafe extern "C-unwind" fn count(g: Ptr) -> i32 {
    unsafe { array(function(g), PARAMETERS).1 as i32 }
}

struct Argument {
    descriptor: Ptr,
    ty: Type,
    slot: Word,
}
impl Argument {
    unsafe fn get(g: Ptr, index: u32) -> Option<Self> {
        unsafe {
            let (types, n) = array(function(g), PARAMETERS);
            if index >= n {
                return None;
            }
            let descriptor = types.add(index as usize * TYPE_BYTES);
            let mut slot = field::<Word>(g, GENERIC_STACK);
            for i in 0..index as usize {
                slot = slot.add(Type::read(types.add(i * TYPE_BYTES)).stack_words() as usize);
            }
            Some(Self {
                descriptor,
                ty: Type::read(descriptor),
                slot,
            })
        }
    }
}

#[unsafe(export_name = "_ZNK10asCGeneric12GetArgTypeIdEjPj")]
unsafe extern "C-unwind" fn arg_type(g: Ptr, index: u32, flags: *mut u32) -> i32 {
    unsafe {
        let Some(a) = Argument::get(g, index) else {
            return 0;
        };
        if !flags.is_null() {
            let (mods, len) = array(function(g), MODIFIERS);
            let mode = if index < len {
                mods.cast::<u32>().add(index as usize).read()
            } else {
                0
            };
            flags.write(mode | if read_only(a.descriptor) { 4 } else { 0 });
        }
        if a.ty.token == ANY {
            // The dynamic type ID follows the address of a ?& argument.
            a.slot.add(2).cast::<i32>().read()
        } else {
            locals::type_id(field(g, GENERIC_ENGINE), a.descriptor)
        }
    }
}

#[unsafe(export_name = "_ZN10asCGeneric13GetArgAddressEj")]
unsafe extern "C-unwind" fn arg_address(g: Ptr, index: u32) -> Ptr {
    unsafe {
        let Some(a) = Argument::get(g, index) else {
            return NULL;
        };
        if a.ty.reference || a.ty.handle {
            a.slot.cast::<Ptr>().read_unaligned()
        } else {
            NULL
        }
    }
}
#[unsafe(export_name = "_ZN10asCGeneric12GetArgObjectEj")]
unsafe extern "C-unwind" fn arg_object(g: Ptr, index: u32) -> Ptr {
    unsafe {
        let Some(a) = Argument::get(g, index) else {
            return NULL;
        };
        if a.ty.object_or_function() {
            a.slot.cast::<Ptr>().read_unaligned()
        } else {
            NULL
        }
    }
}
#[unsafe(export_name = "_ZN10asCGeneric15GetAddressOfArgEj")]
unsafe extern "C-unwind" fn slot(g: Ptr, index: u32) -> Ptr {
    unsafe {
        let Some(a) = Argument::get(g, index) else {
            return NULL;
        };
        if a.ty.flags & (REF | VALUE | LIST) != 0 && !a.ty.reference && !a.ty.handle {
            a.slot.cast::<Ptr>().read_unaligned()
        } else {
            a.slot.cast()
        }
    }
}
#[unsafe(export_name = "_ZNK10asCGeneric15GetReturnTypeIdEPj")]
unsafe extern "C-unwind" fn result_type(g: Ptr, flags: *mut u32) -> i32 {
    unsafe { return_id(function(g), flags) }
}

macro_rules! scalar {
    ($get:ident,$set:ident,$ty:ty,$getter:literal,$setter:literal,$words:literal) => {
        #[unsafe(export_name=$getter)]
        unsafe extern "C-unwind" fn $get(g: Ptr, index: u32) -> $ty {
            unsafe {
                let Some(a) = Argument::get(g, index) else {
                    return 0 as $ty;
                };
                if a.ty.reference
                    || a.ty.object_or_function()
                    || a.ty.size != size_of::<$ty>() as u32
                {
                    return 0 as $ty;
                }
                a.slot.cast::<$ty>().read_unaligned()
            }
        }
        #[unsafe(export_name=$setter)]
        unsafe extern "C-unwind" fn $set(g: Ptr, value: $ty) -> i32 {
            unsafe {
                let ty = Type::result(function(g));
                let size = if $words {
                    ty.stack_words() * 4
                } else {
                    ty.size
                };
                if ty.reference || ty.object_or_function() || size != size_of::<$ty>() as u32 {
                    return INVALID_TYPE;
                }
                g.add(GENERIC_VALUE).cast::<$ty>().write(value);
                0
            }
        }
    };
}
scalar!(
    byte,
    ret_byte,
    u8,
    "_ZN10asCGeneric10GetArgByteEj",
    "_ZN10asCGeneric13SetReturnByteEh",
    false
);
scalar!(
    word,
    ret_word,
    u16,
    "_ZN10asCGeneric10GetArgWordEj",
    "_ZN10asCGeneric13SetReturnWordEt",
    false
);
scalar!(
    dword,
    ret_dword,
    u32,
    "_ZN10asCGeneric11GetArgDWordEj",
    "_ZN10asCGeneric14SetReturnDWordEj",
    false
);
scalar!(
    qword,
    ret_qword,
    u64,
    "_ZN10asCGeneric11GetArgQWordEj",
    "_ZN10asCGeneric14SetReturnQWordEm",
    true
);
scalar!(
    single,
    ret_single,
    f32,
    "_ZN10asCGeneric11GetArgFloatEj",
    "_ZN10asCGeneric14SetReturnFloatEf",
    true
);
scalar!(
    double,
    ret_double,
    f64,
    "_ZN10asCGeneric12GetArgDoubleEj",
    "_ZN10asCGeneric15SetReturnDoubleEd",
    true
);

#[unsafe(export_name = "_ZN10asCGeneric16SetReturnAddressEPv")]
unsafe extern "C-unwind" fn return_address(g: Ptr, value: Ptr) -> i32 {
    unsafe {
        let ty = Type::result(function(g));
        if ty.reference {
            g.add(GENERIC_VALUE).cast::<Ptr>().write(value);
        } else if ty.handle {
            g.add(GENERIC_OBJECT).cast::<Ptr>().write(value);
        } else {
            return INVALID_TYPE;
        }
        0
    }
}
unsafe fn destination(g: Ptr) -> Ptr {
    unsafe {
        field::<Word>(g, GENERIC_STACK)
            .sub(2)
            .cast::<Ptr>()
            .read_unaligned()
    }
}
#[unsafe(export_name = "_ZN10asCGeneric15SetReturnObjectEPv")]
unsafe extern "C-unwind" fn return_object(g: Ptr, value: Ptr) -> i32 {
    unsafe {
        let ty = Type::result(function(g));
        if !ty.object_or_function() {
            return INVALID_TYPE;
        }
        if ty.reference {
            return return_address(g, value);
        }
        let engine = field(g, GENERIC_ENGINE);
        if !ty.handle {
            construct(engine, destination(g), value, ty.info);
            return 0;
        }
        if !value.is_null() {
            if ty.flags & FUNCDEF != 0 {
                lich_as_retain_function(value);
            } else if !ty.info.is_null() {
                let id = field::<i32>(ty.info, ADDREF);
                if id != 0 {
                    behavior(engine, value, id);
                }
            }
        }
        g.add(GENERIC_OBJECT).cast::<Ptr>().write(value);
        0
    }
}

#[unsafe(export_name = "_ZN10asCGeneric16GetReturnPointerEv")]
unsafe extern "C-unwind" fn return_pointer(g: Ptr) -> Ptr {
    unsafe {
        if Type::result(function(g)).object_result() {
            g.add(GENERIC_OBJECT)
        } else {
            g.add(GENERIC_VALUE)
        }
    }
}
#[unsafe(export_name = "_ZN10asCGeneric26GetAddressOfReturnLocationEv")]
unsafe extern "C-unwind" fn return_location(g: Ptr) -> Ptr {
    unsafe {
        if lich_as_stack_result(function(g)) {
            destination(g)
        } else {
            return_pointer(g)
        }
    }
}

/// Present one borrowed frame through the plugin's public interface.
/// A plugin can set a result and then raise an exception. Transfer both
/// registers before the descriptor releases arguments, as the SDK does.
pub(super) unsafe fn invoke(
    ctx: Ptr,
    f: Ptr,
    object: Ptr,
    args: Word,
    target: usize,
) -> (u64, Ptr) {
    let mut slot = std::mem::MaybeUninit::<[u64; 7]>::uninit();
    let frame = slot.as_mut_ptr().cast::<u8>();
    unsafe {
        lifetime::new(frame, field(ctx, ENGINE), f, object, args);
        let callback: unsafe extern "C-unwind" fn(Ptr) = std::mem::transmute(target);
        protect::invoke(Some(ctx), || callback(frame));
        let result = (field(frame, GENERIC_VALUE), field(frame, GENERIC_OBJECT));
        lifetime::drop_members(frame);
        result
    }
}
