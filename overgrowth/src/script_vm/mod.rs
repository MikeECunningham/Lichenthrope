//! Rust bytecode evaluator for the AngelScript 2.32 compiler and public API.
//! Altered from as_context.cpp © 2003-2017 Andreas Jonsson, see script_vm/LICENSE.
//!
//! # ABI and safety
//! Only compiler-owned, relocated instructions from an installed script enter
//! this interpreter. No bytecode, addresses or stack frames are accepted from
//! recordings or across a command connection. The SDK owns storage while Rust checks the
//! stack and can move it on nested calls. Publish PC, SP
//! and FP before entering a callback and reload them after a frame change.
//! Instruction lengths and stack slots are measured in 32-bit words, even
//! for pointers and doubles. Wider accesses must therefore be unaligned.
//! The low word of the value register is independently addressable.
pub(crate) mod active;
mod arguments;
mod boundary;
mod callbacks;
mod calls;
mod context;
mod descriptors;
pub(crate) mod exception;
mod execute;
mod frames;
pub(crate) mod gc;
pub use boundary::{Scheduled, begin_step, finalize_step};
pub(crate) mod generic;
mod host;
mod inspect;
pub(crate) mod lifetime;
mod limits;
mod locals;
mod metadata;
pub(crate) mod object;
pub use gc::order::{capture_order, completed, restore_order};
pub use object::reconstruct;

/// Once the restored graph owns all of its references, drop discarded
/// cyclic objects before their destructors could run in a later tick.
///
/// # Safety
/// The engine must be live and on the thread rebuilding its script graph.
/// No references to discarded objects may remain across collection.
pub unsafe fn finish_reconstruction(engine: Ptr) {
    if object::restoring() && !engine.is_null() {
        // SAFETY: The caller retained the engine until the restored graph was published.
        unsafe {
            gc::collect(engine.add(sdk::COLLECTOR), sdk::GC_FULL, 1);
        }
    }
}
use crate::opcode;
pub(crate) mod powers;
mod prepare;
use crate::protect;
pub(crate) mod registration;
mod result;
use crate::sdk;
mod signals;
mod sysv;
mod unwind;

use callbacks::line as lich_as_line;
use descriptors::*;
use frames::{lich_as_call, lich_as_method, lich_as_pop_frame};
use host::*;
use metadata::{lich_as_args, lich_as_result_size, lich_as_result_type, lich_as_stack_result};
use opcode::Op;
use std::ptr;

type Ptr = *mut u8;
type Word = *mut u32;
const NULL: Ptr = ptr::null_mut();
#[repr(C)]
struct Registers {
    program: Word,
    frame: Word,
    stack: Word,
    value: u64,
    object: Ptr,
    object_type: Ptr,
    dispatch: std::sync::atomic::AtomicBool,
    context: Ptr,
}
const _: () = {
    assert!(size_of::<Registers>() == 64);
    assert!(std::mem::offset_of!(Registers, stack) == 16);
    assert!(std::mem::offset_of!(Registers, value) == 24);
    assert!(std::mem::offset_of!(Registers, dispatch) == 48);
};
#[repr(u32)]
#[derive(Debug, Clone, Copy)]
enum Fault {
    Null = 0,
    DivideByZero,
    DivideOverflow,
    PowerOverflow,
    Unbound,
    Invalid,
    Allocation,
    Stop,
}

type Step<T = ()> = Result<T, Fault>;
// A VM load can only yield one of these scalar types. Copy alone also
// admits references, enums with invalid discriminants and oversized records.
// Keep the set sealed and use the opcode to select the actual operand width.
mod decoded {
    pub(super) trait Scalar: sealed::Value + Copy {}
    impl<T: sealed::Value + Copy> Scalar for T {}
    mod sealed {
        pub trait Value {}
        macro_rules! values {
            ($($ty:ty),+ $(,)?) => {$(impl Value for $ty {})+};
        }
        values!(
            i8,
            u8,
            i16,
            u16,
            i32,
            u32,
            i64,
            u64,
            f32,
            f64,
            usize,
            isize,
            super::super::Ptr,
            super::super::Word
        );
    }
}
use decoded::Scalar;

struct Machine {
    ctx: Ptr,
    regs: *mut Registers,
    pc: Word,
    sp: Word,
    fp: Word,
}

