// SPDX-License-Identifier: Apache-2.0
//! In-place byte strings shared by the simulation, script bindings and host.
//! Their layout matches the original engine for independent comparisons.
//! The short form points inside the final destination, never a stack temporary.
//! Only the active member of the final 16 bytes may be read. A heap buffer's
//! capacity excludes the trailing zero. Checked in abi/layout.cpp and against
//! both SDK compilers by checks/values.py.
use lichenthrope_storage::{allocate, release};
use std::ptr;
type Ptr = *mut u8;
const INLINE: usize = 15;
const MAX: usize = isize::MAX as usize - 1;

#[repr(C)]
pub(super) struct Span {
    pub(super) data: *const u8,
    pub(super) len: usize,
}

/// Borrowed engine text. The owner initializes it at its final address,
/// keeps its backing storage alive and invokes the in-place destructor.
/// Use an owned Vec or String for ordinary Rust data.
#[repr(C, align(8))]
pub struct Buffer(ScriptText);

// A native Buffer is pointer-aligned. Script temporaries use the same
// layout on a stack of 32-bit words, so raw operations must also work
// at a four-byte offset. Never form a &Buffer to a script stack slot.
#[repr(C, packed(4))]
pub(crate) struct ScriptText {
    data: Ptr,
    len: usize,
    tail: [std::mem::MaybeUninit<u8>; INLINE + 1],
    pinned: std::marker::PhantomData<std::marker::PhantomPinned>,
}

impl Buffer {
    /// Movable empty storage for a field awaiting in-place construction.
    /// Only bytes() and retire() accept this state. No engine
    /// operation is called until create() has installed a real pointer.
    pub(crate) const fn vacant() -> Self {
        Self(ScriptText {
            data: ptr::null_mut(),
            len: 0,
            tail: [std::mem::MaybeUninit::uninit(); INLINE + 1],
            pinned: std::marker::PhantomData,
        })
    }

    /// End the in-place lifetime before returning a message to the pool.
    pub(crate) fn retire(&mut self) {
        if !self.0.data.is_null() {
            // SAFETY: a placed field owns its storage until this call.
            unsafe { destroy(ptr::from_mut(self).cast()) };
            *self = Self::vacant();
        }
    }

    /// Borrow exactly the live bytes, including embedded zeroes.
    #[inline]
    pub fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }

    /// # Safety
    /// The destination must be writable, aligned, uninitialized and at its
    /// final address. Destroy the resulting string once, before releasing
    /// this storage. The input must not alias the destination.
    pub unsafe fn create(out: *mut Self, bytes: &[u8]) -> *mut Self {
        unsafe { ScriptText::create(out.cast(), bytes).cast() }
    }

    pub fn set(&mut self, bytes: &[u8]) {
        self.0.set(bytes);
    }
}

impl ScriptText {
    /// Borrow exactly the live bytes, including embedded zeroes.
    #[inline]
    pub fn bytes(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: initialized strings always own len bytes and a terminator.
        // Mutation requires an exclusive borrow of the same object.
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }

    /// # Safety
    /// The destination must be writable, aligned, uninitialized and at its
    /// final address. Destroy the resulting string once, before releasing
    /// this storage. The input must not alias the destination.
    pub unsafe fn create(out: *mut Self, bytes: &[u8]) -> *mut Self {
        unsafe { lich_std_create(out.cast(), bytes.as_ptr(), bytes.len()) };
        out
    }

    pub fn set(&mut self, bytes: &[u8]) {
        assert!(!self.data.is_null(), "assigning text before placement");
        // SAFETY: the exclusive borrow covers both length and allocation.
        unsafe { lich_std_assign(std::ptr::from_mut(self).cast(), bytes.as_ptr(), bytes.len()) };
    }
}

const _: () = {
    assert!(size_of::<Buffer>() == 32 && align_of::<Buffer>() == 8);
    assert!(size_of::<ScriptText>() == 32 && align_of::<ScriptText>() == 4);
    assert!(std::mem::offset_of!(ScriptText, tail) == 16);
};

#[inline]
unsafe fn local(b: *mut ScriptText) -> Ptr {
    unsafe { (&raw mut (*b).tail).cast() }
}

