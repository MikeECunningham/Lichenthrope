//! RTTI for the abstract SDK bases of Rust-owned script objects. Plugin
//! code uses these descriptors for type queries across the shared boundary.
use crate::{
    Ptr,
    class::{ROOT, Words},
};
pub(super) use lichenthrope_storage::release as delete;

macro_rules! interface {
    ($module:ident,$name:literal) => {
        mod $module {
            use super::*;
            #[unsafe(export_name=concat!("_ZTS",$name))]
            static NAME: [u8; $name.len() + 1] =
                *concat!($name, "\0").as_bytes().first_chunk().unwrap();
            #[unsafe(export_name=concat!("_ZTI",$name))]
            static INFO: Words<2> = Words([
                (&raw const ROOT).cast::<usize>().wrapping_add(2).cast(),
                NAME.as_ptr().cast(),
            ]);
        }
    };
}
interface!(thread, "16asIThreadManager");

interface!(type_info, "11asITypeInfo");

interface!(module, "15asIScriptModule");

interface!(function, "17asIScriptFunction");

interface!(engine, "15asIScriptEngine");

interface!(generic, "16asIScriptGeneric");

interface!(context, "16asIScriptContext");

interface!(object, "15asIScriptObject");
interface!(weak, "21asILockableSharedBool");
