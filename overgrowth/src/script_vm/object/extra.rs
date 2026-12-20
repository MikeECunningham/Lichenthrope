//! Optional per-object storage for host slots and weak handles. Altered
//! from AngelScript 2.32 as_scriptobject.cpp, copyright (c) 2003–2017
//! Andreas Jonsson. See ../LICENSE.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering::Release};

unsafe extern "C-unwind" {
    fn lich_as_extra() -> Ptr;
    fn lich_as_drop_extra(data: Ptr);
    #[link_name = "_ZN24asCThreadCriticalSectionC1Ev"]
    fn init_lock(lock: Ptr);
    #[link_name = "_ZN24asCThreadCriticalSectionD1Ev"]
    fn destroy_lock(lock: Ptr);
    #[link_name = "asAcquireSharedLock"]
    fn read_lock();
    #[link_name = "asReleaseSharedLock"]
    fn read_unlock();
    #[link_name = "asAcquireExclusiveLock"]
    fn write_lock();
    #[link_name = "asReleaseExclusiveLock"]
    fn write_unlock();
    #[link_name = "_ZN24asCThreadCriticalSection5EnterEv"]
    fn enter_weak(lock: Ptr);
    #[link_name = "_ZN24asCThreadCriticalSection5LeaveEv"]
    fn leave_weak(lock: Ptr);
}

#[unsafe(export_name = "_ZNK21asCLockableSharedBool4LockEv")]
unsafe extern "C-unwind" fn lock(flag: Ptr) {
    unsafe { enter_weak(flag.add(WEAK_LOCK)) }
}

#[unsafe(export_name = "_ZNK21asCLockableSharedBool6UnlockEv")]
unsafe extern "C-unwind" fn unlock(flag: Ptr) {
    unsafe { leave_weak(flag.add(WEAK_LOCK)) }
}

struct Lock(bool);
impl Lock {
    fn shared() -> Self {
        unsafe { read_lock() };
        Self(false)
    }
    fn exclusive() -> Self {
        unsafe { write_lock() };
        Self(true)
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            if self.0 {
                write_unlock()
            } else {
                read_unlock()
            }
        }
    }
}

unsafe fn data(obj: Ptr) -> Ptr {
    unsafe { AtomicPtr::from_ptr(obj.add(EXTRA).cast()).load(Acquire) }
}

// Caller holds the exclusive SDK lock. A final release can check for a
// weak reference without acquiring the lock on every object.
unsafe fn ensure(obj: Ptr) -> Ptr {
    unsafe {
        let mut d = data(obj);
        if d.is_null() {
            d = lich_as_extra();
            AtomicPtr::from_ptr(obj.add(EXTRA).cast()).store(d, Release);
        }
        d
    }
}
unsafe fn flag(d: Ptr) -> Ptr {
    unsafe { AtomicPtr::from_ptr(d.add(EXTRA_WEAK).cast()).load(Acquire) }
}

