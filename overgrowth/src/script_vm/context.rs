//! Execution and re-entry for AngelScript 2.32 contexts. See LICENSE.
//! State codes and the sentinel for an unprepared entry are public SDK ABI.
use super::*;
pub(super) const FINISHED: i32 = 0;
pub(super) const SUSPENDED: i32 = 1;
pub(super) const ABORTED: i32 = 2;
pub(super) const EXCEPTION: i32 = 3;
pub(super) const PREPARED: i32 = 4;
pub(super) const UNINITIALIZED: i32 = 5;
pub(super) const ACTIVE: i32 = 6;

const SYSTEM: i32 = 0;
const SCRIPT: i32 = 1;
pub(super) const INTERFACE: i32 = 2;
pub(super) const VIRTUAL: i32 = 3;
const IMPORTED: i32 = 5;
const DELEGATE: i32 = 6;

/// The entry point is not necessarily a script. Function handles, virtual
/// and interface members, imports and registered native functions can also
/// be prepared by game code.
unsafe fn enter(ctx: Ptr, s: &Slots) {
    unsafe {
        let r = s.regs;
        let mut f = *s.current;
        if lich_as_kind(f) == DELEGATE {
            (*r).stack = (*r).stack.sub(2);
            (*r).frame = (*r).frame.sub(2);
            (*r).stack.cast::<Ptr>().write_unaligned(lich_as_target(f));
            f = lich_as_delegate(f);
            *s.current = f;
        }
        match lich_as_kind(f) {
            VIRTUAL | INTERFACE => {
                let obj = (*r).frame.cast::<Ptr>().read_unaligned();
                if !obj.is_null() {
                    f = lich_as_dispatch(obj).entry(ctx, f)
                }
                if obj.is_null() || f.is_null() {
                    lich_as_exception(ctx, Fault::Null);
                    return;
                }
                *s.current = f;
            }
            IMPORTED => {
                f = lich_as_import(ctx, lich_as_id(f));
                if f.is_null() || lich_as_id(f) <= 0 {
                    lich_as_exception(ctx, Fault::Unbound);
                    return;
                }
                *s.current = f;
            }
            _ => {}
        }
        match lich_as_kind(f) {
            SCRIPT => frames::prepare(ctx, s, f),
            SYSTEM => {
                lich_as_system(ctx, lich_as_id(f));
                if signals::state(ctx) == ACTIVE {
                    signals::set_state(ctx, FINISHED)
                }
            }
            _ => lich_as_exception(ctx, Fault::Invalid),
        }
    }
}

// Restoring the previous active context is also required when a host
// callback unwinds across this boundary.
/// # Safety
/// This is the engine's asIScriptContext::Execute entry point. The SDK
/// owns this context and the thread-local list until control returns.
#[unsafe(export_name = "_ZN10asCContext7ExecuteEv")]
pub(super) unsafe extern "C-unwind" fn lich_as_execute(ctx: Ptr) -> i32 {
    unsafe {
        let s = lich_as_slots(ctx);
        if !matches!(signals::state(ctx), PREPARED | SUSPENDED) {
            lich_as_not_ready(ctx);
            return -4;
        }
        signals::set_state(ctx, ACTIVE);
        let active = active::Guard::new(ctx);
        if active.local.is_null() || lich_as_depth(active.local) > lich_as_limit(ctx) {
            lich_as_too_deep(ctx);
        } else if (*s.regs).program.is_null() {
            enter(ctx, &s);
        }
        // Follow the SDK's GC cadence. In particular, allocations by the
        // entry callback precede the count that controls collection steps.
        let before = if lich_as_autogc(ctx) {
            lich_as_objects(ctx)
        } else {
            0
        };
        while lich_as_active(ctx) {
            run_frame(ctx, s.regs)
        }
        let line = *s.line;
        if line {
            lich_as_line(ctx)
        }
        signals::dispatch(ctx, line);
        signals::clear_suspend(ctx);
        if lich_as_autogc(ctx) {
            let now = lich_as_objects(ctx);
            if now != 0 && !super::boundary::deferred(super::sdk::field(ctx, super::sdk::ENGINE)) {
                lich_as_collect(ctx, now.saturating_sub(before).max(1))
            }
        }
        drop(active);
        match signals::state(ctx) {
            FINISHED => {
                (*s.regs).object_type = lich_as_result_type(*s.initial);
                FINISHED
            }
            _ if signals::aborting(ctx) => {
                signals::clear_abort(ctx);
                signals::set_state(ctx, ABORTED);
                ABORTED
            }
            status @ (SUSPENDED | EXCEPTION) => status,
            _ => -1,
        }
    }
}
