//! Synchronization shared with SDK callers on each platform. Maintain seq_cst on
//! both sides, including failed compare-exchanges. SDK constructors own
//! the recursive mutex attributes. Never copy a live mutex or guard.
use crate::Ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering::SeqCst};

pub(crate) unsafe fn atomic_as_bool(p: Ptr) -> bool {
    unsafe { AtomicBool::from_ptr(p.cast()).load(SeqCst) }
}
pub(crate) unsafe fn atomic_assign(p: Ptr, value: bool) -> bool {
    unsafe { AtomicBool::from_ptr(p.cast()).store(value, SeqCst) }
    value
}
pub(crate) unsafe fn atomic_exchange(p: Ptr, value: bool) -> bool {
    unsafe { AtomicBool::from_ptr(p.cast()).swap(value, SeqCst) }
}
pub(crate) unsafe fn mode(p: Ptr) -> u8 {
    unsafe { AtomicU8::from_ptr(p).load(SeqCst) }
}
pub(crate) unsafe fn set_mode(p: Ptr, value: u8) -> u8 {
    unsafe { AtomicU8::from_ptr(p).store(value, SeqCst) }
    value
}
pub(crate) unsafe fn change_mode(p: Ptr, expected: Ptr, desired: u8) -> bool {
    unsafe {
        match AtomicU8::from_ptr(p).compare_exchange_weak(expected.read(), desired, SeqCst, SeqCst)
        {
            Ok(_) => true,
            Err(found) => {
                expected.write(found);
                false
            }
        }
    }
}
pub(crate) unsafe fn atomic_base_load(p: Ptr) -> u64 {
    unsafe { AtomicU64::from_ptr(p.cast()).load(SeqCst) }
}
pub(crate) unsafe fn add(p: Ptr, amount: u64) -> u64 {
    unsafe {
        AtomicU64::from_ptr(p.cast())
            .fetch_add(amount, SeqCst)
            .wrapping_add(amount)
    }
}
pub(crate) unsafe fn atomic_base_next(p: Ptr) -> u64 {
    unsafe { add(p, 1) }
}
pub(crate) unsafe fn init_atomic(p: Ptr, value: i32) {
    unsafe { p.cast::<AtomicI32>().write(AtomicI32::new(value)) }
}
pub(crate) unsafe fn atomic_base_as_int(p: Ptr) -> i32 {
    unsafe { AtomicI32::from_ptr(p.cast()).load(SeqCst) }
}
pub(crate) unsafe fn atomic_base_assign(p: Ptr, value: i32) -> i32 {
    unsafe { AtomicI32::from_ptr(p.cast()).store(value, SeqCst) }
    value
}
pub(crate) unsafe fn increment_after(p: Ptr, _: i32) -> i32 {
    unsafe { AtomicI32::from_ptr(p.cast()).fetch_add(1, SeqCst) }
}
pub(crate) unsafe fn increment_before(p: Ptr) -> i32 {
    unsafe { increment_after(p, 0).wrapping_add(1) }
}
pub(crate) unsafe fn atomic_load(p: Ptr) -> f32 {
    f32::from_bits(unsafe { AtomicU32::from_ptr(p.cast()).load(SeqCst) })
}
pub(crate) unsafe fn set_float(p: Ptr, value: f32) -> f32 {
    unsafe { AtomicU32::from_ptr(p.cast()).store(value.to_bits(), SeqCst) }
    value
}

// Several host records use a zero-filled lock without a separate constructor.
// Windows SRWLOCK_INIT and the Linux static initializer both support this.
#[cfg(windows)]
mod windows {
    use super::Ptr;
    use windows_sys::Win32::System::Threading::*;
    pub(crate) unsafe fn init_mutex(p: Ptr) {
        unsafe { InitializeSRWLock(p.cast()) }
    }
    pub(crate) unsafe fn destroy_mutex(_: Ptr) {} // No destructor for SRW locks.
    pub(crate) unsafe fn mutex_lock(p: Ptr) {
        unsafe { AcquireSRWLockExclusive(p.cast()) }
    }
    pub(crate) unsafe fn mutex_unlock(p: Ptr) {
        unsafe { ReleaseSRWLockExclusive(p.cast()) }
    }
    pub(crate) unsafe fn try_mutex(p: Ptr) -> bool {
        unsafe { TryAcquireSRWLockExclusive(p.cast()) }
    }
}
#[cfg(windows)]
pub(crate) use windows::*;
#[cfg(unix)]
pub(crate) unsafe fn try_mutex(p: Ptr) -> bool {
    unsafe { libc::pthread_mutex_trylock(p.cast()) == 0 }
}
#[cfg(unix)]
unsafe extern "C" {
    fn pthread_mutex_destroy(mutex: Ptr) -> i32;
    fn pthread_mutex_init(mutex: Ptr, attr: Ptr) -> i32;
    fn pthread_mutex_lock(mutex: Ptr) -> i32;
    fn pthread_mutex_unlock(mutex: Ptr) -> i32;
}

