//! Native calls registered on a script function. The first 128 bytes remain
//! the AngelScript 2.32 calling-convention descriptor (see callable.rs).
//! Temporary message and debugger callbacks have no registered extension.
//! Plans contain only value classifications. They cannot retain a pointer
//! to a script stack, a VM, a plugin, or an object across reloads. Reentrant
//! calls borrow the same immutable plan and build their own register banks.
use super::{Ptr, as_memory, callable};
use std::{mem::MaybeUninit, ptr, sync::OnceLock};

/// How the VM's four-byte stack slots become SysV arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parameter {
    Word,
    Byte,
    SignedByte,
    Half,
    SignedHalf,
    Bool,
    Wide,
    Float,
    Double,
    Dynamic,
    Value { bytes: u8, floating: bool },
    Invalid,
}

/// Small calls that fit entirely in the register banks on both supported
/// ABIs. Receiver placement is independent of the VM stack,
/// which always supplies it before any explicit arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Registers {
    #[default]
    Full,
    Empty,
    Word,
    Wide,
    TwoWide,
    TwoWords,
    Receiver,
    ReceiverWide,
    WideReceiver,
    ReceiverWord,
    WordReceiver,
    Float,
    TwoFloats,
    ThreeFloats,
}

#[derive(Debug, Default)]
pub struct Plan {
    pub registers: Registers,
    pub parameters: Box<[Parameter]>,
    pub narrow_width: u32,
    pub stack_result: bool,
    pub object_result: bool,
    pub handle: bool,
    pub float_result: bool,
}

#[repr(C)]
pub struct Registered {
    descriptor: [MaybeUninit<u64>; 16],
    plan: OnceLock<Plan>,
}

const _: () = assert!(std::mem::offset_of!(Registered, plan) == 128);

impl Registered {
    /// Build once after type substitution. A cloned template gets its own
    /// empty cell even if the original function has already run.
    #[inline]
    pub fn plan(&self, classify: impl FnOnce() -> Plan) -> &Plan {
        self.plan.get_or_init(classify)
    }
}

/// Copy using the engine's current allocator. The source can be an ordinary
/// stack callback descriptor, including its two owned arrays.
/// # Safety
/// Source must be initialized. The result must be released with release().
pub(crate) unsafe fn register(src: Ptr) -> Ptr {
    unsafe {
        let raw = as_memory::allocate(size_of::<Registered>() as u64);
        if !raw.is_null() {
            callable::copy(raw, src);
            (&raw mut (*raw.cast::<Registered>()).plan).write(OnceLock::new());
        }
        raw
    }
}

/// # Safety
/// The compiler has exclusive access to this registered function. No running
/// script may borrow a plan while the compiler changes its signature.
pub unsafe fn invalidate(p: *mut Registered) {
    unsafe { (*p).plan.take() };
}

/// # Safety
/// Called once for a registration returned by register(), after all execution.
pub(crate) unsafe fn release(raw: Ptr) {
    if !raw.is_null() {
        unsafe {
            ptr::drop_in_place(&raw mut (*raw.cast::<Registered>()).plan);
            callable::dispose(raw);
            as_memory::release(raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copied_template_can_be_specialized_without_stale_borrowed_types() {
        let mut source = [0_u64; 16];
        unsafe {
            let a = register(source.as_mut_ptr().cast());
            let classify = |ty| Plan {
                parameters: Box::new([ty]),
                ..Plan::default()
            };
            let first = &*a.cast::<Registered>();
            assert_eq!(
                &*first.plan(|| classify(Parameter::Wide)).parameters,
                &[Parameter::Wide]
            );
            assert_eq!(
                &*first.plan(|| panic!("decoded twice")).parameters,
                &[Parameter::Wide]
            );
            let b = register(a);
            release(a);
            assert_eq!(
                &*(*b.cast::<Registered>())
                    .plan(|| classify(Parameter::Bool))
                    .parameters,
                &[Parameter::Bool]
            );
            invalidate(b.cast());
            assert_eq!(
                &*(*b.cast::<Registered>())
                    .plan(|| classify(Parameter::Float))
                    .parameters,
                &[Parameter::Float]
            );
            release(b);
        }
    }
}
