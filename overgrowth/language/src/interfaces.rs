//! RTTI for the abstract SDK bases of Rust-owned script objects. Plugin
//! code uses these descriptors for type queries across the shared boundary.
pub(super) use lichenthrope_storage::release as delete;

macro_rules! interface {
    ($module:ident,$name:literal) => {
        pub(crate) mod $module {
            crate::class::descriptor!($name, None);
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
