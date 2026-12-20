//! Public result readers, altered from AngelScript 2.32 as_context.cpp.
//! Copyright (c) 2003–2017 Andreas Jonsson, see LICENSE.
use super::{NULL, Ptr, Registers, context, metadata::Type, sdk::*, signals};

struct ResultSlot {
    regs: *mut Registers,
    func: Ptr,
    ty: Type,
}

impl ResultSlot {
    unsafe fn finished(context: Ptr) -> Option<Self> {
        unsafe {
            if signals::state(context) != context::FINISHED {
                return None;
            }
            let func: Ptr = field(context, INITIAL);
            if func.is_null() {
                return None;
            }
            Some(Self {
                regs: context.add(REGS).cast(),
                func,
                ty: Type::result(func),
            })
        }
    }

    // Objects by value have a hidden destination argument. A method's
    // receiver precedes that address, and the stack is aligned to words.
    unsafe fn object(&self) -> Ptr {
        unsafe {
            if self.ty.stack_result() {
                let receiver = !field::<Ptr>(self.func, OWNER).is_null();
                (*self.regs)
                    .frame
                    .cast::<Ptr>()
                    .add(usize::from(receiver))
                    .read_unaligned()
            } else {
                (*self.regs).object
            }
        }
    }

    unsafe fn value_address(&self) -> Ptr {
        unsafe { (&raw mut (*self.regs).value).cast() }
    }
}

macro_rules! scalar {
    ($name:ident, $symbol:literal, $type:ty) => {
        #[unsafe(export_name = $symbol)]
        pub(super) unsafe extern "C" fn $name(context: Ptr) -> $type {
            unsafe {
                let Some(slot) = ResultSlot::finished(context) else {
                    return <$type>::default();
                };
                if slot.ty.reference || slot.ty.object_or_function() {
                    return <$type>::default();
                }
                // These calls select register bytes, not numeric casts.
                slot.value_address().cast::<$type>().read()
            }
        }
    };
}
scalar!(byte, "_ZN10asCContext13GetReturnByteEv", u8);
scalar!(word, "_ZN10asCContext13GetReturnWordEv", u16);
scalar!(dword, "_ZN10asCContext14GetReturnDWordEv", u32);
scalar!(qword, "_ZN10asCContext14GetReturnQWordEv", u64);
scalar!(float, "_ZN10asCContext14GetReturnFloatEv", f32);
scalar!(double, "_ZN10asCContext15GetReturnDoubleEv", f64);

#[unsafe(export_name = "_ZN10asCContext16GetReturnAddressEv")]
pub(super) unsafe extern "C" fn address(context: Ptr) -> Ptr {
    unsafe {
        let Some(slot) = ResultSlot::finished(context) else {
            return NULL;
        };
        if slot.ty.reference {
            slot.value_address().cast::<Ptr>().read()
        } else if slot.ty.object_or_function() {
            slot.object()
        } else {
            NULL
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext15GetReturnObjectEv")]
pub(super) unsafe extern "C" fn object(context: Ptr) -> Ptr {
    unsafe {
        let Some(slot) = ResultSlot::finished(context) else {
            return NULL;
        };
        if !slot.ty.object_or_function() {
            return NULL;
        }
        if slot.ty.reference {
            let address = slot.value_address().cast::<Ptr>().read();
            if address.is_null() {
                NULL
            } else {
                address.cast::<Ptr>().read_unaligned()
            }
        } else {
            slot.object()
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext23GetAddressOfReturnValueEv")]
pub(super) unsafe extern "C" fn storage(context: Ptr) -> Ptr {
    unsafe {
        let Some(slot) = ResultSlot::finished(context) else {
            return NULL;
        };
        if !slot.ty.object_result() {
            slot.value_address()
        } else if slot.ty.handle {
            (&raw mut (*slot.regs).object).cast()
        } else {
            slot.object()
        }
    }
}

/// Release the result before recycling a context. Stack-allocated results
/// never pass through the engine heap, even with a user-defined destructor.
#[unsafe(export_name = "_ZN10asCContext17CleanReturnObjectEv")]
pub(super) unsafe extern "C-unwind" fn clean_return(c: Ptr) {
    use super::{host::lich_as_behavior, unwind};
    unsafe {
        if let Some(slot) = ResultSlot::finished(c)
            && slot.ty.stack_result()
        {
            let destructor = field::<i32>(slot.ty.info, DESTRUCT);
            if destructor != 0 {
                lich_as_behavior(c, slot.object(), destructor);
            }
            return;
        }
        let r = c.add(REGS).cast::<Registers>();
        let value = (*r).object;
        if value.is_null() {
            return;
        }
        let ty = (*r).object_type;
        if ty.is_null() {
            return;
        }
        unwind::release(c, value, ty);
        (*r).object = NULL;
    }
}
