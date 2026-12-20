//! Execution of registered functions. Altered from AngelScript 2.32's
//! as_callfunc.cpp, © 2003–2017 Andreas Jonsson. See ../LICENSE.
//!
//! The signature borrows the compiler's registered descriptor, which stays
//! alive for a call. VM register addresses remain raw across callbacks.
//! A nested context can relocate the stack, so look it up again at cleanup.
use super::{METHOD, METHOD_LAST, Signature, Stack};
use crate::script_vm::descriptors::*;
use crate::script_vm::{Fault, NULL, Ptr, Registers, Word, host::*};

use crate::script_vm::registration::Cleanup;
use lichenthrope_language::binding::Registered;

struct Invocation<'a> {
    signature: Signature<'a>,
    descriptor: Ptr,
    result: Ptr,
    auxiliary: Ptr,
    cleanup: *const Cleanup,
    count: u32,
    parameters: i32,
    adjustment: i32,
    member: i32,
    result_words: i32,
    width: u32,
    indirect: bool,
    stack: bool,
    object: bool,
    handle: bool,
    retain: bool,
}
const _: () = {
    assert!(size_of::<Cleanup>() == 16 && std::mem::offset_of!(Cleanup, offset) == 10);
};
const GENERIC: u32 = 0;
const GENERIC_METHOD: u32 = 14;

struct Method {
    object: Ptr,
    second: Ptr,
    hidden: i32,
    output: Ptr,
    input: Word,
}

impl<'a> Invocation<'a> {
    #[inline]
    unsafe fn read(descriptor: Ptr, binding: &'a Registered) -> Self {
        use crate::script_vm::sdk::*;
        unsafe {
            let native = std::ptr::from_ref(binding).cast_mut().cast();
            let convention = field(native, CONVENTION);
            let plan = binding
                .plan(|| super::plan(descriptor, matches!(convention, GENERIC | GENERIC_METHOD)));
            let signature = Signature {
                function: field(native, FUNCTION),
                parameters: &plan.parameters,
                convention,
                memory: field(native, MEMORY),
                floating: field(native, FLOAT_RESULT),
            };
            let (cleanup, count) = array(native, CLEANUP);
            Self {
                signature,
                descriptor,
                result: field(descriptor, RESULT + INFO),
                auxiliary: field(native, AUXILIARY),
                cleanup: cleanup.cast(),
                count,
                parameters: field(native, PARAM_SIZE),
                adjustment: field(native, ADJUST),
                member: field(native, MEMBER),
                result_words: field(native, RETURN_WORDS),
                width: plan.narrow_width,
                indirect: field(native, INDIRECT),
                stack: plan.stack_result,
                object: plan.object_result,
                handle: plan.handle,
                retain: field(native, RETAIN),
            }
        }
    }

    unsafe fn bind(&self, regs: *mut Registers) -> Option<Method> {
        unsafe {
            let mut stack = Stack((*regs).stack);
            let mut receiver = NULL;
            let mut second = NULL;
            let mut hidden = 0;
            let convention = self.signature.convention;
            if convention == GENERIC_METHOD {
                // Generic callbacks get the unadjusted script object. An
                // auxiliary pointer belongs to the callback, never to "this".
                receiver = stack.read::<Ptr>();
                if receiver.is_null() {
                    return None;
                }
                hidden += 2;
            } else if convention >= METHOD {
                receiver = self.auxiliary;
                let functor = convention >= METHOD_LAST;
                if functor || receiver.is_null() {
                    let base = stack.read::<Ptr>();
                    if base.is_null() {
                        return None;
                    }
                    hidden += 2;
                    let instance = base.wrapping_offset(self.adjustment as isize);
                    if functor {
                        second = instance;
                    } else {
                        receiver = instance;
                    }
                }
                if !receiver.is_null() {
                    receiver = receiver.wrapping_offset(self.member as isize);
                    if self.indirect {
                        receiver = receiver.cast::<Ptr>().read_unaligned();
                        if receiver.is_null() {
                            return None;
                        }
                    }
                }
            }
            let output = if self.stack {
                hidden += 2;
                let output = stack.read::<Ptr>();
                if output.is_null() {
                    return None;
                }
                (*regs).object_type = NULL;
                output
            } else {
                if !matches!(convention, GENERIC | GENERIC_METHOD) {
                    (*regs).object_type = self.result;
                }
                NULL
            };
            Some(Method {
                object: receiver,
                second,
                hidden,
                output,
                input: stack.0,
            })
        }
    }

