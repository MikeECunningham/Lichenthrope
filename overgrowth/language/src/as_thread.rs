//! Altered Rust implementation of AngelScript 2.32 as_thread.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! The Linux SDK shares its locks and TLS key with plugins. Keep the POSIX
//! objects in their original slots; Rust's own mutex only serializes the
//! publication and final removal of the process-wide manager. Each engine
//! or external user holds a reference for its whole period of use.
use super::{NULL, Ptr, array, as_memory, as_string};
use std::sync::{
    Mutex,
    atomic::{
        AtomicPtr,
        Ordering::{Acquire, Release},
    },
};

static CURRENT: AtomicPtr<u8> = AtomicPtr::new(NULL);
static LIFETIME: Mutex<()> = Mutex::new(());
const APP_LOCK: usize = 8;
const REFS: usize = 64;
const KEY: usize = 68;
const GUARD: usize = 72;
const MANAGER_SIZE: u64 = 112;
const THREAD_SIZE: u64 = 56;
const THREAD_STRING: usize = 32;
const NO_KEY: u32 = u32::MAX;
const INVALID_ARG: i32 = -5;
const ACTIVE: i32 = -2;
const OUT_OF_MEMORY: i32 = -27;

#[cfg(windows)]
use lichenthrope_storage::critical;
#[cfg(windows)]
use windows_sys::Win32::System::Threading::*;
#[cfg(unix)]
unsafe extern "C" {
    fn pthread_key_create(key: *mut u32, release: Option<unsafe extern "C" fn(Ptr)>) -> i32;
    fn pthread_key_delete(key: u32) -> i32;
    fn pthread_getspecific(key: u32) -> Ptr;
    fn pthread_setspecific(key: u32, data: Ptr) -> i32;
    fn pthread_mutex_init(lock: Ptr, attributes: Ptr) -> i32;
    fn pthread_mutex_destroy(lock: Ptr) -> i32;
    fn pthread_mutex_lock(lock: Ptr) -> i32;
    fn pthread_mutex_trylock(lock: Ptr) -> i32;
    fn pthread_mutex_unlock(lock: Ptr) -> i32;
    fn pthread_rwlock_init(lock: Ptr, attributes: Ptr) -> i32;
    fn pthread_rwlock_destroy(lock: Ptr) -> i32;
    fn pthread_rwlock_wrlock(lock: Ptr) -> i32;
    fn pthread_rwlock_rdlock(lock: Ptr) -> i32;
    fn pthread_rwlock_unlock(lock: Ptr) -> i32;
}

unsafe fn thread_value(key: u32) -> Ptr {
    #[cfg(windows)]
    unsafe {
        TlsGetValue(key).cast()
    }
    #[cfg(unix)]
    unsafe {
        pthread_getspecific(key)
    }
}

unsafe fn set_thread_value(key: u32, data: Ptr) -> bool {
    #[cfg(windows)]
    unsafe {
        TlsSetValue(key, data.cast()) != 0
    }
    #[cfg(unix)]
    unsafe {
        pthread_setspecific(key, data) == 0
    }
}

#[unsafe(export_name = "asGetThreadManager")]
extern "C" fn current() -> Ptr {
    CURRENT.load(Acquire)
}

crate::class::derived_class!("16asCThreadManager","16asIThreadManager"; destroy_manager, delete_manager);

#[unsafe(export_name = "_ZN16asCThreadManagerC2Ev")]
unsafe extern "C" fn init_manager_base(manager: Ptr) {
    unsafe { init_manager(manager) }
}

#[unsafe(export_name = "_ZN16asCThreadManagerC1Ev")]
unsafe extern "C" fn init_manager(manager: Ptr) {
    unsafe {
        manager.cast::<*const ()>().write(VIRTUALS);
        rw_init(manager.add(APP_LOCK));
        init(manager.add(GUARD));
        #[cfg(windows)]
        let key = TlsAlloc();
        #[cfg(unix)]
        let mut key = NO_KEY;
        #[cfg(unix)]
        if pthread_key_create(&mut key, None) != 0 {
            key = NO_KEY;
        }
        manager.add(KEY).cast::<u32>().write(key);
        manager.add(REFS).cast::<u32>().write(1);
    }
}
#[unsafe(export_name = "_ZN16asCThreadManagerD0Ev")]
unsafe extern "C" fn delete_manager(manager: Ptr) {
    unsafe {
        destroy_manager(manager);
        super::interfaces::delete(manager, MANAGER_SIZE as usize);
    }
}

#[unsafe(export_name = "_ZN16asCThreadManagerD2Ev")]
unsafe extern "C" fn destroy_manager_base(manager: Ptr) {
    unsafe { destroy_manager(manager) }
}

