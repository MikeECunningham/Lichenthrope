//! Prepare and retire a public script context. Altered from AngelScript
//! 2.32 as_context.cpp. Copyright (c) 2003–2017 Andreas Jonsson, see LICENSE.
use super::{
    context::{ACTIVE, FINISHED, PREPARED, SUSPENDED, UNINITIALIZED},
    sdk::*,
    *,
};

const BUSY: i32 = -2;
const NO_FUNCTION: i32 = -6;
const WRONG_ENGINE: i32 = -5;
const OUT_OF_MEMORY: i32 = -27;

// The engine can reuse an entry function across many calls without taking
// a second reference. Its receiver and return object still belong to one
// invocation and must be retired even on that fast path.
unsafe fn finish(c: Ptr) {
    unsafe {
        if !matches!(signals::state(c), FINISHED | UNINITIALIZED) {
            clean_stack(c);
        }
        result::clean_return(c);
    }
}

unsafe fn drop_receiver(s: &Slots) {
    unsafe {
        let f = *s.initial;
        if f.is_null() {
            return;
        }
        let owner = lich_as_owner(f);
        if owner.is_null() || field::<u32>(owner, FLAGS) & SCRIPT_OBJECT == 0 {
            return;
        }
        let p = (*s.regs).frame.cast::<Ptr>();
        if p.is_null() {
            return;
        }
        let obj = p.read_unaligned();
        if !obj.is_null() {
            lich_as_drop_receiver(obj);
            p.write_unaligned(NULL);
        }
    }
}

unsafe fn forget_entry(s: &Slots) {
    unsafe {
        if !(*s.initial).is_null() {
            lich_as_release_function(*s.initial);
            (*s.regs).stack = *s.original;
        }
    }
}

unsafe fn bind_entry(c: Ptr, s: &Slots, f: Ptr) -> bool {
    unsafe {
        *s.initial = f;
        lich_as_retain_function(f);
        *s.current = f;
        let receiver = !lich_as_owner(f).is_null();
        let result = lich_as_stack_result(f);
        *s.args = lich_as_args(f) + 2 * (i32::from(receiver) + i32::from(result));
        *s.result = if result { lich_as_result_size(f) } else { 0 };
        let script: Ptr = field(f, SCRIPT);
        let needed = if script.is_null() {
            0
        } else {
            field::<u32>(script, NEEDED)
        };
        let Some(size) = needed
            .checked_add(*s.args as u32)
            .and_then(|a| a.checked_add(*s.result as u32))
        else {
            return false;
        };
        frames::reserve(c, s, size)
    }
}

#[unsafe(export_name = "_ZN10asCContext7PrepareEP17asIScriptFunction")]
pub(super) unsafe extern "C-unwind" fn prepare(c: Ptr, f: Ptr) -> i32 {
    unsafe {
        let s = lich_as_slots(c);
        if f.is_null() {
            return lich_as_prepare_error(c, f, NO_FUNCTION);
        }
        if matches!(signals::state(c), ACTIVE | SUSPENDED) {
            return lich_as_prepare_error(c, f, BUSY);
        }
        finish(c);
        drop_receiver(&s);
        let r = s.regs;
        if *s.initial == f {
            *s.current = f;
            (*r).stack = *s.original;
        } else {
            if field::<Ptr>(c, ENGINE) != field::<Ptr>(f, FUNCTION_ENGINE) {
                return lich_as_prepare_error(c, f, WRONG_ENGINE);
            }
            forget_entry(&s);
            if !bind_entry(c, &s, f) {
                return OUT_OF_MEMORY;
            }
        }
        if signals::state(c) != FINISHED {
            c.add(EXCEPTION_LINE).cast::<i32>().write(-1);
            c.add(EXCEPTION_FUNCTION).cast::<i32>().write(0);
            signals::clear_abort(c);
            signals::clear_suspend(c);
            signals::dispatch(c, *s.line);
            signals::clear_external(c);
        }
        signals::set_state(c, PREPARED);
        (*r).program = ptr::null_mut();
        let args = *s.args as usize;
        let result = *s.result as usize;
        let top = (*r).stack;
        let frame = top.sub(args + result);
        *s.original = top;
        (*r).frame = frame;
        (*r).stack = frame;
        frame.write_bytes(0, args);
        if result != 0 {
            let offset = usize::from(!lich_as_owner(f).is_null());
            frame
                .cast::<Word>()
                .add(offset)
                .write_unaligned(frame.add(args));
        }
        0
    }
}

#[unsafe(export_name = "_ZN10asCContext9UnprepareEv")]
pub(super) unsafe extern "C-unwind" fn unprepare(c: Ptr) -> i32 {
    unsafe {
        let s = lich_as_slots(c);
        if matches!(signals::state(c), ACTIVE | SUSPENDED) {
            return BUSY;
        }
        // Destructors may call back into the engine, so they need the
        // context installed on the active thread even after execution ends.
        {
            let _active = active::Guard::new(c);
            finish(c);
        }
        drop_receiver(&s);
        forget_entry(&s);
        *s.initial = NULL;
        *s.current = NULL;
        c.add(EXCEPTION_FUNCTION).cast::<i32>().write(0);
        (*s.regs).program = ptr::null_mut();
        signals::set_state(c, UNINITIALIZED);
        (*s.regs).frame = ptr::null_mut();
        0
    }
}

/// Unwind one invocation, leaving the outer call's re-entry marker intact.
/// Destructors can execute scripts and grow the stack. Re-read its end
/// after every callback instead of keeping an iterator into the array.
#[unsafe(export_name = "_ZN10asCContext10CleanStackEv")]
unsafe extern "C-unwind" fn clean_stack(c: Ptr) {
    unsafe {
        c.add(IN_EXCEPTION).cast::<bool>().write(true);
        unwind::frame(c);
        signals::set_state(c, context::EXCEPTION);
        while !frames::end_frame(c) {
            lich_as_pop_frame(c);
            unwind::frame(c);
        }
        c.add(IN_EXCEPTION).cast::<bool>().write(false);
    }
}
