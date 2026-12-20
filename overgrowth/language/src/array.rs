//! Compiler arrays. Altered from AngelScript 2.32 as_array.h, copyright
//! Andreas Jonsson. See LICENSE. Arrays are shared with plugin headers.
//!
//! The SDK initializes capacity slots on growth and assigns into them on
//! push. Decreasing the length, including pop, doesn't destroy the slot.
//! Only slots in the old active prefix are destroyed on reallocation.
//! These details affect allocator callbacks and intrusive handles.
use super::{NULL, Ptr};
use std::{marker::PhantomData, ptr};

use super::as_memory;

#[repr(C)]
struct Header {
    data: Ptr,
    len: u32,
    capacity: u32,
    // The 16 bytes immediately after this header are inline storage.
}
const _: () = assert!(size_of::<Header>() == 16);

/// Non-owning index for record types whose lifetime is managed by the
/// compiler. Each stride is checked in the corresponding SDK binding.
#[inline]
pub(super) unsafe fn raw_at<const STRIDE: usize>(owner: Ptr, n: u32) -> Ptr {
    unsafe { address_of(owner).wrapping_add(n as usize * STRIDE) }
}

// Only for arrays whose elements can be relocated byte for byte. Pointers
// into the inline buffers must stay with the owning array after the swap.
pub(super) unsafe fn swap_with(a: Ptr, b: Ptr) {
    if a == b {
        return;
    }
    unsafe {
        ptr::swap_nonoverlapping(a, b, size_of::<Header>() + 16);
        for (owner, other) in [(a, b), (b, a)] {
            if address_of(owner) == other.add(size_of::<Header>()) {
                owner.cast::<Ptr>().write(owner.add(size_of::<Header>()));
            }
        }
    }
}

pub(super) unsafe extern "C" fn init_messages(owner: Ptr) {
    unsafe { owner.write_bytes(0, 32) }
}

pub(super) unsafe extern "C" fn init(owner: Ptr) {
    unsafe {
        owner.cast::<Header>().write(Header {
            data: NULL,
            len: 0,
            capacity: 0,
        })
    }
}
pub(super) unsafe extern "C" fn address_of(owner: Ptr) -> Ptr {
    unsafe { (*owner.cast::<Header>()).data }
}
pub(super) unsafe extern "C" fn get_length(owner: Ptr) -> u32 {
    unsafe { (*owner.cast::<Header>()).len }
}
pub(super) unsafe extern "C" fn get_capacity(owner: Ptr) -> u32 {
    unsafe { (*owner.cast::<Header>()).capacity }
}

/// Constructors and assignments only touch one element. No Rust
/// reference to an owner or its payload spans a call to a host hook.
pub(super) trait Element {
    const WIDTH: usize;
    unsafe fn create(dst: Ptr);
    unsafe fn destroy(dst: Ptr);
    unsafe fn assign(dst: Ptr, src: Ptr);
}
pub(super) trait Comparable: Element {
    unsafe fn equal(a: Ptr, b: Ptr) -> bool;
}

macro_rules! scalar {
    ($($ty:ty),*) => {$(
        impl Element for $ty {
            const WIDTH: usize = size_of::<Self>();
            unsafe fn create(dst: Ptr) {unsafe { dst.write_bytes(0, Self::WIDTH) }}
            unsafe fn destroy(_:Ptr) {}
            unsafe fn assign(dst:Ptr, src:Ptr) { unsafe { ptr::copy(src,dst,Self::WIDTH); } }
        }
        impl Comparable for $ty {
            unsafe fn equal(a:Ptr, b:Ptr) -> bool { unsafe { a.cast::<Self>().read() == b.cast::<Self>().read() } }
        }
    )*};
}
scalar!(Ptr, u8, i16, i32, u32, u64);

