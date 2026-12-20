//! Object comparisons, console execution and exception reports.
use super::*;

unsafe fn comparison(engine: Ptr, id: i32, name: &[u8], ret: i32) -> Ptr {
    unsafe {
        let ty = engine_get_type_info_by_id(engine, id);
        if !ty.is_null() {
            for i in 0..type_info_get_method_count(ty) {
                let f = type_info_get_method_by_index(ty, i, true);
                let mut flags = 0u32;
                if bytes(function_get_name(f)) != name
                    || function_get_return_type_id(f, addr(&mut flags)) != ret
                    || flags != 0
                    || function_get_param_count(f) != 1
                {
                    continue;
                }
                let mut param = 0i32;
                function_get_param(f, 0, addr(&mut param), addr(&mut flags), NULL, NULL);
                // Accept in references and const inout, never writable out.
                if flags & 1 != 0 && id == param && (flags & 2 == 0 || flags & 4 != 0) {
                    return f;
                }
                break;
            }
        }
        NULL
    }
}

unsafe fn compare(engine: Ptr, a: Ptr, b: Ptr, f: Ptr, boolean: bool) -> Option<i32> {
    unsafe {
        if f.is_null() {
            return None;
        }
        let ctx = engine_create_context(engine);
        if ctx.is_null() {
            return None;
        }
        let value = (context_prepare(ctx, f) >= 0
            && context_set_object(ctx, a) >= 0
            && context_set_arg_address(ctx, 0, b) >= 0
            && context_execute(ctx) == 0)
            .then(|| {
                if boolean {
                    context_get_return_byte(ctx) as i32
                } else {
                    context_get_return_d_word(ctx) as i32
                }
            });
        context_release(ctx);
        value
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z15CompareRelationP15asIScriptEnginePvS1_iRi")
)]
unsafe extern "C" fn relation(engine: Ptr, a: Ptr, b: Ptr, id: i32, result: *mut i32) -> i32 {
    unsafe {
        let f = comparison(engine, id, b"opCmp", 4);
        if let Some(v) = compare(engine, a, b, f, false) {
            *result = v;
            0
        } else {
            -1
        }
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z15CompareEqualityP15asIScriptEnginePvS1_iRb")
)]
unsafe extern "C" fn equality(engine: Ptr, a: Ptr, b: Ptr, id: i32, result: *mut bool) -> i32 {
    unsafe {
        let f = comparison(engine, id, b"opEquals", 1);
        if f.is_null() {
            let mut r = 0;
            if relation(engine, a, b, id, &mut r) < 0 {
                return -1;
            }
            *result = r == 0;
        } else if let Some(v) = compare(engine, a, b, f, true) {
            *result = v != 0;
        } else {
            return -1;
        }
        0
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_Z13ExecuteStringP15asIScriptEnginePKcP15asIScriptModuleP16asIScriptContext"
    )
)]
pub(crate) unsafe extern "C" fn execute_string(
    engine: Ptr,
    code: Ptr,
    module: Ptr,
    ctx: Ptr,
) -> i32 {
    unsafe { execute(engine, code, NULL, 0, module, ctx) }
}

