//! Built-in registrations without a documentation comment. The engine
//! entry points also accept a comment for scripted help and mod bindings.
use super::{ascontext, callable::HostCall};
use crate::{NULL, Ptr, c_text};
use std::ffi::CStr;

impl HostCall {
    /// # Safety
    /// The context must be live for the call. The signature and receiver
    /// convention must match the host function for the lifetime of the VM.
    pub(crate) unsafe fn function(
        self,
        context: Ptr,
        declaration: &'static CStr,
        help: Option<&'static CStr>,
    ) {
        let (mut callback, mode) = self.descriptor();
        unsafe {
            ascontext::as_context_register_global_function(
                context,
                c_text(declaration),
                callback.as_ptr(),
                mode,
                help.map_or(NULL, c_text),
            );
        }
    }

    /// # Safety
    /// As for `function`. The registered class must supply a compatible
    /// receiver, including any virtual slot used for dispatch.
    pub(crate) unsafe fn method(
        self,
        context: Ptr,
        class: &'static CStr,
        declaration: &'static CStr,
        help: Option<&'static CStr>,
    ) {
        let (mut callback, mode) = self.descriptor();
        unsafe {
            ascontext::as_context_register_object_method(
                context,
                c_text(class),
                c_text(declaration),
                callback.as_ptr(),
                mode,
                help.map_or(NULL, c_text),
            );
        }
    }

    /// # Safety
    /// As for `method`. The hook must implement the indicated lifetime
    /// operation for the class (construction, destruction, reference count).
    pub(crate) unsafe fn behaviour(
        self,
        context: Ptr,
        class: &'static CStr,
        behaviour: u32,
        declaration: &'static CStr,
        help: Option<&'static CStr>,
    ) {
        let (mut callback, mode) = self.descriptor();
        unsafe {
            ascontext::as_context_register_object_behaviour(
                context,
                c_text(class),
                behaviour,
                c_text(declaration),
                callback.as_ptr(),
                mode,
                help.map_or(NULL, c_text),
            );
        }
    }
}

#[inline]
pub(crate) unsafe fn object_type(context: Ptr, class: Ptr, bytes: i32, flags: u32) {
    unsafe { ascontext::as_context_register_object_type(context, class, bytes, flags, NULL) }
}

#[inline]
pub(crate) unsafe fn object_method(
    context: Ptr,
    class: Ptr,
    signature: Ptr,
    callback: Ptr,
    convention: u32,
) {
    unsafe {
        ascontext::as_context_register_object_method(
            context, class, signature, callback, convention, NULL,
        )
    }
}

#[inline]
pub(crate) unsafe fn object_property(context: Ptr, class: Ptr, declaration: Ptr, offset: i32) {
    unsafe {
        ascontext::as_context_register_object_property(context, class, declaration, offset, NULL)
    }
}

#[inline]
pub(crate) unsafe fn object_behaviour(
    context: Ptr,
    class: Ptr,
    behavior: u32,
    signature: Ptr,
    callback: Ptr,
    convention: u32,
) {
    unsafe {
        ascontext::as_context_register_object_behaviour(
            context, class, behavior, signature, callback, convention, NULL,
        );
    }
}

#[inline]
pub(crate) unsafe fn global_function(
    context: Ptr,
    declaration: Ptr,
    callback: Ptr,
    convention: u32,
) {
    unsafe {
        ascontext::as_context_register_global_function(
            context,
            declaration,
            callback,
            convention,
            NULL,
        )
    }
}

#[inline]
pub(crate) unsafe fn global_property(context: Ptr, declaration: Ptr, pointer: Ptr) {
    unsafe { ascontext::as_context_register_global_property(context, declaration, pointer, NULL) }
}

#[inline]
pub(crate) unsafe fn global_function_this(
    context: Ptr,
    declaration: Ptr,
    callback: Ptr,
    convention: u32,
    receiver: Ptr,
) {
    unsafe {
        ascontext::as_context_register_global_function_this(
            context,
            declaration,
            callback,
            convention,
            receiver,
            NULL,
        )
    }
}

#[inline]
pub(crate) unsafe fn funcdef(context: Ptr, declaration: Ptr) {
    unsafe { ascontext::as_context_register_funcdef(context, declaration, NULL) }
}

/// Install a batch of script globals in the specified order. AngelScript
/// assigns numeric function IDs in that order. The address must designate
/// an extern "C" function matching its declaration for the module lifetime.
pub(crate) unsafe fn c_functions(context: Ptr, functions: &[(&'static std::ffi::CStr, *const ())]) {
    for &(declaration, callback) in functions {
        unsafe { super::callable::HostCall::Cdecl(callback).function(context, declaration, None) };
    }
}

// AngelScript value-class ABI. The SDK assertions next to each registered
// type verify constructor, destructor, copy and assignment properties.
pub(crate) const CLASS_CDK: u32 = (1 << 8) | (1 << 9) | (1 << 10) | (1 << 12);
pub(crate) const CLASS_CDAK: u32 = CLASS_CDK | (1 << 11);