#[unsafe(export_name = "_ZN16asCThreadManagerD1Ev")]
unsafe extern "C" fn destroy_manager(manager: Ptr) {
    unsafe {
        manager.cast::<*const ()>().write(VIRTUALS);
        let key = manager.add(KEY).cast::<u32>().read();
        if key != NO_KEY {
            #[cfg(windows)]
            TlsFree(key);
            #[cfg(unix)]
            pthread_key_delete(key);
        }
        destroy(manager.add(GUARD));
        rw_destroy(manager.add(APP_LOCK));
    }
}

#[unsafe(export_name = "asPrepareMultithread")]
unsafe extern "C" fn setup(external: Ptr) -> i32 {
    unsafe { prepare(external) }
}
#[unsafe(export_name = "_ZN16asCThreadManager7PrepareEP16asIThreadManager")]
pub(crate) unsafe extern "C" fn prepare(external: Ptr) -> i32 {
    let _guard = LIFETIME.lock().unwrap();
    let manager = current();
    unsafe {
        if !external.is_null() && !manager.is_null() {
            return INVALID_ARG;
        }
        if manager.is_null() && external.is_null() {
            let owner = as_memory::allocate(MANAGER_SIZE);
            if owner.is_null() {
                return OUT_OF_MEMORY;
            }
            init_manager(owner);
            if owner.add(KEY).cast::<u32>().read() == NO_KEY {
                destroy_manager(owner);
                as_memory::release(owner);
                return OUT_OF_MEMORY;
            }
            CURRENT.store(owner, Release);
        } else {
            let owner = if manager.is_null() { external } else { manager };
            enter(owner.add(GUARD));
            let count = owner.add(REFS).cast::<u32>();
            count.write(count.read().wrapping_add(1));
            leave(owner.add(GUARD));
            if manager.is_null() {
                CURRENT.store(owner, Release);
            }
        }
        0
    }
}

#[unsafe(export_name = "asUnprepareMultithread")]
unsafe extern "C" fn teardown() {
    unsafe { unprepare() }
}
#[unsafe(export_name = "_ZN16asCThreadManager9UnprepareEv")]
pub(crate) unsafe extern "C" fn unprepare() {
    let guard = LIFETIME.lock().unwrap();
    let owner = current();
    if owner.is_null() {
        return;
    }
    unsafe {
        enter(owner.add(GUARD));
        let count = owner.add(REFS).cast::<u32>();
        let left = count.read() - 1;
        count.write(left);
        if left == 0 {
            CURRENT.store(NULL, Release);
        }
        leave(owner.add(GUARD));
        drop(guard);
        if left == 0 {
            // Use the retired key. A new manager may already have appeared.
            cleanup(owner);
            destroy_manager(owner);
            as_memory::release(owner);
        }
    }
}

#[unsafe(export_name = "_ZN18asCThreadLocalDataC1Ev")]
unsafe extern "C" fn init_local(local: Ptr) {
    unsafe {
        array::init(local);
        as_string::init(local.add(THREAD_STRING));
    }
}
#[unsafe(export_name = "_ZN18asCThreadLocalDataC2Ev")]
unsafe extern "C" fn init_local_base(local: Ptr) {
    unsafe { init_local(local) }
}
#[unsafe(export_name = "_ZN18asCThreadLocalDataD1Ev")]
unsafe extern "C" fn drop_local(local: Ptr) {
    unsafe {
        as_string::destroy(local.add(THREAD_STRING));
        array::Array::<Ptr>::destroy(local);
    }
}
#[unsafe(export_name = "_ZN18asCThreadLocalDataD2Ev")]
unsafe extern "C" fn drop_local_base(local: Ptr) {
    unsafe { drop_local(local) }
}

#[unsafe(export_name = "_ZN16asCThreadManager12GetLocalDataEv")]
pub(crate) unsafe extern "C" fn get_local() -> Ptr {
    let manager = current();
    if manager.is_null() {
        return NULL;
    }
    unsafe {
        let key = manager.add(KEY).cast::<u32>().read();
        let old = thread_value(key);
        if !old.is_null() {
            return old;
        }
        let local = as_memory::allocate(THREAD_SIZE);
        if local.is_null() {
            return NULL;
        }
        init_local(local);
        if !set_thread_value(key, local) {
            drop_local(local);
            as_memory::release(local);
            return NULL;
        }
        local
    }
}
#[unsafe(export_name = "asThreadCleanup")]
pub(super) unsafe extern "C" fn as_thread_cleanup() -> i32 {
    unsafe { cleanup(current()) }
}
#[unsafe(export_name = "_ZN16asCThreadManager16CleanupLocalDataEv")]
unsafe extern "C" fn cleanup_current() -> i32 {
    unsafe { as_thread_cleanup() }
}
unsafe fn cleanup(manager: Ptr) -> i32 {
    if manager.is_null() {
        return 0;
    }
    unsafe {
        let key = manager.add(KEY).cast::<u32>().read();
        let local = thread_value(key);
        if local.is_null() {
            return 0;
        }
        // A nested call into the host must not destroy the VM's active stack.
        if array::get_length(local) != 0 {
            return ACTIVE;
        }
        if !set_thread_value(key, NULL) {
            return OUT_OF_MEMORY;
        }
        drop_local(local);
        as_memory::release(local);
        0
    }
}