    unsafe fn result(&self, ctx: Ptr, s: &Slots, dst: Ptr, pair: [u64; 2], returned: bool) {
        unsafe {
            if !self.object {
                // The low word of the register is independently addressable.
                if self.result_words == 1 {
                    (&raw mut (*s.regs).value)
                        .cast::<u32>()
                        .write(pair[0] as u32);
                } else {
                    (*s.regs).value = pair[0];
                }
            } else if self.handle {
                let object = pair[0] as Ptr;
                (*s.regs).object = object;
                if self.retain && !object.is_null() {
                    lich_as_behavior(ctx, object, lich_as_addref(self.result));
                }
            } else if returned {
                if !self.signature.memory {
                    if dst.is_null() || !(1..=4).contains(&self.result_words) {
                        lich_as_exception(ctx, Fault::Invalid);
                        return;
                    }
                    std::ptr::copy_nonoverlapping(
                        pair.as_ptr().cast::<u8>(),
                        dst,
                        self.result_words as usize * 4,
                    );
                }
                // A soft script exception follows a normal native return.
                // Only that case has a fully formed object to destroy.
                if crate::script_vm::signals::state(ctx) == crate::script_vm::context::EXCEPTION {
                    let destructor = lich_as_destruct(self.result);
                    if destructor != 0 {
                        lich_as_behavior(ctx, dst, destructor);
                    }
                }
            }
        }
    }

    unsafe fn release_arguments(&self, ctx: Ptr, regs: *mut Registers, hidden: i32) {
        unsafe {
            for index in 0..self.count {
                let clean = &*self.cleanup.add(index as usize);
                let offset = hidden + i32::from(clean.offset);
                let slot = (*regs).stack.offset(offset as isize).cast::<Ptr>();
                let value = slot.read_unaligned();
                if value.is_null() {
                    continue;
                }
                match clean.operation {
                    0 => {
                        lich_as_behavior(ctx, value, lich_as_release(clean.ty));
                        (*regs)
                            .stack
                            .offset(offset as isize)
                            .cast::<Ptr>()
                            .write_unaligned(NULL);
                    }
                    1 => lich_as_free(ctx, value),
                    2 => {
                        lich_as_behavior(ctx, value, lich_as_destruct(clean.ty));
                        lich_as_free(ctx, value);
                    }
                    _ => lich_as_exception(ctx, Fault::Invalid),
                }
            }
        }
    }
}

pub(in crate::script_vm) unsafe fn run(ctx: Ptr, id: i32) -> Call {
    unsafe {
        // The language crate owns this registration and keeps it alive
        // throughout the call. Temporary callbacks do not have script IDs.
        let function = lich_as_function(ctx, id);
        let binding = crate::script_vm::sdk::field::<*const Registered>(
            function,
            crate::script_vm::sdk::NATIVE,
        );
        let descriptor = Invocation::read(function, &*binding);
        let s = lich_as_slots(ctx);
        let mut outcome = Call {
            popped: 0,
            width: descriptor.width,
            slot: &raw mut (*s.regs).value,
        };
        let Some(method) = descriptor.bind(s.regs) else {
            lich_as_exception(ctx, Fault::Null);
            outcome.width = 0;
            return outcome;
        };
        *s.calling = descriptor.descriptor;
        if matches!(descriptor.signature.convention, GENERIC | GENERIC_METHOD) {
            let (value, object) = crate::script_vm::generic::invoke(
                ctx,
                descriptor.descriptor,
                method.object,
                method.input,
                descriptor.signature.function,
            );
            *s.calling = NULL;
            (*s.regs).value = value;
            (*s.regs).object = object;
            (*s.regs).object_type = descriptor.result;
        } else {
            let mut pair = [0u64; 2];
            let returned = crate::script_vm::protect::invoke(Some(ctx), || {
                if let Some(result) = descriptor.signature.dispatch(
                    ctx,
                    method.object,
                    method.input,
                    method.output,
                    method.second,
                ) {
                    pair = [result.low, result.high];
                } else {
                    lich_as_exception(ctx, Fault::Invalid);
                }
            });
            *s.calling = NULL;
            descriptor.result(ctx, &s, method.output, pair, returned);
        }
        descriptor.release_arguments(ctx, s.regs, method.hidden);
        outcome.popped = descriptor.parameters + method.hidden;
        outcome
    }
}