#[unsafe(export_name = "_ZNK15asCScriptObject11GetUserDataEm")]
pub(super) unsafe extern "C-unwind" fn user(obj: Ptr, key: usize) -> Ptr {
    unsafe {
        let _guard = Lock::shared();
        let d = data(obj);
        if d.is_null() {
            return NULL;
        }
        active::slot(d.add(EXTRA_USER), key).map_or(NULL, |p| p.read())
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject11SetUserDataEPvm")]
pub(super) unsafe extern "C-unwind" fn set_user(obj: Ptr, value: Ptr, key: usize) -> Ptr {
    unsafe {
        let _guard = Lock::exclusive();
        let d = ensure(obj);
        if d.is_null() {
            return NULL;
        }
        active::set_data(d.add(EXTRA_USER), key, value)
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject14GetWeakRefFlagEv")]
pub(super) unsafe extern "C-unwind" fn weak_ref(obj: Ptr) -> Ptr {
    unsafe {
        let _guard = Lock::exclusive();
        let d = data(obj);
        if !d.is_null() {
            let weak = flag(d);
            if !weak.is_null() {
                return weak;
            }
        }
        if dying(obj) {
            return NULL;
        }
        let d = ensure(obj);
        if d.is_null() {
            return NULL;
        }
        let weak = create();
        AtomicPtr::from_ptr(d.add(EXTRA_WEAK).cast()).store(weak, Release);
        weak
    }
}

pub(super) unsafe fn expire(obj: Ptr) {
    unsafe {
        let d = data(obj);
        if !d.is_null() {
            let weak = flag(d);
            if !weak.is_null() {
                set(weak, true)
            }
        }
    }
}

pub(super) unsafe fn cleanup(obj: Ptr, engine: Ptr) {
    unsafe {
        let d = data(obj);
        if d.is_null() {
            return;
        }
        let weak = AtomicPtr::from_ptr(d.add(EXTRA_WEAK).cast()).swap(NULL, AcqRel);
        if !weak.is_null() {
            release_weak(weak);
        }
        if !engine.is_null() {
            lifetime::dispose_slots(obj, d.add(EXTRA_USER), engine, OBJECT_CLEANUPS);
        }
        lich_as_drop_extra(d);
    }
}

#[unsafe(export_name = "asCreateLockableSharedBool")]
unsafe extern "C-unwind" fn create() -> Ptr {
    unsafe {
        let weak = lich_as_array(56);
        if !weak.is_null() {
            new(weak)
        }
        weak
    }
}
#[unsafe(export_name = "_ZNK21asCLockableSharedBool6AddRefEv")]
unsafe extern "C-unwind" fn lich_as_weak_retain(weak: Ptr) -> i32 {
    unsafe { AtomicI32::from_ptr(weak.add(WEAK_REFS).cast()).fetch_add(1, Relaxed) + 1 }
}
#[unsafe(export_name = "_ZNK21asCLockableSharedBool7ReleaseEv")]
unsafe extern "C-unwind" fn release_weak(weak: Ptr) -> i32 {
    unsafe {
        let n = AtomicI32::from_ptr(weak.add(WEAK_REFS).cast()).fetch_sub(1, AcqRel) - 1;
        if n == 0 {
            drop_members(weak);
            lifetime::lich_as_delete_array(weak)
        }
        n
    }
}
#[unsafe(export_name = "_ZNK21asCLockableSharedBool3GetEv")]
unsafe extern "C" fn get(weak: Ptr) -> bool {
    unsafe { AtomicBool::from_ptr(weak.add(WEAK_VALUE).cast()).load(Acquire) }
}
#[unsafe(export_name = "_ZN21asCLockableSharedBool3SetEb")]
unsafe extern "C-unwind" fn set(weak: Ptr, value: bool) {
    unsafe {
        lock(weak);
        AtomicBool::from_ptr(weak.add(WEAK_VALUE).cast()).store(value, Release);
        unlock(weak);
    }
}

pub(crate) const METHODS: [*const (); 8] = [
    lich_as_weak_retain as *const (),
    release_weak as *const (),
    get as *const (),
    set as *const (),
    lock as *const (),
    unlock as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("21asCLockableSharedBool","21asILockableSharedBool"; @table 8, METHODS);
#[unsafe(export_name = "_ZN21asCLockableSharedBoolC1Ev")]
pub(crate) unsafe extern "C-unwind" fn new(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(WEAK_REFS).cast::<i32>().write(1);
        this.add(WEAK_VALUE).cast::<bool>().write(false);
        init_lock(this.add(WEAK_LOCK));
    }
}
#[unsafe(export_name = "_ZN21asCLockableSharedBoolC2Ev")]
unsafe extern "C-unwind" fn new_base(this: Ptr) {
    unsafe { new(this) }
}
#[unsafe(export_name = "_ZN21asCLockableSharedBoolD1Ev")]
pub(crate) unsafe extern "C-unwind" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_lock(this.add(WEAK_LOCK));
    }
}
#[unsafe(export_name = "_ZN21asCLockableSharedBoolD2Ev")]
unsafe extern "C-unwind" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN21asCLockableSharedBoolD0Ev")]
unsafe extern "C-unwind" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::script_vm::lifetime::sdk_delete(this, 56);
    }
}
