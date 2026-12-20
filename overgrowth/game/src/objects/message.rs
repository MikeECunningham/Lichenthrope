//! Object messages take no payload, a borrowed pointer, or a promoted
//! double. Keep that distinction at the sender. Only the virtual receiver
//! sees a System V argument cursor. External callers can also provide the
//! compiler's own cursor, possibly with arguments in registers.
use crate::{Ptr, dispatch::object::receive_object_message_va_list};
use std::ptr::{from_mut, null_mut};

const GP_END: u32 = 6 * 8;
const FP_END: u32 = GP_END + 8 * 16;

#[repr(C)]
struct Arguments {
    gp: u32,
    fp: u32,
    overflow: Ptr,
    registers: Ptr,
}

const _: () = assert!(size_of::<Arguments>() == 24 && align_of::<Arguments>() == 8);

impl Arguments {
    // Both supported parameter types occupy one eight-byte stack slot.
    unsafe fn next<T: Copy>(&mut self, float: bool) -> T {
        const { assert!(size_of::<T>() == 8 && align_of::<T>() == 8) }
        let (offset, limit, stride) = if float {
            (&mut self.fp, FP_END, 16)
        } else {
            (&mut self.gp, GP_END, 8)
        };
        unsafe {
            let arg = if *offset < limit {
                let at = self.registers.add(*offset as usize);
                *offset += stride;
                at
            } else {
                let at = self.overflow;
                self.overflow = at.add(8);
                at
            };
            arg.cast::<T>().read()
        }
    }
}

pub(crate) unsafe fn next_pointer(args: Ptr) -> Ptr {
    unsafe { (*args.cast::<Arguments>()).next(false) }
}
pub(crate) unsafe fn next_double(args: Ptr) -> f64 {
    unsafe { (*args.cast::<Arguments>()).next(true) }
}

/// Normalize an external variadic call to the same cursor used by the
/// internal, typed senders. Windows has already homed all register slots.
pub(crate) fn with_cursor(raw: Ptr, receive: impl FnOnce(Ptr)) {
    #[cfg(windows)]
    {
        let mut args = Arguments {
            gp: GP_END,
            fp: FP_END,
            overflow: raw,
            registers: null_mut(),
        };
        receive(from_mut(&mut args).cast());
    }
    #[cfg(unix)]
    receive(raw);
}

// The one borrowed slot lives for this synchronous dispatch. Both register
// banks are exhausted, so a native va_arg takes the same stack path.
#[inline]
unsafe fn deliver(object: Ptr, kind: u32, slot: Ptr) {
    let mut args = Arguments {
        gp: GP_END,
        fp: FP_END,
        overflow: slot,
        registers: null_mut(),
    };
    unsafe { receive_object_message_va_list(object, kind, from_mut(&mut args).cast()) }
}

pub(crate) unsafe fn notify(object: Ptr, kind: u32) {
    unsafe { deliver(object, kind, null_mut()) }
}
pub(crate) unsafe fn with_pointer(object: Ptr, kind: u32, mut value: Ptr) {
    unsafe { deliver(object, kind, from_mut(&mut value).cast()) }
}
pub(crate) unsafe fn with_double(object: Ptr, kind: u32, mut value: f64) {
    unsafe { deliver(object, kind, from_mut(&mut value).cast()) }
}