macro_rules! owned {
    ($ty:ident, $size:literal, $init:literal, $drop:literal, $assign:literal, $equal:literal) => {
        pub(super) struct $ty;
        impl Element for $ty {
            const WIDTH: usize = $size;
            unsafe fn create(dst: Ptr) {
                unsafe extern "C" {
                    #[link_name=$init]
                    fn construct(dst: Ptr);
                }
                unsafe { construct(dst) }
            }
            unsafe fn destroy(dst: Ptr) {
                unsafe extern "C" {
                    #[link_name=$drop]
                    fn dispose(dst: Ptr);
                }
                unsafe { dispose(dst) }
            }
            unsafe fn assign(dst: Ptr, src: Ptr) {
                unsafe extern "C" {
                    #[link_name=$assign]
                    fn set(dst: Ptr, src: Ptr) -> Ptr;
                }
                if dst != src {
                    unsafe {
                        set(dst, src);
                    }
                }
            }
        }
        impl Comparable for $ty {
            unsafe fn equal(a: Ptr, b: Ptr) -> bool {
                unsafe extern "C" {
                    #[link_name=$equal]
                    fn matches(a: Ptr, b: Ptr) -> bool;
                }
                unsafe { matches(a, b) }
            }
        }
    };
}
owned!(
    DataType,
    24,
    "_ZN11asCDataTypeC1Ev",
    "_ZN11asCDataTypeD1Ev",
    "_ZN11asCDataTypeaSERKS_",
    "_ZNK11asCDataTypeeqERKS_"
);
owned!(
    Text,
    24,
    "_ZN9asCStringC1Ev",
    "_ZN9asCStringD1Ev",
    "_ZN9asCStringaSERKS_",
    "_ZeqRK9asCStringS1_"
);

pub(super) struct Array<T>(PhantomData<T>);

impl<T: Element> Array<T> {
    #[inline]
    unsafe fn element(data: Ptr, n: u32) -> Ptr {
        data.wrapping_add(n as usize * T::WIDTH)
    }
    #[inline]
    pub(super) unsafe extern "C" fn at(owner: Ptr, n: u32) -> Ptr {
        unsafe { Self::element(address_of(owner), n) }
    }

    unsafe fn resize(owner: Ptr, wanted: u32, keep: bool, construct: bool) -> bool {
        unsafe {
            let header = owner.cast::<Header>();
            let inline = owner.add(size_of::<Header>());
            let bytes = wanted as usize * T::WIDTH;
            let new = if wanted == 0 {
                NULL
            } else if bytes <= 16 {
                inline
            } else {
                let data = as_memory::allocate(bytes as u64);
                if data.is_null() {
                    return false;
                }
                data
            };
            let old = (*header).data;
            let len = (*header).len;
            let shared = old == new;
            if construct {
                for i in (if shared { len } else { 0 })..wanted {
                    T::create(Self::element(new, i));
                }
            }
            let retained = if keep { len.min(wanted) } else { 0 };
            (*header).len = retained;
            if !old.is_null() {
                if !shared && retained > 0 {
                    if construct {
                        for n in 0..retained {
                            T::assign(Self::element(new, n), Self::element(old, n));
                        }
                    } else {
                        ptr::copy_nonoverlapping(old, new, retained as usize * T::WIDTH);
                    }
                }
                if construct {
                    for n in (if shared { retained } else { 0 })..len {
                        T::destroy(Self::element(old, n));
                    }
                }
                if !shared && old != inline {
                    as_memory::release(old);
                }
            }
            (*header).data = new;
            (*header).capacity = wanted;
            true
        }
    }
    pub(super) unsafe extern "C" fn reserve(owner: Ptr, n: u32) {
        unsafe {
            init(owner);
            Self::allocate(owner, n, false);
        }
    }
    pub(super) unsafe extern "C" fn copy(owner: Ptr, source: Ptr) {
        unsafe {
            init(owner);
            Self::assign(owner, source);
        }
    }
    pub(super) unsafe extern "C" fn allocate(owner: Ptr, n: u32, keep: bool) {
        unsafe {
            Self::resize(owner, n, keep, true);
        }
    }
    pub(super) unsafe extern "C" fn allocate_no_construct(owner: Ptr, n: u32, keep: bool) {
        unsafe {
            Self::resize(owner, n, keep, false);
        }
    }
    pub(super) unsafe extern "C" fn destroy(owner: Ptr) {
        unsafe {
            Self::allocate(owner, 0, false);
        }
    }
    unsafe fn length(owner: Ptr, n: u32, construct: bool) -> bool {
        unsafe {
            if n > get_capacity(owner) && !Self::resize(owner, n, true, construct) {
                return false;
            }
            (*owner.cast::<Header>()).len = n;
            true
        }
    }
    pub(super) unsafe extern "C" fn set_length(owner: Ptr, n: u32) -> bool {
        unsafe { Self::length(owner, n, true) }
    }
    pub(super) unsafe extern "C" fn set_length_no_construct(owner: Ptr, n: u32) -> bool {
        unsafe { Self::length(owner, n, false) }
    }
    pub(super) unsafe extern "C" fn push_last(owner: Ptr, item: Ptr) {
        unsafe {
            let n = get_length(owner);
            if n == get_capacity(owner)
                && !Self::resize(owner, n.saturating_mul(2).max(1), n != 0, true)
            {
                return;
            }
            if n == get_capacity(owner) {
                return;
            }
            (*owner.cast::<Header>()).len = n + 1;
            T::assign(Self::at(owner, n), item);
        }
    }
    pub(super) unsafe extern "C" fn assign(owner: Ptr, source: Ptr) -> Ptr {
        unsafe {
            if owner != source {
                let n = get_length(source);
                if n <= get_capacity(owner) || Self::resize(owner, n, false, true) {
                    for i in 0..n {
                        T::assign(Self::at(owner, i), Self::at(source, i));
                    }
                    (*owner.cast::<Header>()).len = n;
                }
            }
            owner
        }
    }
    pub(super) unsafe extern "C" fn append(owner: Ptr, data: Ptr, count: u32) {
        unsafe {
            for i in 0..count {
                Self::push_last(owner, Self::element(data, i));
            }
        }
    }