#[unsafe(export_name = "_ZN24asCThreadCriticalSectionC1Ev")]
pub(super) unsafe extern "C" fn init(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_mutex_init(lock, NULL);
    }
    #[cfg(windows)]
    unsafe {
        critical::init(lock);
    }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSectionC2Ev")]
unsafe extern "C" fn init_base(lock: Ptr) {
    unsafe { init(lock) }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSectionD1Ev")]
pub(super) unsafe extern "C" fn destroy(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_mutex_destroy(lock);
    }
    #[cfg(windows)]
    unsafe {
        critical::destroy(lock);
    }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSectionD2Ev")]
unsafe extern "C" fn destroy_base(lock: Ptr) {
    unsafe { destroy(lock) }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSection5EnterEv")]
pub(super) unsafe extern "C" fn enter(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_mutex_lock(lock);
    }
    #[cfg(windows)]
    unsafe {
        critical::lock(lock);
    }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSection5LeaveEv")]
pub(super) unsafe extern "C" fn leave(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_mutex_unlock(lock);
    }
    #[cfg(windows)]
    unsafe {
        critical::unlock(lock);
    }
}
#[unsafe(export_name = "_ZN24asCThreadCriticalSection8TryEnterEv")]
unsafe extern "C" fn try_enter(lock: Ptr) -> bool {
    #[cfg(unix)]
    unsafe {
        pthread_mutex_trylock(lock) == 0
    }
    #[cfg(windows)]
    unsafe {
        critical::try_lock(lock)
    }
}

#[unsafe(export_name = "_ZN22asCThreadReadWriteLockC1Ev")]
pub(crate) unsafe extern "C" fn rw_init(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_init(lock, NULL);
    }
    #[cfg(windows)]
    unsafe {
        InitializeSRWLock(lock.cast());
    }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLockC2Ev")]
unsafe extern "C" fn rw_init_base(lock: Ptr) {
    unsafe { rw_init(lock) }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLockD1Ev")]
pub(crate) unsafe extern "C" fn rw_destroy(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_destroy(lock);
    }
    #[cfg(windows)]
    let _ = lock; // SRW locks have no destructor.
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLockD2Ev")]
unsafe extern "C" fn rw_destroy_base(lock: Ptr) {
    unsafe { rw_destroy(lock) }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLock16AcquireExclusiveEv")]
pub(crate) unsafe extern "C" fn exclusive(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_wrlock(lock);
    }
    #[cfg(windows)]
    unsafe {
        AcquireSRWLockExclusive(lock.cast());
    }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLock13AcquireSharedEv")]
pub(crate) unsafe extern "C" fn shared(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_rdlock(lock);
    }
    #[cfg(windows)]
    unsafe {
        AcquireSRWLockShared(lock.cast());
    }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLock16ReleaseExclusiveEv")]
pub(crate) unsafe extern "C" fn release_write(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_unlock(lock);
    }
    #[cfg(windows)]
    unsafe {
        ReleaseSRWLockExclusive(lock.cast());
    }
}
#[unsafe(export_name = "_ZN22asCThreadReadWriteLock13ReleaseSharedEv")]
pub(crate) unsafe extern "C" fn release_read(lock: Ptr) {
    #[cfg(unix)]
    unsafe {
        pthread_rwlock_unlock(lock);
    }
    #[cfg(windows)]
    unsafe {
        ReleaseSRWLockShared(lock.cast());
    }
}

unsafe fn app(operation: unsafe extern "C" fn(Ptr)) {
    let owner = current();
    if !owner.is_null() {
        unsafe { operation(owner.add(APP_LOCK)) }
    }
}
#[unsafe(export_name = "asAcquireExclusiveLock")]
unsafe extern "C" fn lock_writer() {
    unsafe { app(exclusive) }
}
#[unsafe(export_name = "asReleaseExclusiveLock")]
unsafe extern "C" fn unlock_writer() {
    unsafe { app(release_write) }
}
#[unsafe(export_name = "asAcquireSharedLock")]
unsafe extern "C" fn lock_reader() {
    unsafe { app(shared) }
}
#[unsafe(export_name = "asReleaseSharedLock")]
unsafe extern "C" fn unlock_reader() {
    unsafe { app(release_read) }
}
