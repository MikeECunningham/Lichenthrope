//! Object and primitive reflection shared by observations and saves. Use
//! the running VM's public interface for globals, classes and properties.
//! Type numbers have meaning only within this engine. The archive stores
//! qualified names and resolves them again in the destination module.
mod layout;
use super::{Kind, Value};
use crate::{
    NULL, Ptr,
    dispatch::script as vm,
    scripting::angelscript::{
        ascontext::{AS_CONTEXT_ENGINE, AS_CONTEXT_MODULE},
        asmodule::as_module_get_internal_script_module,
    },
};
pub(crate) use layout::forget_layout;
pub use layout::{flat_width, rebase_draw_clock, visit_globals, visit_synced};
use std::ffi::{c_char, c_void};

type Handle = *mut c_void;

const OBJECT_MASK: i32 = 0x1c00_0000;
const OBJECT_HANDLE: i32 = 0x4000_0000;
const POD: u32 = 1 << 3;
const SCRIPT_OBJECT: u32 = 1 << 21;
const ENUM: u32 = 1 << 26;
const ABSTRACT: u32 = 1 << 29;

use crate::scripting::angelscript::add_on::scriptarray::scriptarray as array;

unsafe fn module(context: Handle) -> Ptr {
    unsafe { as_module_get_internal_script_module(context.cast::<u8>().add(AS_CONTEXT_MODULE)) }
}

/// # Safety
/// The context must be live and inspected on the engine thread.
pub unsafe fn lich_ck_engine(context: Handle) -> Handle {
    unsafe {
        context
            .cast::<u8>()
            .add(AS_CONTEXT_ENGINE)
            .cast::<Handle>()
            .read()
    }
}

/// # Safety
/// Use a live context and consume the returned name before another VM call.
pub unsafe fn lich_ck_decl(script: Handle, kind: i32) -> *const c_char {
    unsafe { vm::engine_get_type_declaration(lich_ck_engine(script).cast(), kind, true).cast() }
}

/// # Safety
/// The declaration must be terminated. The context owns the module.
pub unsafe fn lich_ck_id(script: Handle, decl: *const c_char) -> i32 {
    unsafe {
        let module = module(script);
        if module.is_null() {
            return -1;
        }
        vm::module_get_type_id_by_decl(module, decl.cast_mut().cast())
    }
}

/// # Safety
/// The context must be live and inspected on the engine thread.
pub unsafe fn lich_ck_globals(script: Handle) -> u32 {
    unsafe {
        let module = module(script);
        if module.is_null() {
            0
        } else {
            vm::module_get_global_var_count(module)
        }
    }
}

/// # Safety
/// Pass a slot in the current module. Discard all borrowed data before
/// running script code. Constant globals intentionally have no writable cell.
pub unsafe fn lich_ck_global(script: Handle, slot: u32) -> Value {
    unsafe {
        let module = module(script);
        let mut value = Value::default();
        let mut constant = true;
        if !module.is_null()
            && vm::module_get_global_var(
                module,
                slot,
                (&raw mut value.name).cast(),
                NULL,
                (&raw mut value.kind).cast(),
                (&raw mut constant).cast(),
            ) >= 0
            && !constant
        {
            value.cell = vm::module_get_address_of_global_var(module, slot).cast();
        }
        value
    }
}

/// # Safety
/// Use the context that owns the type ID. The returned name is borrowed.
pub unsafe fn lich_ck_type(context: Handle, kind: i32) -> Kind {
    unsafe {
        let engine = lich_ck_engine(context).cast();
        if kind & OBJECT_MASK == 0 {
            return Kind {
                size: vm::engine_get_size_of_primitive_type(engine, kind).max(0) as u32,
                pod: true,
                ..Kind::default()
            };
        }
        let info = vm::engine_get_type_info_by_id(engine, kind);
        if info.is_null() {
            return Kind::default();
        }
        let flags = vm::type_info_get_flags(info);
        Kind {
            name: vm::type_info_get_name(info).cast(),
            size: vm::type_info_get_size(info),
            script: flags & SCRIPT_OBJECT != 0,
            handle: kind & OBJECT_HANDLE != 0,
            pod: flags & POD != 0,
            enumeration: flags & ENUM != 0,
        }
    }
}

