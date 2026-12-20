//! Registration order for the built-in script object. Altered from
//! AngelScript 2.32 as_scriptobject.cpp © 2003–2017 Andreas Jonsson.
//! See ../../LICENSE. Plugin binding ids depend on this exact order.
use super::*;
use crate::{as_typeinfo::AS_C_TYPE_INFO_ENGINE, callable};
use std::ffi::CStr;

const CDECL_OBJECT_LAST: u32 = 4;

unsafe extern "C-unwind" {
    #[link_name = "_Z22ScriptObject_ConstructP13asCObjectTypeP15asCScriptObject"]
    fn construct(ty: Ptr, object: Ptr);
    #[link_name = "_Z23ScriptObject_AssignmentP15asCScriptObjectS0_"]
    fn assign(other: Ptr, object: Ptr) -> Ptr;
    #[link_name = "_ZN15asCScriptObject14EnumReferencesEP15asIScriptEngine"]
    fn enumerate(object: Ptr, engine: Ptr);
    #[link_name = "_ZN15asCScriptObject17ReleaseAllHandlesEP15asIScriptEngine"]
    fn unlink(object: Ptr, engine: Ptr);
}

unsafe extern "C" {
    #[link_name = "_ZN15asCScriptObject11GetRefCountEv"]
    fn count(object: Ptr) -> i32;
    #[link_name = "_ZN15asCScriptObject7SetFlagEv"]
    fn set_mark(object: Ptr);
    #[link_name = "_ZN15asCScriptObject7GetFlagEv"]
    fn marked(object: Ptr) -> bool;
}

enum Entry {
    Direct(Ptr),
    Method(Ptr),
    Virtual(usize),
}

#[unsafe(export_name = "_Z20RegisterScriptObjectP15asCScriptEngine")]
pub(super) unsafe extern "C" fn register(engine: Ptr) {
    use Entry::*;
    unsafe {
        let ty = engine.add(AS_C_SCRIPT_ENGINE_SCRIPT_TYPE_BEHAVIOURS);
        ty.add(AS_C_TYPE_INFO_ENGINE).cast::<Ptr>().write(engine);
        ty.add(AS_C_TYPE_INFO_FLAGS)
            .cast::<u32>()
            .write(AS_OBJ_SCRIPT_OBJECT | AS_OBJ_REF | AS_OBJ_GC);
        as_string::assign_c(ty.add(AS_C_TYPE_INFO_NAME), c_text(c"$obj"));

        // The engine copies the descriptor before returning. No pointer
        // into this local record survives the registration.
        let bind = |op: u32, decl: &'static CStr, callback: Entry| {
            let mut bytes = [0u64; 5];
            let data = bytes.as_mut_ptr().cast();
            let convention = match callback {
                Direct(entry) => {
                    callable::function(data, entry);
                    CDECL_OBJECT_LAST
                }
                Virtual(slot) => {
                    callable::virtual_method(data, slot);
                    AS_CALL_THISCALL
                }
                Method(entry) => {
                    callable::direct_method(data, entry);
                    AS_CALL_THISCALL
                }
            };
            as_c_script_engine_register_behaviour_to_object_type(
                engine,
                ty,
                op,
                c_text(decl),
                data,
                convention,
                NULL,
                0,
                false,
            );
        };
        bind(
            AS_BEHAVE_CONSTRUCT,
            c"void f(int&in)",
            Direct(construct as Ptr),
        );
        bind(AS_BEHAVE_ADDREF, c"void f()", Virtual(0));
        bind(AS_BEHAVE_RELEASE, c"void f()", Virtual(1));
        let mut bytes = [0u64; 5];
        let data = bytes.as_mut_ptr().cast();
        callable::function(data, assign as Ptr);
        as_c_script_engine_register_method_to_object_type(
            engine,
            ty,
            c_text(c"int &opAssign(int &in)"),
            data,
            CDECL_OBJECT_LAST,
            NULL,
            0,
            false,
        );
        bind(AS_BEHAVE_GET_WEAKREF_FLAG, c"int &f()", Virtual(2));
        bind(AS_BEHAVE_GETREFCOUNT, c"int f()", Method(count as Ptr));
        bind(AS_BEHAVE_SETGCFLAG, c"void f()", Method(set_mark as Ptr));
        bind(AS_BEHAVE_GETGCFLAG, c"bool f()", Method(marked as Ptr));
        bind(
            AS_BEHAVE_ENUMREFS,
            c"void f(int&in)",
            Method(enumerate as Ptr),
        );
        bind(
            AS_BEHAVE_RELEASEREFS,
            c"void f(int&in)",
            Method(unlink as Ptr),
        );
    }
}
