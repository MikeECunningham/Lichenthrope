// Altered Rust implementation of Bullet 2.89 btAlignedObjectArray storage.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Arrays cross the ABI in both directions. They can point at user memory
//! (owns=false) or storage obtained through this game's aligned allocator.
//! Element lifetime is explicit. No implicit Rust allocator or destructor.
use super::bullet_memory::{allocate, release};
use std::{mem::MaybeUninit, ptr};

#[repr(C)]
pub(super) struct Array<T> {
    allocator: MaybeUninit<u8>,
    pub len: i32,
    pub cap: i32,
    pub data: *mut T,
    pub owns: bool,
}
const _: () = assert!(size_of::<Array<u8>>() == 32 && std::mem::offset_of!(Array<u8>, data) == 16);
impl<T> Default for Array<T> {
    fn default() -> Self {
        Self {
            allocator: MaybeUninit::uninit(),
            len: 0,
            cap: 0,
            data: ptr::null_mut(),
            owns: true,
        }
    }
}
impl<T> Array<T> {
    #[cfg(any(test, not(feature = "game")))]
    /// Bind an in-place deserialization view. Storage belongs to the file buffer.
    pub unsafe fn borrowed(data: *mut T, len: i32) -> Self {
        Self {
            data,
            len,
            cap: len,
            owns: false,
            allocator: MaybeUninit::uninit(),
        }
    }
    /// No destructor is invoked on the contents. The caller is responsible
    /// for relinquishing any elements with non-trivial lifetimes first.
    pub unsafe fn clear(&mut self) {
        if self.owns {
            unsafe { release(self.data.cast()) }
        }
        *self = Self::default();
    }
    /// Move a contiguous allocation of trivially relocatable elements.
    pub unsafe fn reserve(&mut self, total: i32) {
        if self.cap >= total {
            return;
        }
        let next = unsafe { new_array::<T>(total as usize) };
        if self.len > 0 {
            unsafe { ptr::copy_nonoverlapping(self.data, next, self.len as usize) }
        }
        if self.owns {
            unsafe { release(self.data.cast()) }
        }
        self.owns = true;
        self.data = next;
        self.cap = total;
    }
    /// Expose storage for the caller to immediately initialize, matching
    /// resizeNoInitialize. Shrinking retains both the allocation and capacity.
    pub unsafe fn resize_raw(&mut self, n: i32) -> *mut T {
        unsafe { self.reserve(n) };
        self.len = n;
        self.data
    }
    pub unsafe fn replace(&mut self, source: *const T, n: i32) {
        let dest = unsafe { self.resize_raw(n) };
        if n > 0 {
            unsafe { ptr::copy_nonoverlapping(source, dest, n as usize) }
        }
    }
    pub unsafe fn get(&self, i: usize) -> Option<&T> {
        (i < self.len as usize).then(|| unsafe { &*self.data.add(i) })
    }
    pub unsafe fn push(&mut self, item: T) {
        if self.cap == self.len {
            unsafe { self.reserve(self.len.checked_mul(2).expect("array overflow").max(1)) }
        }
        unsafe { self.data.add(self.len as usize).write(item) }
        self.len += 1;
    }
}
pub(super) unsafe fn new_array<T>(count: usize) -> *mut T {
    let size = size_of::<T>()
        .checked_mul(count)
        .expect("array size overflow");
    let address = unsafe { allocate(size, 16) }.cast::<T>();
    if address.is_null() {
        std::alloc::handle_alloc_error(std::alloc::Layout::from_size_align(size, 16).unwrap())
    }
    address
}
/// # Safety
/// The object must be alive and its selected virtual member have the
/// indicated signature, including the implicit first (this) argument.
pub(super) unsafe fn method<F: Copy>(object: *const std::ffi::c_void, slot: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) }
    unsafe { object.cast::<*const F>().read().add(slot).read() }
}
#[test]
fn binding_does_not_free_borrowed_first_allocation() {
    let mut on_stack = [1_u64, 2, 3];
    let mut a = Array {
        data: on_stack.as_mut_ptr(),
        owns: false,
        len: 3,
        cap: 3,
        ..Default::default()
    };
    unsafe {
        a.push(4);
        assert_eq!(a.cap, 6);
        assert_eq!(std::slice::from_raw_parts(a.data, 4), [1, 2, 3, 4]);
        a.clear();
    }
    assert!(a.data.is_null());
    assert_eq!(on_stack, [1, 2, 3]);
}