const OBJECT: i32 = 0x1c00_0000;
const HANDLE: i32 = 0x4000_0000;

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_Z13ExecuteStringP15asIScriptEnginePKcPviP15asIScriptModuleP16asIScriptContext"
    )
)]
unsafe extern "C" fn execute(
    engine: Ptr,
    code: Ptr,
    dst: Ptr,
    id: i32,
    module: Ptr,
    ctx: Ptr,
) -> i32 {
    unsafe {
        let name = c_text(c"ExecuteString");
        let decl = engine_get_type_declaration(engine, id, true);
        if decl.is_null() || code.is_null() {
            return -1;
        }
        let mut snippet = bytes(decl).to_vec();
        snippet.extend_from_slice(b" ExecuteString() {\n");
        snippet.extend_from_slice(bytes(code));
        snippet.extend_from_slice(b"\n;}\0");

        // GetModule can discard the previous temporary module and free the
        // very type being returned. Pin it over that call as in the SDK.
        let ty = if id & OBJECT != 0 {
            engine_get_type_info_by_id(engine, id)
        } else {
            NULL
        };
        if !ty.is_null() {
            type_info_add_ref(ty);
        }
        let m = if module.is_null() {
            engine_get_module(engine, name, 2)
        } else {
            module
        };
        if !ty.is_null() {
            type_info_release(ty);
        }
        if m.is_null() {
            return -1;
        }
        let mut func = NULL;
        let rc = module_compile_function(m, name, snippet.as_mut_ptr(), -1, 0, addr(&mut func));
        if rc < 0 {
            return rc;
        }
        let exec = if ctx.is_null() {
            engine_request_context(engine)
        } else {
            ctx
        };
        let mut rc = if exec.is_null() {
            -1
        } else {
            context_prepare(exec, func)
        };
        if rc >= 0 {
            rc = context_execute(exec);
            if rc == 0 && !dst.is_null() && id != 0 {
                let value = context_get_address_of_return_value(exec);
                if id & HANDLE != 0 {
                    let obj = value.cast::<Ptr>().read_unaligned();
                    dst.cast::<Ptr>().write_unaligned(obj);
                    if !obj.is_null() {
                        engine_add_ref_script_object(
                            engine,
                            obj,
                            engine_get_type_info_by_id(engine, id),
                        );
                    }
                } else if id & OBJECT != 0 {
                    engine_assign_script_object(
                        engine,
                        dst,
                        value,
                        engine_get_type_info_by_id(engine, id),
                    );
                } else {
                    let n = engine_get_size_of_primitive_type(engine, id);
                    if n > 0 {
                        std::ptr::copy_nonoverlapping(value, dst, n as usize);
                    }
                }
            }
        }
        function_release(func);
        if ctx.is_null() && !exec.is_null() {
            engine_return_context(engine, exec);
        }
        rc
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z16GetExceptionInfoB5cxx11P16asIScriptContextb")
)]
unsafe extern "C" fn exception_info(out: Ptr, ctx: Ptr, show: bool) -> Ptr {
    unsafe {
        let mut report = Vec::new();
        if context_get_state(ctx) == 3 {
            let f = context_get_exception_function(ctx);
            report.extend_from_slice(b"func: ");
            if !f.is_null() {
                report.extend_from_slice(bytes(function_get_declaration_default(f)));
            }
            report.extend_from_slice(b"\nmodl: ");
            if !f.is_null() {
                report.extend_from_slice(bytes(function_get_module_name(f)));
            }
            report.extend_from_slice(b"\nsect: ");
            if !f.is_null() {
                report.extend_from_slice(bytes(function_get_script_section_name(f)));
            }
            let _ = write!(
                report,
                "\nline: {}\ndesc: ",
                context_get_exception_line_number_default(ctx)
            );
            report.extend_from_slice(bytes(context_get_exception_string(ctx)));
            report.push(b'\n');
            if show {
                report.extend_from_slice(b"--- call stack ---\n");
                for i in 1..context_get_callstack_size(ctx) {
                    let f = context_get_function(ctx, i);
                    if f.is_null() {
                        report.extend_from_slice(b"{...script engine...}\n");
                        continue;
                    }
                    if function_get_func_type(f) == 1 {
                        report.extend_from_slice(bytes(function_get_script_section_name(f)));
                        let _ = write!(
                            report,
                            " ({}): ",
                            context_get_line_number(ctx, i, NULL, NULL)
                        );
                    } else {
                        report.extend_from_slice(b"{...application...}: ");
                    }
                    report.extend_from_slice(bytes(function_get_declaration_default(f)));
                    report.push(b'\n');
                }
            }
        }
        text::from_bytes(out, report.as_mut_ptr(), report.len() as u64);
        out
    }
}
