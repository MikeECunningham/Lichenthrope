// SPDX-License-Identifier: Apache-2.0
//! Shared raw storage for objects that pass between the script VM, physics
//! and engine. New data should use Rust owners. These byte blocks are for
//! pinned records and arrays with separate in-place destruction.
#![deny(unsafe_op_in_unsafe_fn)]

use std::alloc::{Layout, handle_alloc_error};

mod callback;
pub use callback::Callback;

/// Pointer-sized words of an immutable virtual table or type descriptor.
/// Preserve pointer provenance in static initializers and never serialize
/// these addresses. Reading a word conveys no right to access its pointee.
#[repr(transparent)]
pub struct Metadata<const N: usize>(pub [*const (); N]);

// SAFETY: sharing the table only exposes immutable raw pointer values. It
// provides no operation that follows a pointer or writes through it.
unsafe impl<const N: usize> Sync for Metadata<N> {}

impl<const N: usize> Metadata<N> {
    /// Both single-inheritance descriptors and vtables have a two-word
    /// header followed by a variable number of base types or methods.
    pub const fn prefixed<const M: usize>(
        first: *const (),
        second: *const (),
        fields: [*const (); M],
    ) -> Self {
        assert!(N == M + 2);
        let mut words = [std::ptr::null(); N];
        words[0] = first;
        words[1] = second;
        let mut i = 0;
        while i < M {
            words[i + 2] = fields[i];
            i += 1;
        }
        Self(words)
    }
}

// The runtime uses byte strings for script paths. Keep arbitrary native
// bytes on Unix. On Windows use UTF-8, never a lossy conversion that could
// silently open or overwrite a different file.
#[cfg(unix)]
pub use std::os::unix::ffi::OsStrExt;

#[cfg(windows)]
pub trait OsStrExt {
    fn from_bytes(bytes: &[u8]) -> &Self;
    fn as_bytes(&self) -> &[u8];
}
#[cfg(windows)]
impl OsStrExt for std::ffi::OsStr {
    fn from_bytes(bytes: &[u8]) -> &Self {
        // A NUL is rejected by all filesystem operations.
        Self::new(std::str::from_utf8(bytes).unwrap_or("\0"))
    }
    fn as_bytes(&self) -> &[u8] {
        self.as_encoded_bytes()
    }
}

/// Convert a native Windows path to the spelling used by the game. A
/// verbatim prefix from canonicalize() cannot be combined with forward slashes.
#[cfg(windows)]
pub fn game_path(path: &std::path::Path) -> String {
    let name = path.to_string_lossy();
    if let Some(unc) = name.strip_prefix(r"\\?\UNC\") {
        format!("//{}", unc.replace('\\', "/"))
    } else {
        name.strip_prefix(r"\\?\")
            .unwrap_or(&name)
            .replace('\\', "/")
    }
}

pub fn local_time(time: libc::time_t) -> Option<libc::tm> {
    let mut tm = std::mem::MaybeUninit::uninit();
    // Both functions fill a caller-owned tm only on success.
    #[cfg(unix)]
    let ok = unsafe { !libc::localtime_r(&time, tm.as_mut_ptr()).is_null() };
    #[cfg(windows)]
    let ok = unsafe { libc::localtime_s(tm.as_mut_ptr(), &time) == 0 };
    ok.then(|| unsafe { tm.assume_init() })
}

pub fn current_thread() -> usize {
    #[cfg(unix)]
    unsafe {
        libc::pthread_self() as usize
    }
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Threading::GetCurrentThreadId() as usize
    }
}

/// Fixed-address 40-byte fields shared by the game and language SDK.
/// Each lock is initialized once by its owner and outlives all users.
#[cfg(windows)]
pub mod critical {
    use windows_sys::Win32::System::Threading::*;
    const _: () =
        assert!(size_of::<CRITICAL_SECTION>() == 40 && align_of::<CRITICAL_SECTION>() <= 8);

