//! Assignment of script objects and their fields. Altered from AngelScript
//! 2.32 as_scriptobject.cpp, copyright (c) 2003–2017 Andreas Jonsson. See ../LICENSE.
use super::*;

unsafe extern "C-unwind" {
    #[link_name = "_ZNK13asCObjectType11DerivesFromEPK11asITypeInfo"]
    fn derives_from(ty: Ptr, base: Ptr) -> bool;
}

#[unsafe(export_name = "_Z23ScriptObject_AssignmentP15asCScriptObjectS0_")]
unsafe extern "C-unwind" fn assign(other: Ptr, obj: Ptr) -> Ptr {
    unsafe { copy(obj, other) }
}

#[unsafe(export_name = "_ZN15asCScriptObject8CopyFromEP15asIScriptObject")]
pub(super) unsafe extern "C-unwind" fn copy_from(obj: Ptr, other: Ptr) -> i32 {
    unsafe {
        if other.is_null() {
            return -5;
        }
        if type_id(obj) != type_id(other) {
            return -12;
        }
        copy(obj, other);
        0
    }
}

#[unsafe(export_name = "_ZN15asCScriptObjectaSERKS_")]
unsafe extern "C-unwind" fn copy(obj: Ptr, other: Ptr) -> Ptr {
    unsafe {
        if other == obj {
            return obj;
        }
        let ty = class(obj);
        if !derives_from(class(other), ty) {
            let c = active::current();
            if !c.is_null() {
                exception::set_exception(
                    c,
                    c"Mismatching types in value assignment"
                        .as_ptr()
                        .cast_mut()
                        .cast(),
                );
            }
            return obj;
        }
        let engine = engine_of(obj);
        let f = invoke::function(engine, field(ty, COPY));
        if !f.is_null() && field::<i32>(f, KIND) != 0 {
            invoke::assign(engine, obj, other, f);
            return obj;
        }
        for i in 0..fields::len(obj) {
            let Some(p) = fields::property(obj, i) else {
                break;
            };
            let src = other.add(p.offset);
            let dst = p.slot;
            if p.function() {
                let old = dst.cast::<Ptr>().read_unaligned();
                if !old.is_null() {
                    lich_as_release_function(old);
                }
                let new = src.cast::<Ptr>().read_unaligned();
                dst.cast::<Ptr>().write_unaligned(new);
                if !new.is_null() {
                    lich_as_retain_function(new);
                }
            } else if !p.object() {
                ptr::copy(src, dst, p.ty.size as usize);
            } else if p.ty.handle {
                handle(obj, src, dst, p.ty.info, engine);
            } else if p.indirect() {
                value(
                    obj,
                    src.cast::<Ptr>().read_unaligned(),
                    p.value(),
                    p.ty.info,
                    engine,
                );
            } else {
                value(obj, src, dst, p.ty.info, engine);
            }
        }
        obj
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject10CopyObjectEPvS0_P13asCObjectTypeP15asCScriptEngine")]
unsafe extern "C-unwind" fn value(_obj: Ptr, src: Ptr, dst: Ptr, ty: Ptr, engine: Ptr) {
    unsafe {
        let id = field::<i32>(ty, COPY);
        if id != 0 {
            let f = invoke::function(engine, id);
            if !f.is_null() && field::<i32>(f, KIND) == 0 {
                method_with(engine, dst, src, id);
            } else if !f.is_null() {
                copy_from(dst, src);
            }
        } else if field::<u32>(ty, FLAGS) & POD != 0 {
            ptr::copy(src, dst, field::<u32>(ty, SIZE) as usize);
        }
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject10CopyHandleEPmS0_P13asCObjectTypeP15asCScriptEngine")]
unsafe extern "C-unwind" fn handle(_obj: Ptr, src: Ptr, dst: Ptr, ty: Ptr, engine: Ptr) {
    unsafe {
        let old = dst.cast::<Ptr>().read_unaligned();
        let release = field::<i32>(ty, RELEASE);
        if !old.is_null() && release != 0 {
            method(engine, old, release);
        }
        let new = src.cast::<Ptr>().read_unaligned();
        dst.cast::<Ptr>().write_unaligned(new);
        let retain = field::<i32>(ty, ADDREF);
        if !new.is_null() && retain != 0 {
            method(engine, new, retain);
        }
    }
}
