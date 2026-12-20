//! AngelScript 2.32 context interruption, altered for Lichenthrope (see
//! LICENSE). Only the executing thread owns the registers and call stack.
//! An external Suspend or Abort may set the request flags while it runs.
//! Publish them before waking the bytecode loop, including on x86-64.
use super::{
    Ptr, Registers,
    context::{ABORTED, SUSPENDED},
    sdk::*,
};
use std::sync::atomic::{
    AtomicBool, AtomicI32,
    Ordering::{AcqRel, Acquire, Release},
};

#[unsafe(export_name = "_ZNK10asCContext8GetStateEv")]
pub(super) unsafe extern "C-unwind" fn state(c: Ptr) -> i32 {
    unsafe { AtomicI32::from_ptr(c.add(STATUS).cast()).load(Acquire) }
}

pub(super) unsafe fn set_state(c: Ptr, state: i32) {
    unsafe { AtomicI32::from_ptr(c.add(STATUS).cast()).store(state, Release) }
}

pub(super) unsafe fn requested(regs: *mut Registers) -> bool {
    unsafe { (*regs).dispatch.load(Acquire) }
}

pub(super) unsafe fn dispatch(c: Ptr, value: bool) {
    unsafe {
        (*c.add(REGS).cast::<Registers>())
            .dispatch
            .store(value, Release);
    }
}

pub(super) unsafe fn interrupted(c: Ptr) -> bool {
    unsafe { AtomicBool::from_ptr(c.add(SUSPEND).cast()).load(Acquire) }
}

pub(super) unsafe fn aborting(c: Ptr) -> bool {
    unsafe { AtomicBool::from_ptr(c.add(ABORT).cast()).load(Acquire) }
}

unsafe fn flag(c: Ptr, offset: usize, value: bool) {
    unsafe {
        AtomicBool::from_ptr(c.add(offset).cast()).store(value, Release);
    }
}
pub(super) unsafe fn clear_suspend(c: Ptr) {
    unsafe { flag(c, SUSPEND, false) }
}
pub(super) unsafe fn clear_abort(c: Ptr) {
    unsafe { flag(c, ABORT, false) }
}
pub(super) unsafe fn clear_external(c: Ptr) {
    unsafe { flag(c, EXTERNAL_SUSPEND, false) }
}

unsafe fn request(c: Ptr, abort: bool) -> i32 {
    unsafe {
        if field::<Ptr>(c, ENGINE).is_null() {
            return -1;
        }
        if abort {
            flag(c, ABORT, true);
            let _ = AtomicI32::from_ptr(c.add(STATUS).cast())
                .compare_exchange(SUSPENDED, ABORTED, AcqRel, Acquire);
        }
        flag(c, EXTERNAL_SUSPEND, true);
        flag(c, SUSPEND, true);
        dispatch(c, true);
        0
    }
}
#[unsafe(export_name = "_ZN10asCContext5AbortEv")]
pub(super) unsafe extern "C-unwind" fn abort(c: Ptr) -> i32 {
    unsafe { request(c, true) }
}
#[unsafe(export_name = "_ZN10asCContext7SuspendEv")]
pub(super) unsafe extern "C-unwind" fn suspend(c: Ptr) -> i32 {
    unsafe { request(c, false) }
}
