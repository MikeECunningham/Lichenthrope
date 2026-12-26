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
use lichenthrope_language::binding::{
    self, Direct, Parameter, Plan, Registered, Registers as Form,
};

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
    unsafe fn read(descriptor: Ptr, native: Ptr, plan: &'a Plan) -> Self {
        use crate::script_vm::sdk::*;
        unsafe {
            let convention = field(native, CONVENTION);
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

// Constructors, accessors and reference operators dominate game scripts.
// Classify once at registration's first use. Anything involving a virtual
// call, receiver adjustment, temporary cleanup, or a special return value
// continues through the full ABI adapter.
#[cold]
unsafe fn classify(function: Ptr, native: Ptr) -> Plan {
    use super::{CDECL, FIRST, LAST, STDCALL};
    use crate::script_vm::sdk::*;
    unsafe {
        let convention = field(native, CONVENTION);
        let mut plan = super::plan(function, matches!(convention, GENERIC | GENERIC_METHOD));
        if !matches!(convention, CDECL | STDCALL | FIRST | LAST | METHOD)
            || field::<usize>(native, FUNCTION) == 0
            || field::<bool>(native, RETAIN)
            || array(native, CLEANUP).1 != 0
            || !field::<Ptr>(native, AUXILIARY).is_null()
            || field::<i32>(native, ADJUST) != 0
            || field::<i32>(native, MEMBER) != 0
            || field::<bool>(native, INDIRECT)
        {
            return plan;
        }
        let memory = field::<bool>(native, MEMORY);
        let floating = field::<bool>(native, FLOAT_RESULT);
        use Parameter::{Float, Wide, Word};
        plan.registers = match (convention, &*plan.parameters) {
            _ if plan.stack_result
                || (plan.object_result && !plan.handle)
                || memory
                || floating != plan.float_result =>
            {
                Form::Full
            }
            (CDECL | STDCALL, []) => Form::Empty,
            (CDECL | STDCALL, [Word]) => Form::Word,
            (CDECL | STDCALL, [Wide]) => Form::Wide,
            (CDECL | STDCALL, [Wide, Wide]) => Form::TwoWide,
            (CDECL | STDCALL, [Word, Word]) => Form::TwoWords,
            (CDECL | STDCALL, [Float]) if plan.float_result => Form::Float,
            (CDECL | STDCALL, [Float, Float]) if plan.float_result => Form::TwoFloats,
            (CDECL | STDCALL, [Float, Float, Float]) if plan.float_result => Form::ThreeFloats,
            (_, []) => Form::Receiver,
            (LAST, [Wide]) => Form::WideReceiver,
            (LAST, [Word]) => Form::WordReceiver,
            (FIRST | METHOD, [Wide]) => Form::ReceiverWide,
            (FIRST | METHOD, [Word]) => Form::ReceiverWord,
            _ => Form::Full,
        };
        if plan.registers == Form::Full
            && plan.parameters.len() <= 3
            && let Ok(words) = u8::try_from(field::<i32>(native, RETURN_WORDS))
            && u8::try_from(field::<i32>(native, PARAM_SIZE)).is_ok()
        {
            let mut parameters = [Parameter::Invalid; 3];
            parameters[..plan.parameters.len()].copy_from_slice(&plan.parameters);
            plan.registers = Form::Inline {
                parameters,
                count: plan.parameters.len() as u8,
                convention: convention as u8,
                words,
                memory,
                floating,
                stack: plan.stack_result,
                handle: plan.handle,
            };
        }
        plan
    }
}

// Keep the lazy path out of the common dispatch loop. Template substitutions
// are complete by the first call. The compiler resets the index on rebind.
#[cold]
unsafe fn decode(function: Ptr) -> Direct {
    use crate::script_vm::sdk::*;
    unsafe {
        let native: Ptr = field(function, NATIVE);
        let plan = (*native.cast::<Registered>()).plan(|| classify(function, native));
        let small = plan.registers != Form::Full;
        Direct {
            function,
            native,
            target: if small { field(native, FUNCTION) } else { 0 },
            result: if small {
                field(function, RESULT + INFO)
            } else {
                NULL
            },
            // Inline signatures checked this width during classification.
            parameters: if small {
                field::<i32>(native, PARAM_SIZE) as u8
            } else {
                0
            },
            registers: plan.registers,
            width: plan.narrow_width as u8,
            low_word: small && field::<i32>(native, RETURN_WORDS) == 1,
            object: plan.object_result,
            floating: plan.float_result,
        }
    }
}

#[inline]
pub(in crate::script_vm) unsafe fn run(ctx: Ptr, id: i32) -> Call {
    use crate::script_vm::sdk::*;
    unsafe {
        let plan = binding::direct(field(ctx, ENGINE), id, || decode(lich_as_function(ctx, id)));
        let function = plan.function;
        debug_assert_eq!(function, lich_as_function(ctx, id));
        if matches!(plan.registers, Form::Full | Form::Inline { .. }) {
            return full(ctx, &plan);
        }
        let s = lich_as_slots(ctx);
        let slot = &raw mut (*s.regs).value;
        let mut stack = Stack((*s.regs).stack);
        let mut third = 0.0;
        let (first, second, hidden) = match plan.registers {
            Form::Full | Form::Inline { .. } => unreachable!(),
            Form::Empty => (0, 0, 0),
            Form::Word => (u64::from(stack.read::<u32>()), 0, 0),
            Form::Wide => (stack.read(), 0, 0),
            Form::TwoWide => (stack.read(), stack.read(), 0),
            Form::TwoWords => (
                u64::from(stack.read::<u32>()),
                u64::from(stack.read::<u32>()),
                0,
            ),
            Form::Float => (u64::from(stack.read::<u32>()), 0, 0),
            Form::TwoFloats | Form::ThreeFloats => {
                let a = stack.read::<u32>();
                let b = stack.read::<u32>();
                if plan.registers == Form::ThreeFloats {
                    third = stack.read();
                }
                (u64::from(a), u64::from(b), 0)
            }
            form => {
                let receiver = stack.read::<Ptr>();
                if receiver.is_null() {
                    lich_as_exception(ctx, Fault::Null);
                    return Call {
                        popped: 0,
                        width: 0,
                        slot,
                    };
                }
                let arg = match form {
                    Form::ReceiverWide | Form::WideReceiver => stack.read(),
                    Form::ReceiverWord | Form::WordReceiver => u64::from(stack.read::<u32>()),
                    _ => 0,
                };
                if matches!(form, Form::WordReceiver | Form::WideReceiver) {
                    (arg, receiver as u64, 2)
                } else {
                    (receiver as u64, arg, 2)
                }
            }
        };
        let popped = i32::from(plan.parameters) + hidden;
        let width = u32::from(plan.width);
        let address = plan.target;
        (*s.regs).object_type = plan.result;
        *s.calling = function;
        let mut value = 0;
        crate::script_vm::protect::invoke(Some(ctx), || {
            value = if !plan.floating {
                super::lich_call_integer(first, second, address)
            } else if matches!(
                plan.registers,
                Form::Float | Form::TwoFloats | Form::ThreeFloats
            ) {
                u64::from(
                    super::float_from_floats(
                        f32::from_bits(first as u32),
                        f32::from_bits(second as u32),
                        third,
                        address,
                    )
                    .to_bits(),
                )
            } else {
                u64::from(super::float_from_words(first, second, address).to_bits())
            };
        });
        *s.calling = NULL;
        if plan.object {
            (*s.regs).object = value as Ptr;
        } else if plan.low_word {
            slot.cast::<u32>().write(value as u32);
        } else {
            slot.write(value);
        }
        Call {
            popped,
            width,
            slot,
        }
    }
}

#[inline(never)]
unsafe fn full(ctx: Ptr, plan: &Direct) -> Call {
    unsafe {
        let descriptor = if let Form::Inline {
            parameters,
            count,
            convention,
            words,
            memory,
            floating,
            stack,
            handle,
        } = &plan.registers
        {
            Invocation {
                signature: Signature {
                    function: plan.target,
                    parameters: &parameters[..usize::from(*count)],
                    convention: u32::from(*convention),
                    memory: *memory,
                    floating: *floating,
                },
                descriptor: plan.function,
                result: plan.result,
                auxiliary: NULL,
                cleanup: std::ptr::null(),
                count: 0,
                parameters: i32::from(plan.parameters),
                adjustment: 0,
                member: 0,
                result_words: i32::from(*words),
                width: u32::from(plan.width),
                indirect: false,
                stack: *stack,
                object: plan.object,
                handle: *handle,
                retain: false,
            }
        } else {
            let (f, native) = (plan.function, plan.native);
            let signature = (*native.cast::<Registered>()).plan(|| classify(f, native));
            Invocation::read(f, native, signature)
        };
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
