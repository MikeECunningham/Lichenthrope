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
mod active;
mod arguments;
mod boundary;
mod callbacks;
mod calls;
mod context;
mod descriptors;
mod exception;
mod execute;
mod frames;
mod gc;
pub(crate) use boundary::{Scheduled, begin_step, finalize_step};
mod generic;
mod host;
mod inspect;
mod lifetime;
mod limits;
mod locals;
mod metadata;
mod object;
pub(crate) use gc::order::{capture_order, completed, restore_order};
pub(crate) use object::reconstruct;

/// Once the restored graph owns all of its references, drop discarded
/// cyclic objects before their destructors could run in a later tick.
pub(crate) unsafe fn finish_reconstruction(engine: Ptr) {
    if object::restoring() && !engine.is_null() {
        unsafe {
            gc::collect(engine.add(sdk::COLLECTOR), sdk::GC_FULL, 1);
        }
    }
}
mod forms;
mod opcode;
mod powers;
mod prepare;
use lichenthrope_language::protect;
mod registration;
mod result;
mod sdk;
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
struct Machine {
    ctx: Ptr,
    regs: *mut Registers,
    pc: Word,
    sp: Word,
    fp: Word,
}

impl Machine {
    // SAFETY: all calls are internal to run, on a live compiler-owned frame.
    #[inline(always)]
    fn sync(&self) {
        unsafe {
            (*self.regs).program = self.pc;
            (*self.regs).frame = self.fp;
            (*self.regs).stack = self.sp;
        }
    }
    #[inline(always)]
    fn reload(&mut self) {
        unsafe {
            self.pc = (*self.regs).program;
            self.fp = (*self.regs).frame;
            self.sp = (*self.regs).stack;
        }
    }
    #[inline(always)]
    fn short(&self, index: usize) -> i16 {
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
    fn get<T: Copy>(&self, index: usize) -> T {
        unsafe { self.local(index).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn set<T: Copy>(&self, value: T) {
        unsafe { self.local(0).cast::<T>().write_unaligned(value) }
    }
    #[inline(always)]
    fn constant<T: Copy>(&self) -> T {
        unsafe { self.pc.add(1).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn operand<T: Copy>(&self, index: usize) -> T {
        unsafe { self.pc.add(index).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn value<T: Copy>(&self) -> T {
        unsafe { (&raw const (*self.regs).value).cast::<T>().read_unaligned() }
    }
    #[inline(always)]
    fn result<T: Copy>(&self, v: T) {
        unsafe { (&raw mut (*self.regs).value).cast::<T>().write_unaligned(v) }
    }
    #[inline(always)]
    fn top(&self) -> Ptr {
        unsafe { self.sp.cast::<Ptr>().read_unaligned() }
    }
    #[inline(always)]
    fn pop(&mut self) -> Ptr {
        let p = self.top();
        self.sp = self.sp.wrapping_add(2);
        p
    }
    #[inline(always)]
    fn push<T: Copy>(&mut self, v: T) {
        const { assert!(size_of::<T>() == 4 || size_of::<T>() == 8) }
        self.sp = self.sp.wrapping_sub(size_of::<T>() / 4);
        unsafe { self.sp.cast::<T>().write_unaligned(v) }
    }
    #[inline(always)]
    fn obj(&self, p: Ptr) {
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
    if let Err(why) = unsafe { vm.run() } {
        vm.raise(why)
    }
}
