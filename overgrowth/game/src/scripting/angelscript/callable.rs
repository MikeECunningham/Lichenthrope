//! AngelScript 2.32 callback descriptors. The SDK distinguishes generic
//! functions from ordinary globals even when the C address is identical.
//! The platform ABI encodes a member as a code address or vtable displacement
//! followed by the signed adjustment to the receiver. Preserve both words.
use crate::Ptr;

#[repr(C)]
pub(super) struct Callable {
    entry: Ptr,
    adjustment: isize,
    reserved: [u8; 16],
    convention: u8,
    padding: [u8; 7],
}

const _: () = {
    assert!(std::mem::size_of::<Callable>() == 40);
    assert!(std::mem::align_of::<Callable>() == 8);
    assert!(std::mem::offset_of!(Callable, convention) == 32);
};

/// Host entries are copied by the VM during registration. Keep the method
/// representation and the VM calling convention together so a bound method
/// cannot accidentally be passed as a generic or a plain function.
///
/// The addresses are never dereferenced here. A registration site is
/// responsible for matching its C declaration to the actual function type.
#[derive(Clone, Copy)]
pub(crate) enum HostCall {
    Cdecl(*const ()),
    ObjectFirst(*const ()),
    ObjectLast(*const ()),
    Method(*const ()),
    Virtual(usize),
    Generic(*const ()),
}

use crate::c_text;
use std::ffi::CStr;

impl Callable {
    fn new(entry: Ptr, convention: u8) -> Self {
        Self {
            entry,
            adjustment: 0,
            reserved: [0; 16],
            convention,
            padding: [0; 7],
        }
    }

    pub(super) fn as_ptr(&mut self) -> Ptr {
        std::ptr::from_mut(self).cast()
    }
}

impl HostCall {
    pub(super) fn descriptor(self) -> (Callable, u32) {
        let (entry, kind, mode) = match self {
            Self::Cdecl(p) => (p, 2, 0),       // asCALL_CDECL
            Self::ObjectLast(p) => (p, 2, 4),  // asCALL_CDECL_OBJLAST
            Self::ObjectFirst(p) => (p, 2, 5), // asCALL_CDECL_OBJFIRST
            Self::Generic(p) => (p, 1, 6),     // asCALL_GENERIC
            Self::Method(p) => (p, 3, 3),      // asCALL_THISCALL
            Self::Virtual(slot) => {
                let offset = slot.checked_mul(size_of::<Ptr>()).expect("method slot");
                (std::ptr::without_provenance(offset + 1), 3, 3)
            }
        };
        (Callable::new(entry.cast_mut().cast(), kind), mode)
    }

    /// Register a global from an add-on before ASContext has been attached.
    ///
    /// # Safety
    /// The declaration and calling convention must match this function.
    /// The engine must be valid during registration.
    pub(crate) unsafe fn register_global(self, engine: Ptr, declaration: &'static CStr) -> i32 {
        let (mut callback, mode) = self.descriptor();
        unsafe {
            crate::dispatch::script::engine_register_global_function_default(
                engine,
                c_text(declaration),
                callback.as_ptr(),
                mode,
            )
        }
    }

    /// Register an add-on directly on a script engine, before the game
    /// context's documentation collector is available.
    ///
    /// # Safety
    /// The named class must belong to that engine. The declaration and
    /// calling convention must match the callback for its full lifetime.
    pub(crate) unsafe fn register_direct(
        self,
        engine: Ptr,
        class: &'static CStr,
        declaration: &'static CStr,
        behaviour: Option<u32>,
    ) -> i32 {
        use crate::dispatch::script::{
            engine_register_object_behaviour_default, engine_register_object_method_default,
        };
        let (mut callback, mode) = self.descriptor();
        let decl = c_text(declaration);
        let class = c_text(class);
        unsafe {
            match behaviour {
                Some(hook) => engine_register_object_behaviour_default(
                    engine,
                    class,
                    hook,
                    decl,
                    callback.as_ptr(),
                    mode,
                ),
                None => engine_register_object_method_default(
                    engine,
                    class,
                    decl,
                    callback.as_ptr(),
                    mode,
                ),
            }
        }
    }
}

