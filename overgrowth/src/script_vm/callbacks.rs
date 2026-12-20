//! Debugger and exception callbacks, altered from AngelScript 2.32.
//! Use the same convention detector as native registration. No script or
//! debugger call borrows the descriptor while calling out. See LICENSE.
use super::{NULL, Ptr, sdk::*, signals};

use super::registration::{Function, detect};

struct Hook {
    enabled: usize,
    descriptor: usize,
    object: usize,
}
const STEP: Hook = Hook {
    enabled: LINE,
    descriptor: CALLBACK_LINE,
    object: CALLBACK_LINE_OBJECT,
};
const THROW: Hook = Hook {
    enabled: EXCEPTION_CALLBACK,
    descriptor: CALLBACK_EXCEPTION,
    object: CALLBACK_EXCEPTION_OBJECT,
};
impl Hook {
    unsafe fn clear(&self, ctx: Ptr) {
        unsafe {
            ctx.add(self.enabled).cast::<bool>().write(false);
            if self.enabled == LINE {
                signals::dispatch(ctx, signals::interrupted(ctx));
            }
        }
    }
    unsafe fn install(&self, ctx: Ptr, callback: &Function, obj: Ptr, convention: i32) -> i32 {
        unsafe {
            self.clear(ctx);
            ctx.add(self.object).cast::<Ptr>().write(obj);
            // Generic functions and thiscall functors require a script
            // signature. This API supplies only the context and user data.
            if matches!(convention, 6..=8) {
                return -7;
            }
            let method = convention as u32 >= 3;
            if method && obj.is_null() {
                return -5;
            }
            let result = detect(method, callback, convention, NULL, ctx.add(self.descriptor));
            if result >= 0 {
                ctx.add(self.enabled).cast::<bool>().write(true);
                if self.enabled == LINE {
                    signals::dispatch(ctx, true);
                }
            }
            result
        }
    }
    unsafe fn invoke(&self, ctx: Ptr) {
        unsafe {
            let native = ctx.add(self.descriptor);
            let convention = field::<u32>(native, CONVENTION);
            let mut object = field::<Ptr>(ctx, self.object);
            let mut target = field::<usize>(native, FUNCTION);
            let (first, second) = match convention {
                // Global, stdcall, or cdecl with the receiver last.
                2 | 4 | 10 => (ctx, object),
                12 => (object, ctx),
                6 | 8 => {
                    object = object.offset(field::<i32>(native, MEMBER) as isize);
                    if field::<bool>(native, INDIRECT) {
                        object = object.cast::<Ptr>().read_unaligned();
                    }
                    object = object.offset(field::<i32>(native, ADJUST) as isize);
                    if convention == 8 {
                        let table = object.cast::<*const usize>().read();
                        target = table.add(target >> 3).read();
                    }
                    (object, ctx)
                }
                _ => return,
            };
            if target != 0 {
                let callback: unsafe extern "C-unwind" fn(Ptr, Ptr) = std::mem::transmute(target);
                callback(first, second);
            }
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext15SetLineCallbackE10asSFuncPtrPvi")]
pub(super) unsafe extern "C-unwind" fn set_line(
    ctx: Ptr,
    callback: Function,
    obj: Ptr,
    convention: i32,
) -> i32 {
    unsafe { STEP.install(ctx, &callback, obj, convention) }
}
#[unsafe(export_name = "_ZN10asCContext20SetExceptionCallbackE10asSFuncPtrPvi")]
pub(super) unsafe extern "C-unwind" fn set_exception(
    ctx: Ptr,
    callback: Function,
    obj: Ptr,
    convention: i32,
) -> i32 {
    unsafe { THROW.install(ctx, &callback, obj, convention) }
}
#[unsafe(export_name = "_ZN10asCContext17ClearLineCallbackEv")]
pub(super) unsafe extern "C-unwind" fn clear_line(ctx: Ptr) {
    unsafe { STEP.clear(ctx) }
}
#[unsafe(export_name = "_ZN10asCContext22ClearExceptionCallbackEv")]
pub(super) unsafe extern "C-unwind" fn clear_exception(ctx: Ptr) {
    unsafe { THROW.clear(ctx) }
}
#[unsafe(export_name = "_ZN10asCContext16CallLineCallbackEv")]
pub(super) unsafe extern "C-unwind" fn line(ctx: Ptr) {
    unsafe { STEP.invoke(ctx) }
}
#[unsafe(export_name = "_ZN10asCContext21CallExceptionCallbackEv")]
pub(super) unsafe extern "C-unwind" fn exception(ctx: Ptr) {
    unsafe { THROW.invoke(ctx) }
}
