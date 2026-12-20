//! Script class instances. Altered from AngelScript 2.32 as_scriptobject.cpp
//! Copyright (c) 2003–2017 Andreas Jonsson, see LICENSE.
//!
//! The compiler owns the class and field descriptors. Each allocation holds
//! one reference to its class, followed by the properties at offsets chosen
//! by the compiler. Never retain a Rust borrow of the payload over a call
//! into the VM. A method may publish its receiver or change other handles.
mod copy;
mod extra;
mod fields;
mod invoke;

use super::{metadata::Type, sdk::*, *};
use std::{
    cell::Cell,
    sync::atomic::{
        AtomicI32, AtomicU8,
        Ordering::{AcqRel, Acquire, Relaxed},
    },
};

unsafe extern "C-unwind" {
    fn lich_as_resurrection(ty: Ptr);
    #[link_name = "_ZNK11asCTypeInfo6AddRefEv"]
    fn retain_type(ty: Ptr) -> i32;
    #[link_name = "_ZNK11asCTypeInfo7ReleaseEv"]
    fn release_type(ty: Ptr) -> i32;
    #[link_name = "_ZNK11asCTypeInfo9GetTypeIdEv"]
    fn id_of(ty: Ptr) -> i32;
    #[link_name = "_ZNK15asCScriptEngine9CallAllocEPK13asCObjectType"]
    pub(super) fn alloc(engine: Ptr, ty: Ptr) -> Ptr;
    #[link_name = "_ZNK15asCScriptEngine8CallFreeEPv"]
    pub(super) fn free(engine: Ptr, data: Ptr);
    #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvi"]
    pub(super) fn method(engine: Ptr, data: Ptr, id: i32);
    #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvS0_i"]
    fn method_with(engine: Ptr, data: Ptr, arg: Ptr, id: i32);
}

// On the Linux x86-64 ABI the two object flags share the byte after
// refCount. A simultaneous retain may clear the GC mark but must never
// undo a transition to zero references. No other SDK code touches this
// byte once the object has been published.
const MARKED: u8 = 1;
const DEAD: u8 = 2;
const _: () = assert!(OBJECT_STATE + 1 == FINALIZED);

unsafe fn dying(obj: Ptr) -> bool {
    unsafe { AtomicU8::from_ptr(obj.add(OBJECT_STATE)).load(Acquire) & DEAD != 0 }
}

unsafe fn clear_mark(obj: Ptr) {
    unsafe {
        AtomicU8::from_ptr(obj.add(OBJECT_STATE)).fetch_and(!MARKED, Relaxed);
    }
}

pub(super) unsafe fn has_finalizer(mut ty: Ptr) -> bool {
    unsafe {
        while !ty.is_null() {
            if field::<i32>(ty, DESTRUCT) != 0 {
                return true;
            }
            ty = field(ty, sdk::PARENT);
        }
        false
    }
}

thread_local! {
    // Checkpoint hydration replaces graphs from discarded history. Native
    // resource destruction still runs, but gameplay callbacks from those
    // graphs must never write to the just-restored world.
    static RESTORING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn restoring() -> bool {
    RESTORING.get()
}

pub(crate) fn reconstruct<T>(f: impl FnOnce() -> T) -> T {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            RESTORING.set(self.0);
        }
    }
    let _restore = Reset(RESTORING.replace(true));
    f()
}

#[unsafe(export_name = "_Z22ScriptObject_ConstructP13asCObjectTypeP15asCScriptObject")]
pub(super) unsafe extern "C-unwind" fn construct(ty: Ptr, p: Ptr) {
    unsafe { new(p, ty, true) };
}

#[unsafe(export_name = "_Z33ScriptObject_ConstructUnitializedP13asCObjectTypeP15asCScriptObject")]
unsafe extern "C-unwind" fn uninitialized(ty: Ptr, p: Ptr) {
    unsafe { new(p, ty, false) };
}

unsafe fn lich_as_object_init(obj: Ptr, ty: Ptr, init: bool) {
    unsafe {
        obj.add(OBJECT_REFS).cast::<i32>().write(1);
        obj.add(OBJECT_STATE).write(0);
        retain_type(ty);
        let engine = field::<Ptr>(ty, TYPE_ENGINE);
        if has_finalizer(ty) {
            gc::Collector::track_finalizer(engine);
        }
        if field::<u32>(ty, FLAGS) & TRACED != 0 {
            gc::add(engine.add(COLLECTOR), obj, ty);
        }
        let size = field::<u32>(ty, SIZE) as usize;
        obj.add(OBJECT_BYTES).write_bytes(0, size - OBJECT_BYTES);
        if !init {
            // Constructors initialize ordinary fields in bytecode. Only
            // uninitialized shells need recursively allocated value members.
            fields::initialize(obj, engine);
        }
    }
}