/// # Safety
/// Supply a live script class instance.
pub unsafe fn lich_ck_properties(obj: Handle) -> u32 {
    unsafe { vm::object_get_property_count(obj.cast()) }
}
/// # Safety
/// The index is bounded by this live object's property count. The returned
/// pointers expire with that object or a recompiled class.
pub unsafe fn lich_ck_property(obj: Handle, index: u32) -> Value {
    unsafe {
        Value {
            cell: vm::object_get_address_of_property(obj.cast(), index).cast(),
            name: vm::object_get_property_name(obj.cast(), index).cast(),
            kind: vm::object_get_property_type_id(obj.cast(), index),
        }
    }
}

/// # Safety
/// Supply a live script array.
pub unsafe fn lich_ck_count(array: Handle) -> u32 {
    unsafe { array::len(array.cast()) }
}
/// # Safety
/// Supply a live script array.
pub unsafe fn lich_ck_kind(array: Handle) -> i32 {
    unsafe { array::element_id(array.cast()) }
}
/// # Safety
/// The array is exclusively owned during restoration. All earlier slot
/// pointers must be discarded before resizing.
pub unsafe fn lich_ck_resize(array: Handle, n: u32) -> bool {
    unsafe {
        if array::len(array.cast()) != n {
            array::resize(array.cast(), n);
        }
        array::len(array.cast()) == n
    }
}
/// # Safety
/// The slot is borrowed until the next array mutation or destruction.
pub unsafe fn lich_ck_slot(array: Handle, index: u32) -> Handle {
    unsafe { array::at(array.cast(), index).cast() }
}

/// Access a script array of value objects. A null table requires the
/// ordinary typed traversal instead.
///
/// # Safety
/// Use a live, unmodified array after resizing. Borrow the slots only until
/// the next VM call. Do not replace or change the ownership of any pointer.
pub unsafe fn value_cells(array: Handle, len: u32) -> *const Handle {
    unsafe { array::value_cells(array.cast(), len).cast() }
}

/// Acquire the packed storage for a script array of primitive values.
/// Returns null for mismatched dimensions or indirect elements.
///
/// # Safety
/// Supply a live script array. Use the returned bytes only until the
/// next VM call. Only restore from an archive with the same type layout.
pub unsafe fn primitive_data(array: Handle, len: u32, width: u32) -> Handle {
    unsafe { array::primitive_data(array.cast(), len, width).cast() }
}

/// # Safety
/// Supply a live script class instance, including derived instances.
pub unsafe fn lich_ck_object_id(obj: Handle) -> i32 {
    unsafe { vm::object_get_type_id(obj.cast()) }
}
/// # Safety
/// Both IDs must refer to the same live engine.
pub unsafe fn lich_ck_implements(engine: Handle, kind: i32, base: i32) -> bool {
    unsafe {
        let actual = vm::engine_get_type_info_by_id(engine.cast(), kind);
        let expected = vm::engine_get_type_info_by_id(engine.cast(), base);
        !actual.is_null()
            && !expected.is_null()
            && (vm::type_info_derives_from(actual, expected)
                || vm::type_info_implements(actual, expected))
    }
}

/// # Safety
/// Supply the live engine for this script class. The caller must fill the
/// returned object and release the initial owning reference on every path.
pub unsafe fn lich_ck_instance(engine: Handle, kind: i32) -> Handle {
    unsafe {
        let info = vm::engine_get_type_info_by_id(engine.cast(), kind);
        if info.is_null()
            || vm::type_info_get_size(info) == 0
            || vm::type_info_get_flags(info) & ABSTRACT != 0
        {
            return std::ptr::null_mut();
        }
        vm::engine_create_uninitialized_script_object(engine.cast(), info).cast()
    }
}

// The optional random draw diagnostic is kept off the gameplay path.
// Use the active VM's frames, including nested script callbacks.
pub(crate) fn describe_draw(value: i32) {
    use std::{ffi::CStr, io::Write};
    unsafe extern "C" {
        #[link_name = "asGetActiveContext"]
        fn active() -> Ptr;
    }
    unsafe {
        let context = active();
        if context.is_null() {
            return;
        }
        let mut out = std::io::stderr().lock();
        let _ = write!(out, "Script draw {value}");
        for i in 0..vm::context_get_callstack_size(context).min(7) {
            let function = vm::context_get_function(context, i);
            let name = if function.is_null() {
                NULL
            } else {
                vm::function_get_name(function)
            };
            let line = vm::context_get_line_number(context, i, NULL, NULL);
            let _ = out.write_all(b" ");
            let _ = out.write_all(if name.is_null() {
                b"?"
            } else {
                CStr::from_ptr(name.cast()).to_bytes()
            });
            let _ = write!(out, ":{line}");
        }
        let _ = writeln!(out);
    }
}