#[cfg(unix)]
pub(crate) unsafe fn init_mutex(p: Ptr) {
    assert_eq!(unsafe { pthread_mutex_init(p, std::ptr::null_mut()) }, 0);
}
#[cfg(unix)]
pub(crate) unsafe fn destroy_mutex(p: Ptr) {
    let status = unsafe { pthread_mutex_destroy(p) };
    debug_assert_eq!(status, 0);
}
#[cfg(unix)]
pub(crate) unsafe fn mutex_lock(p: Ptr) {
    assert_eq!(unsafe { pthread_mutex_lock(p) }, 0);
}
#[cfg(unix)]
pub(crate) unsafe fn mutex_unlock(p: Ptr) {
    assert_eq!(unsafe { pthread_mutex_unlock(p) }, 0);
}
/// The owning session must keep the mutex alive for the scope of the guard.
/// Its raw pointer also prevents moving a held lock to another thread.
#[must_use]
pub(crate) struct Guard(Ptr);

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { mutex_unlock(self.0) }
    }
}

pub(crate) unsafe fn lock(mutex: Ptr) -> Guard {
    unsafe { mutex_lock(mutex) };
    Guard(mutex)
}

pub(crate) unsafe fn init_lock_guard(guard: Ptr, p: Ptr) {
    unsafe {
        mutex_lock(p);
        guard.cast::<Ptr>().write(p);
    }
}
pub(crate) unsafe extern "C" fn drop_lock_guard(guard: Ptr) {
    unsafe { mutex_unlock(guard.cast::<Ptr>().read()) }
}

// A deferred unique_lock is allowed to leave scope without acquiring.
#[repr(C)]
struct Deferred {
    mutex: Ptr,
    held: bool,
}
pub(crate) unsafe fn init_unique_lock(guard: Ptr, p: Ptr) {
    unsafe {
        guard.cast::<Deferred>().write(Deferred {
            mutex: p,
            held: false,
        })
    }
}
pub(crate) unsafe fn unique_lock_lock(guard: Ptr) {
    unsafe {
        let state = guard.cast::<Deferred>();
        assert!(!(*state).held);
        mutex_lock((*state).mutex);
        (*state).held = true;
    }
}
pub(crate) unsafe extern "C" fn drop_unique_lock(guard: Ptr) {
    unsafe {
        let state = guard.cast::<Deferred>().read();
        if state.held {
            mutex_unlock(state.mutex);
        }
    }
}

/// The socket callback can resolve a game handle while holding the ID
/// map lock on this same thread. A normal mutex would self-deadlock.
#[cfg(unix)]
pub(crate) unsafe fn init_recursive_mutex(p: Ptr) {
    const _: () = assert!(size_of::<libc::pthread_mutex_t>() == 40);
    let mut attr = std::mem::MaybeUninit::<libc::pthread_mutexattr_t>::uninit();
    unsafe {
        assert_eq!(libc::pthread_mutexattr_init(attr.as_mut_ptr()), 0);
        assert_eq!(
            libc::pthread_mutexattr_settype(attr.as_mut_ptr(), libc::PTHREAD_MUTEX_RECURSIVE),
            0
        );
        assert_eq!(libc::pthread_mutex_init(p.cast(), attr.as_ptr()), 0);
        assert_eq!(libc::pthread_mutexattr_destroy(attr.as_mut_ptr()), 0);
    }
}

#[cfg(unix)]
#[test]
fn map_lock_allows_nested_lookup_and_releases_both_guards() {
    let mut raw = std::mem::MaybeUninit::<[u64; 5]>::uninit();
    let p = raw.as_mut_ptr().cast();
    unsafe {
        init_recursive_mutex(p);
        mutex_lock(p);
        assert!(try_mutex(p));
        mutex_unlock(p);
        mutex_unlock(p);
        destroy_mutex(p);
    }
}