unsafe fn lich_as_object_finish(obj: Ptr) {
    unsafe {
        let ty = class(obj);
        let engine = field::<Ptr>(ty, TYPE_ENGINE);
        extra::cleanup(obj, engine);
        fields::destroy(obj, engine);
        release_type(ty);
        obj.add(CLASS).cast::<Ptr>().write(NULL);
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject8DestructEv")]
unsafe extern "C-unwind" fn destruct(obj: Ptr) {
    unsafe {
        drop_members(obj);
        lifetime::lich_as_delete_array(obj);
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject13GetObjectTypeEv")]
unsafe extern "C" fn class(obj: Ptr) -> Ptr {
    unsafe { field(obj, CLASS) }
}
#[unsafe(export_name = "_ZNK15asCScriptObject9GetEngineEv")]
unsafe extern "C" fn engine_of(obj: Ptr) -> Ptr {
    unsafe { field(class(obj), TYPE_ENGINE) }
}
#[unsafe(export_name = "_ZNK15asCScriptObject9GetTypeIdEv")]
unsafe extern "C-unwind" fn type_id(obj: Ptr) -> i32 {
    unsafe { id_of(class(obj)) }
}

#[unsafe(export_name = "_ZNK15asCScriptObject6AddRefEv")]
unsafe extern "C-unwind" fn lich_as_object_retain(obj: Ptr) -> i32 {
    unsafe {
        if dying(obj) && !class(obj).is_null() && !engine_of(obj).is_null() {
            lich_as_resurrection(class(obj));
        }
        clear_mark(obj);
        AtomicI32::from_ptr(obj.add(OBJECT_REFS).cast()).fetch_add(1, Relaxed) + 1
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject7ReleaseEv")]
unsafe extern "C-unwind" fn release(obj: Ptr) -> i32 {
    unsafe {
        clear_mark(obj);
        if count(obj) == 1 {
            extra::expire(obj);
            if count(obj) == 1 {
                finalize(obj);
            }
        }
        // A script destructor can resurrect this object. Do the real
        // decrement only after the method has returned.
        let left = AtomicI32::from_ptr(obj.add(OBJECT_REFS).cast()).fetch_sub(1, AcqRel) - 1;
        if left == 0 && AtomicU8::from_ptr(obj.add(OBJECT_STATE)).fetch_or(DEAD, AcqRel) & DEAD == 0
        {
            destruct(obj);
        }
        left
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject14CallDestructorEv")]
unsafe extern "C-unwind" fn finalize(obj: Ptr) {
    unsafe {
        if obj.add(FINALIZED).cast::<bool>().replace(true) || restoring() {
            return;
        }
        invoke::finalizers(obj);
    }
}
#[unsafe(export_name = "_ZN15asCScriptObject11GetRefCountEv")]
unsafe extern "C" fn count(obj: Ptr) -> i32 {
    unsafe { AtomicI32::from_ptr(obj.add(OBJECT_REFS).cast()).load(Acquire) }
}
#[unsafe(export_name = "_ZN15asCScriptObject7SetFlagEv")]
unsafe extern "C" fn mark(obj: Ptr) {
    unsafe {
        AtomicU8::from_ptr(obj.add(OBJECT_STATE)).fetch_or(MARKED, Relaxed);
    }
}
#[unsafe(export_name = "_ZN15asCScriptObject7GetFlagEv")]
unsafe extern "C" fn marked(obj: Ptr) -> bool {
    unsafe { AtomicU8::from_ptr(obj.add(OBJECT_STATE)).load(Relaxed) & MARKED != 0 }
}

pub(crate) const METHODS: [*const (); 15] = [
    lich_as_object_retain as *const (),
    release as *const (),
    extra::weak_ref as *const (),
    type_id as *const (),
    class as *const (),
    fields::len as *const (),
    fields::property_type as *const (),
    fields::property_name as *const (),
    fields::address as *const (),
    engine_of as *const (),
    copy::copy_from as *const (),
    extra::set_user as *const (),
    extra::user as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("15asCScriptObject","15asIScriptObject"; @table 15, METHODS);
#[unsafe(export_name = "_ZN15asCScriptObjectC1EP13asCObjectTypeb")]
pub(crate) unsafe extern "C-unwind" fn new(this: Ptr, ty: Ptr, construct: bool) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(CLASS).cast::<Ptr>().write(ty);
        this.add(FINALIZED).cast::<bool>().write(false);
        this.add(EXTRA).cast::<Ptr>().write(NULL);
        lich_as_object_init(this, ty, construct);
    }
}
#[unsafe(export_name = "_ZN15asCScriptObjectC2EP13asCObjectTypeb")]
unsafe extern "C-unwind" fn new_base(this: Ptr, ty: Ptr, construct: bool) {
    unsafe { new(this, ty, construct) }
}
#[unsafe(export_name = "_ZN15asCScriptObjectD1Ev")]
pub(crate) unsafe extern "C-unwind" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        lich_as_object_finish(this);
    }
}
#[unsafe(export_name = "_ZN15asCScriptObjectD2Ev")]
unsafe extern "C-unwind" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN15asCScriptObjectD0Ev")]
unsafe extern "C-unwind" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::script_vm::lifetime::sdk_delete(this, 32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_destructor_is_visible_from_a_script_subclass() {
        let mut parent = [0u64; 61];
        let mut child = [0u64; 61];
        let base = parent.as_mut_ptr().cast::<u8>();
        let ty = child.as_mut_ptr().cast::<u8>();
        unsafe {
            ty.add(sdk::PARENT).cast::<Ptr>().write(base);
            assert!(!has_finalizer(ty));
            base.add(DESTRUCT).cast::<i32>().write(23);
            assert!(has_finalizer(ty));
            ty.add(sdk::PARENT).cast::<Ptr>().write(NULL);
            assert!(!has_finalizer(ty));
        }
    }
}
