//! Game and mod callbacks are Rust in the shipped client. Only the optional
//! differential test binary needs a C++ exception boundary.
//! An explicit context is required for VM calls. Constructors can be
//! invoked outside script execution, so they query the active context
//! only when a plugin has actually thrown.
use super::Ptr;

unsafe extern "C-unwind" {
    #[cfg(lich_reference_abi)]
    fn lich_as_protect(invoke: unsafe extern "C-unwind" fn(Ptr), state: Ptr) -> bool;
    #[link_name = "asGetActiveContext"]
    pub(crate) fn current() -> Ptr;
    #[cfg(lich_reference_abi)]
    #[link_name = "_ZN10asCContext12SetExceptionEPKc"]
    fn exception(ctx: Ptr, message: Ptr) -> i32;
}

/// Execute a game callback. The reference test may translate a thrown
/// application exception into a script exception.
///
/// # Safety
/// If supplied, the context must belong to this VM and remain alive through
/// the callback. The production implementation never calls a C++ trampoline.
#[cfg(not(lich_reference_abi))]
#[inline]
pub unsafe fn invoke(_context: Option<Ptr>, mut callback: impl FnMut()) -> bool {
    callback();
    true
}

#[cfg(lich_reference_abi)]
pub unsafe fn invoke<F: FnMut()>(context: Option<Ptr>, mut callback: F) -> bool {
    unsafe extern "C-unwind" fn call<F: FnMut()>(state: Ptr) {
        unsafe { (*state.cast::<F>())() }
    }
    unsafe {
        if lich_as_protect(call::<F>, (&raw mut callback).cast()) {
            return true;
        }
        let ctx = context.unwrap_or_else(|| current());
        if !ctx.is_null() {
            exception(
                ctx,
                c"Caught an exception from the application"
                    .as_ptr()
                    .cast_mut()
                    .cast(),
            );
        }
        false
    }
}
