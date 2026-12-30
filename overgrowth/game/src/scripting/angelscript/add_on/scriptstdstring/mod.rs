//! Port of the AngelScript 2.32 standard string add-on (zlib license).
//! Keep the SDK string representation at the boundary. Scripts see byte
//! offsets and byte counts, including when strings contain embedded zeros.
use crate::{NULL, Ptr, c_text, dispatch::script::*, scripting::angelscript::callable, text};
use std::ffi::CStr;

mod factory;
mod numbers;
pub(super) use numbers::general;
pub(crate) mod scriptstdstring;
pub(crate) mod scriptstdstring_utils;

unsafe fn exception(msg: &'static CStr) {
    unsafe {
        let ctx = asGetActiveContext();
        if !ctx.is_null() {
            context_set_exception(ctx, c_text(msg));
        }
    }
}

use lichenthrope_language::host::current as asGetActiveContext;
use lichenthrope_language::host::as_get_library_options as asGetLibraryOptions;
unsafe fn generic_mode() -> bool {
    unsafe {
        let opts = CStr::from_ptr(asGetLibraryOptions().cast()).to_bytes();
        opts.windows(b"AS_MAX_PORTABILITY".len())
            .any(|w| w == b"AS_MAX_PORTABILITY")
    }
}
#[derive(Copy, Clone)]
enum Call {
    Construct,
    Destruct,
    Method,
    MethodFirst,
    Bound,
    Global,
}
struct Registry {
    engine: Ptr,
    generic: bool,
}
impl Registry {
    unsafe fn bind(
        &self,
        call: Call,
        decl: &'static CStr,
        native: Ptr,
        generic: unsafe extern "C" fn(Ptr),
    ) {
        use Call::*;
        use callable::HostCall;
        let host = if self.generic {
            HostCall::Generic(generic as *const ())
        } else {
            match call {
                Bound => HostCall::Method(native.cast()),
                Global => HostCall::Cdecl(native.cast()),
                MethodFirst => HostCall::ObjectFirst(native.cast()),
                Construct | Destruct | Method => HostCall::ObjectLast(native.cast()),
            }
        };
        let result = unsafe {
            match call {
                Global => host.register_global(self.engine, decl),
                Construct => host.register_direct(self.engine, c"string", decl, Some(0)),
                Destruct => host.register_direct(self.engine, c"string", decl, Some(2)),
                _ => host.register_direct(self.engine, c"string", decl, None),
            }
        };
        debug_assert!(result >= 0, "could not register {decl:?}");
    }
}
struct Generic(Ptr);
impl Generic {
    unsafe fn object(&self) -> Ptr {
        unsafe { generic_get_object(self.0) }
    }
    unsafe fn arg(&self, i: u32) -> Ptr {
        unsafe {
            generic_get_address_of_arg(self.0, i)
                .cast::<Ptr>()
                .read_unaligned()
        }
    }
    unsafe fn out(&self) -> Ptr {
        unsafe { generic_get_address_of_return_location(self.0) }
    }
    unsafe fn n(&self, i: u32) -> u32 {
        unsafe { generic_get_arg_d_word(self.0, i) }
    }
    unsafe fn value<T: Copy>(&self, value: T) {
        unsafe { self.out().cast::<T>().write_unaligned(value) }
    }
}