impl Machine {
    #[inline(always)]
    fn sync(&self) {
        // SAFETY: run_frame owns the register block until dispatch yields control.
        unsafe {
            (*self.regs).program = self.pc;
            (*self.regs).frame = self.fp;
            (*self.regs).stack = self.sp;
        }
    }
    #[inline(always)]
    fn reload(&mut self) {
        // SAFETY: Read the current frame after returning from a possible nested call.
        unsafe {
            self.pc = (*self.regs).program;
            self.fp = (*self.regs).frame;
            self.sp = (*self.regs).stack;
        }
    }
    #[inline(always)]
    fn short(&self, index: usize) -> i16 {
        // SAFETY: The opcode selects a half-word operand after its two-byte header.
        unsafe { self.pc.cast::<i16>().add(index + 1).read() }
    }
    #[inline(always)]
    fn count(&self) -> usize {
        self.short(0) as u16 as usize
    }
    #[inline(always)]
    fn local(&self, index: usize) -> Word {
        self.fp.wrapping_offset(-isize::from(self.short(index)))
    }
    #[inline(always)]
    fn get<T: Scalar>(&self, index: usize) -> T {
        // SAFETY: The compiler reserves the selected local with the opcode’s width.
        unsafe { self.local(index).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn set<T: Scalar>(&self, value: T) {
        // SAFETY: Operand zero is the writable destination of this instruction.
        unsafe { self.local(0).cast::<T>().write_unaligned(value) }
    }
    #[inline(always)]
    fn constant<T: Scalar>(&self) -> T {
        self.operand(1)
    }
    #[inline(always)]
    fn operand<T: Scalar>(&self, index: usize) -> T {
        // SAFETY: The instruction selects an initialized immediate in its bytecode.
        // A double or pointer may span two four-byte words at an odd offset.
        unsafe { self.pc.add(index).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn value<T: Scalar>(&self) -> T {
        // SAFETY: The producing opcode initialized this portion of the return register.
        unsafe { (&raw const (*self.regs).value).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn result<T: Scalar>(&self, v: T) {
        // SAFETY: Only the executing context writes the register. A Scalar fits in it.
        unsafe { (&raw mut (*self.regs).value).cast::<T>().write_unaligned(v) }
    }
    #[inline(always)]
    fn top(&self) -> Ptr {
        // SAFETY: The active opcode consumes a two-word pointer on the script stack.
        unsafe { self.sp.cast::<Ptr>().read_unaligned() }
    }
    #[inline(always)]
    fn pop(&mut self) -> Ptr {
        let p = self.top();
        self.sp = self.sp.wrapping_add(2);
        p
    }
    #[inline(always)]
    fn push<T: Scalar>(&mut self, v: T) {
        const { assert!(size_of::<T>() == 4 || size_of::<T>() == 8) }
        self.sp = self.sp.wrapping_sub(size_of::<T>() / 4);
        // SAFETY: Frame setup reserves the compiler’s maximum stack requirement.
        unsafe { self.sp.cast::<T>().write_unaligned(v) }
    }
    #[inline(always)]
    fn obj(&self, p: Ptr) {
        // SAFETY: The executing frame owns both fields of this result pair.
        unsafe {
            (*self.regs).object_type = NULL;
            (*self.regs).object = p;
        }
    }
    fn checked(p: Ptr) -> Step<Ptr> {
        if p.is_null() { Err(Fault::Null) } else { Ok(p) }
    }
    fn raise(&self, why: Fault) {
        if matches!(why, Fault::Stop) {
            return;
        }
        self.sync();
        // SAFETY: sync published the active context before raising its exception.
        unsafe { lich_as_exception(self.ctx, why) }
    }
}

// SAFETY: Only the SDK's context enters the VM. Registers are live and
// uniquely executing on this thread until return, with reentry possible
// through the SDK's explicit state stack.
unsafe fn run_frame(ctx: Ptr, regs: *mut Registers) {
    let mut vm = Machine {
        ctx,
        regs,
        pc: ptr::null_mut(),
        sp: ptr::null_mut(),
        fp: ptr::null_mut(),
    };
    vm.reload();
    // SAFETY: The caller provides an executing context and its matching registers.
    if let Err(why) = unsafe { vm.run() } {
        vm.raise(why)
    }
}