#[inline]
unsafe fn capacity(b: *mut ScriptText) -> usize {
    unsafe {
        if (*b).data == local(b) {
            INLINE
        } else {
            local(b).cast::<usize>().read_unaligned()
        }
    }
}

#[inline]
unsafe fn finish(b: *mut ScriptText, n: usize) {
    unsafe {
        (*b).len = n;
        (*b).data.add(n).write(0);
    }
}

#[inline]
unsafe fn attach(b: *mut ScriptText, storage: Ptr, n: usize) {
    unsafe {
        (*b).data = storage;
        local(b).cast::<usize>().write_unaligned(n);
    }
}

#[cfg_attr(lich_value_fixture, unsafe(no_mangle))]
pub(super) unsafe extern "C" fn lich_std_string(src: *const u8) -> Span {
    unsafe {
        let b = src.cast::<ScriptText>();
        Span {
            data: (*b).data,
            len: (*b).len,
        }
    }
}

pub(crate) unsafe fn reserve(dst: Ptr, n: u64) {
    let n = n as usize;
    assert!(n <= MAX);
    unsafe {
        let b = dst.cast::<ScriptText>();
        let old = capacity(b);
        if n <= old {
            return;
        }
        let data = allocate(n + 1);
        ptr::copy_nonoverlapping((*b).data, data, (*b).len + 1);
        if (*b).data != local(b) {
            release((*b).data, old + 1);
        }
        attach(b, data, n);
    }
}

unsafe fn prepare(dst: Ptr, n: usize) -> *mut ScriptText {
    unsafe {
        let b = dst.cast::<ScriptText>();
        if n > INLINE {
            assert!(n <= MAX);
            attach(b, allocate(n + 1), n);
        } else {
            (*b).data = local(b);
        }
        b
    }
}
#[cfg_attr(lich_value_fixture, unsafe(no_mangle))]
pub(super) unsafe extern "C" fn lich_std_create(dst: Ptr, data: *const u8, n: usize) {
    unsafe {
        let b = prepare(dst, n);
        if n > 0 {
            ptr::copy_nonoverlapping(data, (*b).data, n);
        }
        finish(b, n);
    }
}

/// Construct compression and decompression destinations at their final
/// length. The trailing NUL is separate from the bytes visible to Zstd.
pub(crate) unsafe fn repeated(dst: Ptr, len: u64, ch: i8) {
    unsafe {
        let n = len as usize;
        let b = prepare(dst, n);
        (*b).data.write_bytes(ch as u8, n);
        finish(b, n);
    }
}

pub(crate) unsafe extern "C" fn destroy(obj: Ptr) {
    unsafe {
        let b = obj.cast::<ScriptText>();
        if (*b).data != local(b) {
            release((*b).data, capacity(b) + 1);
        }
    }
}

// A move must preserve storage eligibility on both sides. In particular,
// replacing a long value with a short one keeps the original allocation.
// Two long values exchange allocations and only the source length is reset.
pub(crate) unsafe extern "C" fn move_to(dst: Ptr, src: Ptr) {
    unsafe {
        let a = src.cast::<ScriptText>();
        if (*a).data == local(a) {
            lich_std_create(dst, (*a).data, (*a).len);
        } else {
            let b = dst.cast::<ScriptText>();
            attach(b, (*a).data, capacity(a));
            (*b).len = (*a).len;
            (*a).data = local(a);
        }
        finish(a, 0);
    }
}

pub(crate) unsafe extern "C" fn replace(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let a = src.cast::<ScriptText>();
        let b = dst.cast::<ScriptText>();
        if a != b {
            if (*a).data == local(a) {
                ptr::copy_nonoverlapping((*a).data, (*b).data, (*a).len + 1);
                (*b).len = (*a).len;
            } else {
                let old = (*b).data;
                let cap = capacity(b);
                attach(b, (*a).data, capacity(a));
                (*b).len = (*a).len;
                if old == local(b) {
                    (*a).data = local(a);
                } else {
                    attach(a, old, cap);
                }
            }
        }
        finish(a, 0);
        dst
    }
}

