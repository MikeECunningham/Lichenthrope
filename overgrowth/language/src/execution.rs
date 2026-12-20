// These operations are part of both the game and the independent VM
// comparison binary. Keep virtual dispatch on the actual SDK receiver.
// The interpreter supplies a concrete engine, never an asIScriptEngine
// adjusted to a base subobject.
use crate::{Ptr, dispatch::*};

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_accepts(ty: Ptr, base: Ptr) -> bool {
    unsafe { c_object_type_implements(ty, base) || c_object_type_derives_from(ty, base) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_retain(obj: Ptr) {
    unsafe {
        c_script_object_add_ref(obj);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_drop_receiver(obj: Ptr) {
    unsafe {
        c_script_object_release(obj);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_retain_function(function: Ptr) {
    unsafe {
        i_script_function_add_ref(function);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_release_function(function: Ptr) {
    unsafe {
        i_script_function_release(function);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_copy_in_engine(engine: Ptr, data: Ptr, ty: Ptr) -> Ptr {
    unsafe { c_script_engine_create_script_object_copy(engine, data, ty) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_gc_step(engine: Ptr, flags: u32, steps: u32) {
    unsafe {
        c_script_engine_garbage_collect_args(engine, flags, steps);
    }
}

use crate::{
    array::{Array, Record},
    as_scriptengine::AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK,
    as_thread,
};

// The interpreter passes the array header, not the containing object.
// Preserve uninitialized words and padding without forming references
// to any of the VM's current stack values.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_grow_frames(table: Ptr, n: u32) {
    unsafe { Array::<Record<8>>::allocate_no_construct(table, n, true) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_grow_words(table: Ptr, n: u32) {
    unsafe { Array::<Record<8>>::allocate(table, n, true) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_grow_cleanup(table: Ptr, n: u32) {
    unsafe { Array::<Record<16>>::allocate(table, n, true) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_lock(engine: Ptr, write: bool) {
    unsafe {
        let lock = engine.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK);
        if write {
            as_thread::exclusive(lock)
        } else {
            as_thread::shared(lock)
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_unlock(engine: Ptr, write: bool) {
    unsafe {
        let lock = engine.add(AS_C_SCRIPT_ENGINE_ENGINE_RW_LOCK);
        if write {
            as_thread::release_write(lock)
        } else {
            as_thread::release_read(lock)
        }
    }
}

// Use the same packed descriptor accessors as the compiler for native
// parameters, to avoid inconsistent object-handle or reference flags.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_qualifiers(ty: Ptr) -> u32 {
    unsafe {
        u32::from(crate::as_datatype::reference(ty))
            | (u32::from(crate::as_datatype::object_handle(ty)) << 1)
    }
}

// The VM drives owner lifetime. Only the compiler's container code
// understands the inline headers of the call stack and host callbacks.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_context_members(ctx: Ptr) {
    use crate::{array, as_string, callable, sdk::*};
    unsafe {
        array::init(ctx.add(CALL_STACK));
        array::init(ctx.add(BLOCKS));
        as_string::init(ctx.add(EXCEPTION_STRING));
        callable::init(ctx.add(CALLBACK_LINE));
        callable::init(ctx.add(CALLBACK_EXCEPTION));
        array::init(ctx.add(USER_DATA));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_drop_context_members(ctx: Ptr) {
    use crate::{as_string, callable, sdk::*};
    unsafe {
        Array::<u64>::destroy(ctx.add(USER_DATA));
        callable::dispose(ctx.add(CALLBACK_EXCEPTION));
        callable::dispose(ctx.add(CALLBACK_LINE));
        as_string::destroy(ctx.add(EXCEPTION_STRING));
        Array::<Ptr>::destroy(ctx.add(BLOCKS));
        Array::<u64>::destroy(ctx.add(CALL_STACK));
    }
}

// Script objects allocate this sidecar only if a weak handle or host
// user data is requested. The collector expires the weak flag before drop.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_extra() -> Ptr {
    use crate::{array, as_memory, sdk::*};
    unsafe {
        let sidecar = as_memory::allocate(40);
        if !sidecar.is_null() {
            sidecar.add(EXTRA_WEAK).cast::<Ptr>().write(crate::NULL);
            array::init(sidecar.add(EXTRA_USER));
        }
        sidecar
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_drop_extra(data: Ptr) {
    unsafe {
        Array::<u64>::destroy(data.add(crate::sdk::EXTRA_USER));
        crate::as_memory::release(data);
    }
}