    /// # Safety
    /// `p` must point at an uninitialized, aligned 40-byte lock field.
    pub unsafe fn init(p: *mut u8) {
        unsafe { InitializeCriticalSection(p.cast()) }
    }
    /// # Safety
    /// `p` must be initialized, unlocked and exclusively owned.
    pub unsafe fn destroy(p: *mut u8) {
        unsafe { DeleteCriticalSection(p.cast()) }
    }
    /// # Safety
    /// `p` must be initialized and stable until the corresponding unlock.
    pub unsafe fn lock(p: *mut u8) {
        unsafe { EnterCriticalSection(p.cast()) }
    }
    /// # Safety
    /// As for [lock]. A successful acquisition needs a matching unlock.
    pub unsafe fn try_lock(p: *mut u8) -> bool {
        unsafe { TryEnterCriticalSection(p.cast()) != 0 }
    }
    /// # Safety
    /// The calling thread must hold this lock.
    pub unsafe fn unlock(p: *mut u8) {
        unsafe { LeaveCriticalSection(p.cast()) }
    }
}

/// Ordinary machine alignment only. The aligned Bullet allocator has its
/// own sized layout. A zero-length request still owns a unique allocation.
#[must_use]
pub fn try_allocate(bytes: usize) -> *mut u8 {
    if bytes > isize::MAX as usize {
        return std::ptr::null_mut();
    }
    unsafe { libc::malloc(bytes.max(1)).cast() }
}
#[must_use]
pub fn allocate(bytes: usize) -> *mut u8 {
    let p = try_allocate(bytes);
    if p.is_null() {
        handle_alloc_error(
            Layout::array::<u8>(bytes).expect("object length exceeds addressable memory"),
        );
    }
    p
}
#[must_use]
pub fn allocate_zeroed(bytes: usize) -> *mut u8 {
    let layout = Layout::array::<u8>(bytes).expect("object length exceeds addressable memory");
    let p = unsafe { libc::calloc(1, bytes.max(1)) };
    if p.is_null() {
        handle_alloc_error(layout);
    }
    p.cast()
}
#[must_use]
pub fn array(bytes: u64) -> *mut u8 {
    allocate(usize::try_from(bytes).expect("array size"))
}

/// # Safety
/// The pointer must be null or the sole owner of an allocation obtained
/// here. The caller must have dropped all initialized elements.
#[inline]
pub unsafe fn free(pointer: *mut u8) {
    unsafe { libc::free(pointer.cast()) }
}
/// # Safety
/// As for [free]. The size accompanies the pointer at typed call sites.
#[inline]
pub unsafe extern "C" fn release(pointer: *mut u8, _bytes: usize) {
    unsafe { free(pointer) }
}

/// A missing virtual implementation is an internal programming error.
#[cold]
pub extern "C" fn abstract_method() {
    eprintln!("Attempted to invoke an abstract method");
    std::process::abort();
}

// Rust records only have root and single-inheritance descriptors. The
// leading two words keep the offset of a descriptor's class tag stable.
// The optional foreign test driver needs live ABI metaclasses instead.
#[cfg(not(lich_reference_abi))]
pub static ROOT: [usize; 3] = [0, 0, 1];
#[cfg(not(lich_reference_abi))]
pub static DERIVED: [usize; 3] = [0, 0, 2];

#[cfg(lich_reference_abi)]
#[link(name = "stdc++")]
unsafe extern "C" {
    #[link_name = "_ZTVN10__cxxabiv117__class_type_infoE"]
    pub static ROOT: [usize; 3];
    #[link_name = "_ZTVN10__cxxabiv120__si_class_type_infoE"]
    pub static DERIVED: [usize; 3];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alignment_and_overflow() {
        for n in [0, 1, 2, 7, 15, 16, 512, 1025] {
            let p = allocate(n);
            assert!(p.addr().is_multiple_of(align_of::<u128>()));
            unsafe { free(p) };
        }
        assert!(try_allocate(usize::MAX).is_null());
        unsafe { free(std::ptr::null_mut()) };
    }
}