// Assign and append accept a range inside the current string, including
// during growth. Copy both pieces before releasing any previous storage.
unsafe fn write(obj: Ptr, prefix: usize, data: *const u8, n: usize) {
    unsafe {
        let b = obj.cast::<ScriptText>();
        let cap = capacity(b);
        assert!(n <= MAX - prefix);
        let total = prefix + n;
        if total > cap {
            let next = total.max((cap * 2).min(MAX));
            let p = allocate(next + 1);
            ptr::copy_nonoverlapping((*b).data, p, prefix);
            ptr::copy_nonoverlapping(data, p.add(prefix), n);
            destroy(obj);
            attach(b, p, next);
        } else if n > 0 {
            ptr::copy(data, (*b).data.add(prefix), n);
        }
        finish(b, total);
    }
}

#[cfg_attr(lich_value_fixture, unsafe(no_mangle))]
pub(super) unsafe extern "C" fn lich_std_assign(dst: Ptr, data: *const u8, len: usize) {
    unsafe { write(dst, 0, data, len) }
}

pub(crate) unsafe extern "C" fn append_n(dst: Ptr, data: Ptr, n: u64) -> Ptr {
    unsafe {
        if n != 0 {
            write(dst, (*dst.cast::<ScriptText>()).len, data, n as usize);
        }
        dst
    }
}

pub(crate) unsafe extern "C" fn from_bytes(out: Ptr, data: Ptr, n: u64) {
    unsafe { lich_std_create(out, data, n as usize) }
}

pub(crate) unsafe extern "C" fn copy(out: Ptr, src: Ptr) {
    unsafe {
        let s = lich_std_string(src);
        lich_std_create(out, s.data, s.len)
    }
}

// Replace a range. A null source denotes zero-fill for resize. Unlike
// append, the old suffix can overlap the input when we shift it. Preserve
// the input for the one case where the operation would overwrite it.
pub(super) unsafe fn splice(
    dst: Ptr,
    at: usize,
    remove: usize,
    data: *const u8,
    len: usize,
) -> Ptr {
    unsafe {
        let b = dst.cast::<ScriptText>();
        let old = (*b).data;
        let n = (*b).len;
        assert!(at <= n);
        let removed = remove.min(n - at);
        let tail = n - at - removed;
        assert!(len <= MAX - (n - removed));
        let total = n - removed + len;
        let room = capacity(b);
        let from = old.add(at + removed);
        let put = |p: Ptr, src: *const u8| {
            if src.is_null() {
                p.write_bytes(0, len);
            } else if len > 0 {
                ptr::copy(src, p, len);
            }
        };
        if total > room {
            let cap = total.max((room * 2).min(MAX));
            let storage = allocate(cap + 1);
            ptr::copy_nonoverlapping(old, storage, at);
            put(storage.add(at), data);
            ptr::copy_nonoverlapping(from, storage.add(at + len), tail);
            destroy(dst);
            attach(b, storage, cap);
        } else {
            let saved = (tail != 0 && len > removed && data.addr().wrapping_sub(old.addr()) <= n)
                .then(|| std::slice::from_raw_parts(data, len).to_vec());
            if len <= removed {
                put(old.add(at), data);
            }
            if len != removed && tail != 0 {
                ptr::copy(from, old.add(at + len), tail);
            }
            if len > removed {
                put(old.add(at), saved.as_ref().map_or(data, |v| v.as_ptr()));
            }
        }
        finish(b, total);
        dst
    }
}

// A pair of borrowed operands creates an empty string with reserved space,
// which can leave extra capacity on the first growth past the inline size.
pub(super) unsafe fn concat(dst: Ptr, a: Span, b: Span) {
    unsafe {
        assert!(b.len <= MAX - a.len);
        let n = a.len + b.len;
        let object = dst.cast::<ScriptText>();
        if n > INLINE {
            let cap = n.max(2 * INLINE);
            attach(object, allocate(cap + 1), cap);
        } else {
            (*object).data = local(object);
        }
        ptr::copy_nonoverlapping(a.data, (*object).data, a.len);
        ptr::copy_nonoverlapping(b.data, (*object).data.add(a.len), b.len);
        finish(object, n);
    }
}
pub(super) unsafe fn room(dst: Ptr) -> usize {
    unsafe { capacity(dst.cast()) }
}
