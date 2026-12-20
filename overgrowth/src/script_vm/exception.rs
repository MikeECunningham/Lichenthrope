//! Exception capture and debugger queries. Altered from AngelScript 2.32.
//! See LICENSE. Capture the throw site while registers still point there,
//! before the handler can call another script or unwind the stack.
use super::{context::EXCEPTION, sdk::*, *};

unsafe extern "C-unwind" {
    #[link_name = "_ZN9asCStringaSEPKc"]
    fn assign_string(output: Ptr, msg: Ptr) -> Ptr;
}

use super::signals::state;

#[unsafe(export_name = "_ZN10asCContext12SetExceptionEPKc")]
pub(super) unsafe extern "C-unwind" fn set_exception(ctx: Ptr, descr: Ptr) -> i32 {
    unsafe {
        if field::<Ptr>(ctx, CALLING).is_null() {
            return -1;
        }
        raise(ctx, descr);
        0
    }
}

#[unsafe(export_name = "_ZN10asCContext20SetInternalExceptionEPKc")]
pub(super) unsafe extern "C-unwind" fn raise(ctx: Ptr, descr: Ptr) {
    unsafe {
        if field::<bool>(ctx, IN_EXCEPTION) {
            return;
        }
        let regs = ctx.add(REGS).cast::<Registers>();
        signals::set_state(ctx, EXCEPTION);
        signals::dispatch(ctx, true);
        assign_string(ctx.add(EXCEPTION_STRING), descr);
        let f = field::<Ptr>(ctx, CURRENT);
        let (id, (line, column, section)) = if f.is_null() {
            (0, (0, 0, -1))
        } else {
            (
                field::<i32>(f, ID),
                inspect::location(f, (*regs).program, false).unwrap_or((0, 0, 0)),
            )
        };
        ctx.add(EXCEPTION_FUNCTION).cast::<i32>().write(id);
        ctx.add(EXCEPTION_LINE).cast::<i32>().write(line);
        ctx.add(EXCEPTION_COLUMN).cast::<i32>().write(column);
        ctx.add(EXCEPTION_SECTION).cast::<i32>().write(section);
        if field::<bool>(ctx, EXCEPTION_CALLBACK) {
            callbacks::exception(ctx);
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext22GetExceptionLineNumberEPiPPKc")]
pub(super) unsafe extern "C-unwind" fn line_number(
    ctx: Ptr,
    column: *mut i32,
    name: *mut Ptr,
) -> i32 {
    unsafe {
        if state(ctx) != EXCEPTION {
            return -1;
        }
        if !column.is_null() {
            column.write(field(ctx, EXCEPTION_COLUMN));
        }
        if !name.is_null() {
            name.write(inspect::section_name(ctx, field(ctx, EXCEPTION_SECTION)));
        }
        field(ctx, EXCEPTION_LINE)
    }
}

#[unsafe(export_name = "_ZN10asCContext20GetExceptionFunctionEv")]
pub(super) unsafe extern "C-unwind" fn function(ctx: Ptr) -> Ptr {
    unsafe {
        if state(ctx) != EXCEPTION {
            return NULL;
        }
        let id = field::<u32>(ctx, EXCEPTION_FUNCTION);
        let (table, len) = array(field(ctx, ENGINE), FUNCTIONS);
        if id < len {
            table.cast::<Ptr>().add(id as usize).read()
        } else {
            NULL
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext18GetExceptionStringEv")]
pub(super) unsafe extern "C-unwind" fn message(ctx: Ptr) -> Ptr {
    unsafe {
        if state(ctx) != EXCEPTION {
            return NULL;
        }
        inspect::c_str(ctx.add(EXCEPTION_STRING))
    }
}
