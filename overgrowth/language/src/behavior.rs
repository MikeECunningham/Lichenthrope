//! Engine behavior callbacks and construction from as_scriptengine.cpp.
//! Altered for Lichenthrope. © 2003-2017 Andreas Jonsson. See LICENSE.
//!
//! These callbacks also run outside an active script context. They use
//! their own short generic frame and don't touch a context's VM registers.
// Verified with the other native construction offsets in abi/scriptengine.cpp.
const COPY_CTOR: usize = 336;
use super::{NULL, Ptr, sdk::*};
use std::{
    mem::{MaybeUninit, transmute},
    ptr,
};

use crate::script_vm::generic::lifetime::new as init_generic;
use crate::script_vm::generic::lifetime::drop_members as destroy_generic;
use crate::script_vm::generic::return_pointer as generic_result;

#[repr(align(8))]
struct Frame([MaybeUninit<u8>; 56]);
impl Drop for Frame {
    fn drop(&mut self) {
        unsafe { destroy_generic(self.0.as_mut_ptr().cast()) }
    }
}

#[derive(Clone, Copy)]
struct Behavior {
    engine: Ptr,
    function: Ptr,
    native: Ptr,
}

impl Behavior {
    unsafe fn registered(engine: Ptr, id: i32) -> Self {
        unsafe {
            let (data, len) = array(engine, FUNCTIONS);
            assert!((id as u32) < len);
            let function = data.cast::<Ptr>().add(id as usize).read();
            Self {
                engine,
                function,
                native: field(function, NATIVE),
            }
        }
    }
    // A composite object is selected before the adjustment to a base
    // subobject. The low bit of an Itanium virtual member pointer is a
    // tag. Its remaining bits are a byte offset into the adjusted vtable.
    unsafe fn resolve(self, mut object: Ptr) -> (u32, Ptr, Ptr) {
        unsafe {
            let convention = field::<u32>(self.native, CONVENTION);
            let mut target = field::<Ptr>(self.native, FUNCTION);
            if matches!(convention, 6 | 8) {
                object = object.offset(field::<i32>(self.native, MEMBER) as isize);
                if field::<bool>(self.native, INDIRECT) {
                    object = object.cast::<Ptr>().read_unaligned();
                }
                object = object.offset(field::<i32>(self.native, ADJUST) as isize);
                if convention == 8 {
                    let table = object.cast::<*const Ptr>().read();
                    target = table.add(target.addr() / size_of::<Ptr>()).read();
                }
            }
            (convention, target, object)
        }
    }
    unsafe fn generic<R: Copy>(self, target: Ptr, object: Ptr, args: Ptr) -> R {
        unsafe {
            let mut frame = MaybeUninit::<Frame>::uninit();
            let slot = frame.as_mut_ptr().cast();
            init_generic(slot, self.engine, self.function, object, args.cast());
            let invoke: unsafe extern "C-unwind" fn(Ptr) = transmute(target);
            // An initialized frame stays at this address even if a host
            // callback throws. Never move it after handing out the interface.
            struct Guard(*mut Frame);
            impl Drop for Guard {
                fn drop(&mut self) {
                    unsafe { ptr::drop_in_place(self.0) }
                }
            }
            let _guard = Guard(slot.cast());
            invoke(slot);
            if size_of::<R>() == 0 {
                return ptr::NonNull::<R>::dangling().as_ptr().read();
            }
            generic_result(slot).cast::<R>().read()
        }
    }
    unsafe fn no_argument<R: Copy>(self, object: Ptr) -> R {
        unsafe {
            let (kind, target, object) = self.resolve(object);
            if kind == 14 {
                return self.generic(target, object, NULL);
            }
            let invoke: unsafe extern "C-unwind" fn(Ptr) -> R = transmute(target);
            invoke(object)
        }
    }
    unsafe fn argument<T: Copy, R: Copy>(self, object: Ptr, mut argument: T) -> R {
        unsafe {
            let (kind, target, object) = self.resolve(object);
            match kind {
                14 => self.generic(target, object, (&raw mut argument).cast()),
                10 => {
                    let invoke: unsafe extern "C-unwind" fn(T, Ptr) -> R = transmute(target);
                    invoke(argument, object)
                }
                _ => {
                    let invoke: unsafe extern "C-unwind" fn(Ptr, T) -> R = transmute(target);
                    invoke(object, argument)
                }
            }
        }
    }
    unsafe fn global(self, param: Option<Ptr>) -> Ptr {
        unsafe {
            let kind = field::<u32>(self.native, CONVENTION);
            let target = field::<Ptr>(self.native, FUNCTION);
            if kind == 2 || kind == 4 {
                if let Some(p) = param {
                    let invoke: unsafe extern "C-unwind" fn(Ptr) -> Ptr = transmute(target);
                    invoke(p)
                } else {
                    let invoke: unsafe extern "C-unwind" fn() -> Ptr = transmute(target);
                    invoke()
                }
            } else if let Some(mut p) = param {
                self.generic(target, NULL, (&raw mut p).cast())
            } else {
                self.generic(target, NULL, NULL)
            }
        }
    }
}