    pub(super) unsafe extern "C" fn concatenate(owner: Ptr, source: Ptr) -> bool {
        unsafe {
            let len = get_length(owner);
            let n = get_length(source);
            let Some(total) = len.checked_add(n) else {
                return false;
            };
            if total > get_capacity(owner) && !Self::resize(owner, total, true, true) {
                return false;
            }
            for i in 0..n {
                T::assign(Self::at(owner, i + len), Self::at(source, i));
            }
            (*owner.cast::<Header>()).len = total;
            true
        }
    }
}
impl<T: Comparable> Array<T> {
    pub(super) unsafe extern "C" fn equal(owner: Ptr, other: Ptr) -> bool {
        unsafe {
            let n = get_length(owner);
            n == get_length(other)
                && (0..n).all(|i| T::equal(Self::at(owner, i), Self::at(other, i)))
        }
    }
    pub(super) unsafe extern "C" fn different(owner: Ptr, other: Ptr) -> bool {
        unsafe { !Self::equal(owner, other) }
    }
    pub(super) unsafe extern "C" fn index_of(owner: Ptr, item: Ptr) -> i32 {
        unsafe {
            (0..get_length(owner))
                .find(|&i| T::equal(Self::at(owner, i), item))
                .map_or(-1, |i| i as i32)
        }
    }
    pub(super) unsafe extern "C" fn exists(owner: Ptr, item: Ptr) -> bool {
        unsafe { Self::index_of(owner, item) != -1 }
    }
}
impl<T: Element> Array<T> {
    pub(super) unsafe extern "C" fn remove_index(owner: Ptr, index: u32) {
        unsafe {
            let len = get_length(owner);
            if index < len {
                for n in index..len - 1 {
                    T::assign(Self::at(owner, n), Self::at(owner, n + 1));
                }
                (*owner.cast::<Header>()).len = len - 1;
            }
        }
    }
    pub(super) unsafe extern "C" fn remove_index_unordered(owner: Ptr, index: u32) {
        unsafe {
            let len = get_length(owner);
            if index < len {
                (*owner.cast::<Header>()).len = len - 1;
                if index != len - 1 {
                    T::assign(Self::at(owner, index), Self::at(owner, len - 1));
                }
            }
        }
    }
}
impl<T: Comparable> Array<T> {
    pub(super) unsafe extern "C" fn remove_value(owner: Ptr, item: Ptr) {
        unsafe {
            Self::remove_index(owner, Self::index_of(owner, item) as u32);
        }
    }
}

// Plain compiler records include padding. Copy their storage without
// converting padding to a Rust value or comparing it.
pub(super) struct Record<const N: usize>;
impl<const N: usize> Element for Record<N> {
    const WIDTH: usize = N;
    unsafe fn create(dst: Ptr) {
        unsafe { dst.write_bytes(0, N) }
    }
    unsafe fn destroy(_: Ptr) {}
    unsafe fn assign(dst: Ptr, src: Ptr) {
        unsafe { ptr::copy(src, dst, N) }
    }
}
impl<const N: usize> Array<Record<N>> {
    pub(super) unsafe fn pop_into(dst: Ptr, owner: Ptr) {
        unsafe {
            let n = get_length(owner);
            assert!(n > 0);
            (*owner.cast::<Header>()).len = n - 1;
            Record::<N>::assign(dst, Self::at(owner, n - 1));
        }
    }
}
impl<T: Element + Copy> Array<T> {
    pub(super) unsafe extern "C" fn pop_last(owner: Ptr) -> T {
        unsafe {
            let len = get_length(owner);
            assert!(len > 0);
            (*owner.cast::<Header>()).len = len - 1;
            Self::at(owner, len - 1).cast::<T>().read()
        }
    }
}
