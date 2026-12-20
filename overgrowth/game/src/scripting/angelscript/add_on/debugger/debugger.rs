//! Breakpoints and execution control.
use super::*;

#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebugger9GetEngineEv"))]
pub(super) unsafe extern "C" fn engine(this: This) -> Ptr {
    unsafe { (*this).engine }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger9SetEngineEP15asIScriptEngine")
)]
pub(super) unsafe extern "C" fn set_engine(this: This, new: Ptr) {
    unsafe {
        let old = (*this).engine;
        if old != new {
            if !old.is_null() {
                engine_release(old);
            }
            (*this).engine = new;
            if !new.is_null() {
                engine_add_ref(new);
            }
        }
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_ZN9CDebugger17AddFileBreakPointERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEi"
    )
)]
pub(super) unsafe extern "C" fn file(this: This, file: Ptr, line: i32) {
    unsafe {
        let name = trim(file_name(text::bytes(file)));
        let mut message = b"Setting break point in file '".to_vec();
        message.extend_from_slice(name);
        let _ = writeln!(message, "' at line {line}");
        from_bytes(name, |actual| {
            display(this, &message);
            storage::push(this, actual, line, false);
        });
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_ZN9CDebugger17AddFuncBreakPointERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"
    )
)]
pub(super) unsafe extern "C" fn function(this: This, name: Ptr) {
    unsafe {
        let name = trim(text::bytes(name));
        let mut message = b"Adding deferred break point for function '".to_vec();
        message.extend_from_slice(name);
        message.extend_from_slice(b"'\n");
        from_bytes(name, |actual| {
            display(this, &message);
            storage::push(this, actual, 0, true);
        });
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger15ListBreakPointsEv")
)]
pub(super) unsafe extern "C" fn list(this: This) {
    unsafe {
        let mut result = Vec::new();
        for i in 0..count(this) {
            let bp = (*this).start.add(i);
            let _ = write!(result, "{i} - ");
            result.extend_from_slice(text::bytes(bp.cast()));
            if !(*bp).function {
                let _ = write!(result, ":{}", (*bp).line);
            }
            result.push(b'\n');
        }
        display(this, &result);
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger15CheckBreakPointEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn check(this: This, ctx: Ptr) -> bool {
    unsafe {
        if ctx.is_null() {
            return false;
        }
        let mut path = NULL;
        let line = context_get_line_number(ctx, 0, NULL, addr(&mut path));
        let file = file_name(bytes(path)).to_vec();
        let f = context_get_function(ctx, 0);
        if f != (*this).last && !f.is_null() {
            for i in 0..count(this) {
                if i >= count(this) {
                    break;
                }
                let bp = (*this).start.add(i);
                let name = text::bytes(bp.cast());
                if (*bp).function {
                    if name != bytes(function_get_name(f)) {
                        continue;
                    }
                    let msg = [
                        b"Entering function '".as_slice(),
                        name,
                        b"'. Transforming it into break point\n",
                    ]
                    .concat();
                    text::assign_n(bp.cast(), file.as_ptr().cast_mut(), file.len() as u64);
                    (*bp).line = line;
                    (*bp).function = false;
                    (*bp).adjust = false;
                    display(this, &msg);
                } else if (*bp).adjust && name == file {
                    let new = function_find_next_line_with_code(f, (*bp).line);
                    if new < 0 {
                        continue;
                    }
                    (*bp).adjust = false;
                    if new != (*bp).line {
                        (*bp).line = new;
                        let mut msg = format!("Moving break point {i} in file '").into_bytes();
                        msg.extend_from_slice(&file);
                        let _ = writeln!(msg, "' to next line with code at line {new}");
                        display(this, &msg);
                    }
                }
            }
            (*this).last = f;
        }
        for i in 0..count(this) {
            let bp = (*this).start.add(i);
            if !(*bp).function && (*bp).line == line && text::bytes(bp.cast()) == file {
                let mut msg = format!("Reached break point {i} in file '").into_bytes();
                msg.extend_from_slice(&file);
                let _ = writeln!(msg, "' at line {line}");
                display(this, &msg);
                return true;
            }
        }
        false
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger12LineCallbackEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn line(this: This, ctx: Ptr) {
    unsafe {
        if ctx.is_null() || context_get_state(ctx) != 6 {
            return;
        }
        let level = (*this).level;
        let wait = match (*this).action {
            0 => true,
            1 => {
                call::check(this.cast(), ctx);
                false
            }
            2 => context_get_callstack_size(ctx) > level,
            3 => context_get_callstack_size(ctx) >= level,
            _ => false,
        };
        if wait && !call::check(this.cast(), ctx) {
            return;
        }
        let mut msg = Vec::new();
        frame(&mut msg, ctx, 0);
        display(this, &msg);
        call::commands(this.cast(), ctx);
    }
}

unsafe fn frame(msg: &mut Vec<u8>, ctx: Ptr, n: u32) {
    unsafe {
        let mut path = NULL;
        let line = context_get_line_number(ctx, n, NULL, addr(&mut path));
        msg.extend_from_slice(if path.is_null() {
            b"{unnamed}"
        } else {
            bytes(path)
        });
        let _ = write!(msg, ":{line}; ");
        let f = context_get_function(ctx, n);
        if !f.is_null() {
            msg.extend_from_slice(bytes(function_get_declaration_default(f)));
        }
        msg.push(b'\n');
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger14PrintCallstackEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn stack(this: This, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let mut msg = Vec::new();
        for n in 0..context_get_callstack_size(ctx) {
            frame(&mut msg, ctx, n);
        }
        display(this, &msg);
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger14ListStatisticsEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn statistics(this: This, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let (mut size, mut destroyed, mut detected, mut created, mut removed) =
            (0u32, 0u32, 0u32, 0u32, 0u32);
        engine_get_gc_statistics(
            context_get_engine(ctx),
            addr(&mut size),
            addr(&mut destroyed),
            addr(&mut detected),
            addr(&mut created),
            addr(&mut removed),
        );
        display(this,format!("Garbage collector:\n current size:          {size}\n total destroyed:       {destroyed}\n total detected:        {detected}\n new objects:           {created}\n new objects destroyed: {removed}\n").as_bytes());
    }
}