unsafe fn store(out: Ptr, entry: Ptr, adjustment: isize, convention: u8) {
    unsafe {
        out.cast::<Callable>().write(Callable {
            entry,
            adjustment,
            reserved: [0; 16],
            convention,
            padding: [0; 7],
        });
    }
}
#[inline]
pub(crate) unsafe fn generic(out: Ptr, function: Ptr) {
    unsafe { store(out, function, 0, 1) }
}
#[inline]
pub(crate) unsafe fn global(out: Ptr, function: Ptr) {
    unsafe { store(out, function, 0, 2) }
}
/// A nonvirtual Rust method with the receiver already at offset zero.
#[inline]
pub(crate) unsafe fn bound(out: Ptr, entry: Ptr) {
    unsafe { store(out, entry, 0, 3) }
}

/// Itanium pointer-to-member encoding for a virtual method on the primary
/// base. The VM resolves the entry on the live receiver for every call.
/// Use byte offsets from the vtable address point, excluding its RTTI prefix.
#[inline]
pub(crate) unsafe fn virtual_method(out: Ptr, slot: usize) {
    let word = slot * std::mem::size_of::<Ptr>() + 1;
    unsafe { store(out, std::ptr::without_provenance_mut(word), 0, 3) }
}

pub(crate) const OBJECT_TRANSLATION: usize = 0;
pub(crate) const OBJECT_ROTATION: usize = 2;
pub(crate) const DEBUG_LINE: usize = 5;

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;

    #[test]
    fn registration_carries_both_parts_of_the_calling_convention() {
        let entry = std::ptr::dangling();
        for (call, tag, mode) in [
            (HostCall::Cdecl(entry), 2, 0),
            (HostCall::Method(entry), 3, 3),
            (HostCall::ObjectLast(entry), 2, 4),
            (HostCall::ObjectFirst(entry), 2, 5),
            (HostCall::Generic(entry), 1, 6),
        ] {
            let (descriptor, actual) = call.descriptor();
            assert_eq!(descriptor.entry.cast_const().cast(), entry);
            assert_eq!(descriptor.adjustment, 0);
            assert_eq!(descriptor.convention, tag);
            assert_eq!(descriptor.reserved, [0; 16]);
            assert_eq!(actual, mode);
        }
        let (method, mode) = HostCall::Virtual(5).descriptor();
        assert_eq!((method.entry.addr(), method.convention, mode), (41, 3, 3));
    }

    #[test]
    fn generic_and_global_differ_only_in_convention() {
        let entry = std::ptr::dangling_mut();
        for (wrap, expected) in [(global as unsafe fn(Ptr, Ptr), 2), (generic, 1)] {
            let mut dst = MaybeUninit::<Callable>::uninit();
            let written = unsafe {
                wrap(dst.as_mut_ptr().cast(), entry);
                dst.assume_init()
            };
            assert_eq!(written.entry, entry);
            assert_eq!(written.adjustment, 0);
            assert_eq!(written.convention, expected);
            assert_eq!(written.reserved, [0; 16]);
        }
    }

    #[test]
    fn primary_base_methods_preserve_virtual_dispatch() {
        for (method, expected) in [
            (OBJECT_TRANSLATION, 1),
            (OBJECT_ROTATION, 17),
            (DEBUG_LINE, 41),
        ] {
            let mut dst = MaybeUninit::<Callable>::uninit();
            let written = unsafe {
                virtual_method(dst.as_mut_ptr().cast(), method);
                dst.assume_init()
            };
            assert_eq!(written.entry.addr(), expected);
            assert_eq!(written.adjustment, 0);
            assert_eq!(written.convention, 3);
            assert_eq!(written.reserved, [0; 16]);
        }
    }
}
