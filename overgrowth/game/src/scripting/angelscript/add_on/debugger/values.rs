//! Type-aware, bounded inspection. Script identifiers and native names
//! are raw bytes. Only diagnostic addresses are rendered as pointers.
use super::super::scriptstdstring::general;
use super::*;

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_ZN9CDebugger24RegisterToStringCallbackEPK11asITypeInfoPFNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPviPS_E"
    )
)]
pub(super) unsafe extern "C" fn register(this: This, ty: Ptr, callback: Ptr) {
    unsafe {
        storage::insert(this, ty, callback);
    }
}

fn append_string(out: &mut Vec<u8>, fill: impl FnOnce(Ptr)) {
    let mut result = [0u64; 4];
    fill(addr(&mut result));
    unsafe {
        out.extend_from_slice(text::bytes(addr(&mut result)));
        text::destroy(addr(&mut result));
    }
}

unsafe fn append(out: &mut Vec<u8>, this: This, value: Ptr, id: i32, depth: i32, engine: Ptr) {
    append_string(out, |s| unsafe {
        call::format(s, this.cast(), value, id as u32, depth, engine)
    });
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger8ToStringB5cxx11EPvjiP15asIScriptEngine")
)]
pub(super) unsafe extern "C" fn to_string(
    s: Ptr,
    this: This,
    value: Ptr,
    id: u32,
    depth: i32,
    engine: Ptr,
) -> Ptr {
    unsafe {
        let mut result = describe(
            this,
            value,
            id,
            depth,
            if engine.is_null() {
                (*this).engine
            } else {
                engine
            },
        );
        text::from_bytes(s, result.as_mut_ptr(), result.len() as u64);
        s
    }
}