macro_rules! method {
    ($name:ident, $symbol:literal, $result:ty) => {
        #[cfg_attr(lich_reference_abi, unsafe(export_name = $symbol))]
        pub(crate) unsafe extern "C-unwind" fn $name(engine: Ptr, object: Ptr, id: i32) -> $result {
            unsafe { Behavior::registered(engine, id).no_argument(object) }
        }
    };
}

method!(invoke, "_ZNK15asCScriptEngine16CallObjectMethodEPvi", ());
method!(
    predicate,
    "_ZNK15asCScriptEngine23CallObjectMethodRetBoolEPvi",
    bool
);
method!(
    integer,
    "_ZNK15asCScriptEngine22CallObjectMethodRetIntEPvi",
    i32
);
method!(
    pointer,
    "_ZNK15asCScriptEngine22CallObjectMethodRetPtrEPvi",
    Ptr
);

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_ZNK15asCScriptEngine22CallObjectMethodRetPtrEPviP17asCScriptFunction"))]
pub(crate) unsafe extern "C-unwind" fn indexed(engine: Ptr, object: Ptr, index: i32, function: Ptr) -> Ptr {
    unsafe {
        let native = field(function, NATIVE);
        Behavior {
            engine,
            native,
            function,
        }
        .argument(object, index)
    }
}
pub(crate) unsafe extern "C-unwind" fn with_pointer(engine: Ptr, object: Ptr, param: Ptr, id: i32) {
    unsafe { Behavior::registered(engine, id).argument(object, param) }
}
pub(crate) unsafe extern "C-unwind" fn direct_arg(
    engine: Ptr,
    object: Ptr,
    param: Ptr,
    native: Ptr,
    function: Ptr,
) {
    unsafe {
        Behavior {
            engine,
            native,
            function,
        }
        .argument(object, param)
    }
}
pub(crate) unsafe extern "C-unwind" fn global(engine: Ptr, id: i32) -> Ptr {
    unsafe { Behavior::registered(engine, id).global(None) }
}
pub(crate) unsafe extern "C-unwind" fn global_arg(engine: Ptr, id: i32, param: Ptr) -> Ptr {
    unsafe { Behavior::registered(engine, id).global(Some(param)) }
}
use crate::as_scriptengine::as_c_script_engine_call_alloc as allocate;
use crate::as_scriptengine::as_c_script_engine_call_free as release;
use crate::script_vm::object::invoke::factory as script_factory;
use crate::as_scriptengine::as_c_script_engine_call_script_object_method as script_constructor;
use crate::as_scriptengine::as_c_script_engine_assign_script_object as assign;
use crate::as_scriptengine::as_c_script_engine_write_message as message;

unsafe fn construct(engine: Ptr, ty: Ptr, id: i32, source: Ptr) -> Ptr {
    unsafe {
        let dest = allocate(engine, ty);
        if id == 0 {
            return dest;
        }
        if source.is_null() && field::<u32>(ty, FLAGS) & TEMPLATE != 0 {
            script_constructor(engine, dest, id);
            return dest;
        }
        let ok = crate::protect::invoke(None, || {
            if source.is_null() {
                invoke(engine, dest, id);
            } else {
                with_pointer(engine, dest, source, id);
            }
        });
        if ok {
            return dest;
        }
        release(engine, dest);
        NULL
    }
}

pub(crate) unsafe extern "C-unwind" fn create(engine: Ptr, ty: Ptr) -> Ptr {
    if ty.is_null() {
        return NULL;
    }
    unsafe {
        let flags = field::<u32>(ty, FLAGS);
        let factory = field::<i32>(ty, FACTORY);
        let ctor = field::<i32>(ty, CTOR);
        let reference = flags & REF != 0;
        if (reference && factory == 0)
            || (!reference && flags & (SCRIPT_OBJECT | POD) == 0 && ctor == 0)
        {
            message(
                engine,
                crate::c_text(c""),
                0,
                0,
                0,
                crate::c_text(c"Failed in call to function 'CreateScriptObject' (Code: -6)"),
            );
            return NULL;
        }
        if flags & SCRIPT_OBJECT != 0 {
            return script_factory(ty, engine);
        }
        if !reference {
            return construct(engine, ty, ctor, NULL);
        }
        let mut value = NULL;
        crate::protect::invoke(None, || {
            value = if flags & TEMPLATE != 0 {
                global_arg(engine, ctor, ty)
            } else {
                global(engine, factory)
            };
        });
        value
    }
}

pub(crate) unsafe extern "C-unwind" fn create_copy(engine: Ptr, source: Ptr, ty: Ptr) -> Ptr {
    if source.is_null() || ty.is_null() {
        return NULL;
    }
    unsafe {
        let copy = field::<i32>(ty, COPY_CTOR);
        if copy != 0 {
            return construct(engine, ty, copy, source);
        }
        let dest = create(engine, ty);
        if !dest.is_null() {
            assign(engine, dest, source, ty);
        }
        dest
    }
}