unsafe fn describe(this: This, value: Ptr, id: u32, depth: i32, engine: Ptr) -> Vec<u8> {
    unsafe {
        if value.is_null() {
            return b"<null>".to_vec();
        }
        let mut out = Vec::new();
        macro_rules! read {
            ($t:ty) => {
                value.cast::<$t>().read_unaligned()
            };
        }
        match id {
            0 => return b"<void>".to_vec(),
            1 => return (read!(u8) != 0).to_string().into_bytes(),
            2 => return read!(i8).to_string().into_bytes(),
            3 => return read!(i16).to_string().into_bytes(),
            4 => return read!(i32).to_string().into_bytes(),
            5 => return read!(i64).to_string().into_bytes(),
            6 => return read!(u8).to_string().into_bytes(),
            7 => return read!(u16).to_string().into_bytes(),
            8 => return read!(u32).to_string().into_bytes(),
            9 => return read!(u64).to_string().into_bytes(),
            10 => return general(read!(f32) as f64).into_bytes(),
            11 => return general(read!(f64)).into_bytes(),
            _ if id & 0x1c00_0000 == 0 => {
                let current = read!(u32);
                let _ = write!(out, "{current}");
                if !engine.is_null() {
                    let t = engine_get_type_info_by_id(engine, id as i32);
                    if !t.is_null() {
                        for i in (0..type_info_get_enum_value_count(t)).rev() {
                            let mut num = 0i32;
                            let name = type_info_get_enum_value_by_index(t, i, addr(&mut num));
                            if num as u32 == current {
                                out.extend_from_slice(b", ");
                                out.extend_from_slice(bytes(name));
                                break;
                            }
                        }
                    }
                }
                return out;
            }
            _ => {}
        }
        let obj = if id & 0x4000_0000 != 0 {
            read!(Ptr)
        } else {
            value
        };
        let script = id & 0x0800_0000 != 0;
        let ty = if script {
            if obj.is_null() {
                return b"{0}".to_vec();
            }
            object_get_object_type(obj)
        } else if engine.is_null() {
            return b"{no engine}".to_vec();
        } else {
            engine_get_type_info_by_id(engine, id as i32)
        };
        if ty.is_null() {
            return b"<unknown>".to_vec();
        }
        let flags = type_info_get_flags(ty);
        if script || flags & 1 != 0 {
            if obj.is_null() {
                return b"{0}".to_vec();
            }
            let _ = write!(out, "{{{obj:p}}}");
        }
        if script && depth > 0 {
            for i in 0..object_get_property_count(obj) {
                out.extend_from_slice(if i == 0 { b" " } else { b", " });
                out.extend_from_slice(bytes(type_info_get_property_declaration(ty, i, false)));
                out.extend_from_slice(b" = ");
                append(
                    &mut out,
                    this,
                    object_get_address_of_property(obj, i),
                    object_get_property_type_id(obj, i),
                    depth - 1,
                    type_info_get_engine(ty),
                );
            }
        } else if !script && !obj.is_null() {
            let mut cb = storage::lookup(this, ty);
            if cb.is_null() && flags & 64 != 0 {
                cb = storage::lookup(
                    this,
                    engine_get_type_info_by_name(engine, type_info_get_name(ty)),
                );
            }
            if !cb.is_null() {
                if flags & 1 != 0 {
                    out.push(b' ');
                }
                let callback: unsafe extern "C" fn(Ptr, Ptr, i32, This) -> Ptr =
                    std::mem::transmute(cb);
                append_string(&mut out, |s| {
                    callback(s, obj, depth, this);
                });
            }
        }
        out
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger20ListMemberPropertiesEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn members(this: This, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let p = context_get_this_pointer(ctx, 0);
        if !p.is_null() {
            let mut result = b"this = ".to_vec();
            append(
                &mut result,
                this,
                p,
                context_get_this_type_id(ctx, 0),
                3,
                context_get_engine(ctx),
            );
            result.push(b'\n');
            display(this, &result);
        }
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger18ListLocalVariablesEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn locals(this: This, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let f = context_get_function(ctx, 0);
        if f.is_null() {
            return;
        }
        let mut out = Vec::new();
        for i in 0..function_get_var_count(f) {
            if context_is_var_in_scope(ctx, i, 0) {
                out.extend_from_slice(bytes(function_get_var_decl(f, i, false)));
                out.extend_from_slice(b" = ");
                append(
                    &mut out,
                    this,
                    context_get_address_of_var(ctx, i, 0),
                    context_get_var_type_id(ctx, i, 0),
                    3,
                    context_get_engine(ctx),
                );
                out.push(b'\n');
            }
        }
        display(this, &out);
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN9CDebugger19ListGlobalVariablesEP16asIScriptContext")
)]
pub(super) unsafe extern "C" fn globals(this: This, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let f = context_get_function(ctx, 0);
        if f.is_null() {
            return;
        }
        let module = function_get_module(f);
        if module.is_null() {
            return;
        }
        let mut out = Vec::new();
        for i in 0..module_get_global_var_count(module) {
            let mut id = 0i32;
            module_get_global_var(module, i, NULL, NULL, addr(&mut id), NULL);
            out.extend_from_slice(bytes(module_get_global_var_declaration(module, i, false)));
            out.extend_from_slice(b" = ");
            append(
                &mut out,
                this,
                module_get_address_of_global_var(module, i),
                id,
                3,
                context_get_engine(ctx),
            );
            out.push(b'\n');
        }
        display(this, &out);
    }
}

unsafe fn variable(ctx: Ptr, scope: &[u8], name: &[u8]) -> Option<(Ptr, i32)> {
    unsafe {
        let f = context_get_function(ctx, 0);
        if f.is_null() {
            return None;
        }
        if scope.is_empty() {
            for i in (0..function_get_var_count(f)).rev() {
                if context_is_var_in_scope(ctx, i, 0)
                    && name == bytes(context_get_var_name(ctx, i, 0))
                {
                    let p = context_get_address_of_var(ctx, i, 0);
                    if !p.is_null() {
                        return Some((p, context_get_var_type_id(ctx, i, 0)));
                    }
                }
            }
            if !function_get_object_type(f).is_null() {
                let obj = context_get_this_pointer(ctx, 0);
                let ty = context_get_this_type_id(ctx, 0);
                if name == b"this" {
                    return Some((obj, ty));
                }
                let t = engine_get_type_info_by_id(context_get_engine(ctx), ty);
                if !t.is_null() && !obj.is_null() {
                    for i in 0..type_info_get_property_count(t) {
                        let (mut key, mut id, mut offset, mut reference, mut base, mut indirect) =
                            (NULL, 0i32, 0i32, false, 0i32, false);
                        type_info_get_property(
                            t,
                            i,
                            addr(&mut key),
                            addr(&mut id),
                            NULL,
                            NULL,
                            addr(&mut offset),
                            addr(&mut reference),
                            NULL,
                            addr(&mut base),
                            addr(&mut indirect),
                        );
                        if name != bytes(key) {
                            continue;
                        }
                        let mut p = obj.offset(base as isize);
                        if indirect {
                            p = p.cast::<Ptr>().read_unaligned();
                        }
                        if p.is_null() {
                            return None;
                        }
                        p = p.offset(offset as isize);
                        if reference {
                            p = p.cast::<Ptr>().read_unaligned();
                        }
                        return Some((p, id));
                    }
                }
            }
        }
        let ns = match scope {
            b"" => bytes(function_get_namespace(f)),
            b"::" => b"",
            _ => scope,
        };
        let module = function_get_module(f);
        if !module.is_null() {
            for i in 0..module_get_global_var_count(module) {
                let (mut key, mut space, mut id) = (NULL, NULL, 0i32);
                module_get_global_var(
                    module,
                    i,
                    addr(&mut key),
                    addr(&mut space),
                    addr(&mut id),
                    NULL,
                );
                if bytes(key) == name && bytes(space) == ns {
                    return Some((module_get_address_of_global_var(module, i), id));
                }
            }
        }
        None
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_ZN9CDebugger10PrintValueERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEP16asIScriptContext"
    )
)]
pub(super) unsafe extern "C" fn print(this: This, expr: Ptr, ctx: Ptr) {
    unsafe {
        if inactive(this, ctx) {
            return;
        }
        let e = context_get_engine(ctx);
        let mut tail = text::bytes(expr);
        let mut scope = Vec::new();
        let mut name: &[u8] = &[];
        while !tail.is_empty() {
            let mut len = 0u32;
            let kind = engine_parse_token(
                e,
                tail.as_ptr().cast_mut(),
                tail.len() as u64,
                addr(&mut len),
            );
            if len == 0 || len as usize > tail.len() {
                break;
            }
            let (token, rest) = tail.split_at(len as usize);
            match kind {
                3 => name = token,
                1 if token == b"::" => {
                    if scope.is_empty() && name.is_empty() {
                        scope.extend_from_slice(b"::");
                    } else {
                        if scope == b"::" {
                            scope.clear();
                        } else if !scope.is_empty() {
                            scope.extend_from_slice(b"::");
                        }
                        scope.extend_from_slice(name);
                    }
                    name = &[];
                }
                _ => break,
            }
            tail = rest;
        }
        if name.is_empty() {
            display(this, b"Invalid expression. Expected identifier\n");
        } else if let Some((p, id)) = variable(ctx, &scope, name)
            && !p.is_null()
        {
            let mut out = Vec::new();
            append(&mut out, this, p, id, 3, e);
            out.push(b'\n');
            display(this, &out);
        }
    }
}
