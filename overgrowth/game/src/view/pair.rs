//! Pair constructors used by level metadata, callbacks and option lists.
//! Each parameter describes both a destination layout and a source conversion.
//! This keeps the distinctions between char arrays, pointer references and
//! owning strings, and between borrowed and expiring vectors.
use super::{element::Ops, owners};
use crate::{Ptr, text};

#[repr(C)]
struct Pair<A, B> {
    first: A,
    second: B,
}

pub(crate) trait Member {
    type Storage;
    unsafe fn put(dst: Ptr, source: Ptr);
    unsafe fn discard(_dst: Ptr) {}
}

macro_rules! trivial {
    ($($ty:ty),*) => {$(
        impl Member for $ty {
            type Storage = $ty;
            #[inline]
            unsafe fn put(dst: Ptr, src: Ptr) {
                unsafe { std::ptr::copy_nonoverlapping(src, dst, size_of::<$ty>()) }
            }
        }
    )*};
}
trivial!(u8, u32, u64, Ptr, [f32; 3], [u32; 2]);

pub(crate) struct Address;
impl Member for Address {
    type Storage = Ptr;
    #[inline]
    unsafe fn put(dst: Ptr, literal: Ptr) {
        unsafe { dst.cast::<Ptr>().write(literal) }
    }
}

macro_rules! owned_text {
    ($name:ident, $init:ident) => {
        pub(crate) struct $name;
        impl Member for $name {
            type Storage = [usize; 4];
            #[inline]
            unsafe fn put(dst: Ptr, src: Ptr) {
                unsafe { text::$init(dst, src) }
            }
            #[inline]
            unsafe fn discard(dst: Ptr) {
                unsafe { text::destroy(dst) }
            }
        }
    };
}
owned_text!(Text, copy);
owned_text!(TakeText, move_to);
owned_text!(Literal, from_c);

pub(crate) struct Indirect;
impl Member for Indirect {
    type Storage = [usize; 4];
    #[inline]
    unsafe fn put(dst: Ptr, slot: Ptr) {
        unsafe { text::from_c(dst, slot.cast::<Ptr>().read()) }
    }
    #[inline]
    unsafe fn discard(dst: Ptr) {
        unsafe { text::destroy(dst) }
    }
}

pub(crate) struct TakeVector;
impl Member for TakeVector {
    type Storage = [usize; 3];
    #[inline]
    unsafe fn put(dst: Ptr, range: Ptr) {
        unsafe { owners::take(dst, range) }
    }
    #[inline]
    unsafe fn discard(dst: Ptr) {
        unsafe { owners::free(dst) }
    }
}

pub(crate) struct Indices;
impl Member for Indices {
    type Storage = [usize; 3];
    #[inline]
    unsafe fn put(dst: Ptr, range: Ptr) {
        unsafe { Ops::plain(4).init_copy(dst, range) }
    }
    #[inline]
    unsafe fn discard(dst: Ptr) {
        unsafe { owners::free(dst) }
    }
}

#[inline]
unsafe fn second<A: Member, B: Member>(dst: Ptr) -> Ptr {
    unsafe { dst.add(std::mem::offset_of!(Pair<A::Storage,B::Storage>, second)) }
}

#[inline]
pub(crate) unsafe fn create<A: Member, B: Member>(dst: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        A::put(dst, a);
        B::put(second::<A, B>(dst), b);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn dispose<A: Member, B: Member>(dst: Ptr) {
    unsafe {
        B::discard(second::<A, B>(dst));
        A::discard(dst);
    }
}

#[inline]
pub(crate) unsafe fn promote(dst: Ptr, literal_text: Ptr) {
    unsafe { create::<Indirect, TakeText>(dst, literal_text, literal_text.add(size_of::<Ptr>())) }
}

pub(crate) trait DefaultMember: Member {
    unsafe fn init(dst: Ptr) {
        unsafe { dst.write_bytes(0, size_of::<Self::Storage>()) }
    }
}
impl DefaultMember for u8 {}
impl DefaultMember for u32 {}
impl DefaultMember for u64 {}
impl DefaultMember for Literal {
    unsafe fn init(dst: Ptr) {
        unsafe { text::empty(dst) }
    }
}

#[inline]
pub(crate) unsafe fn empty<A: DefaultMember, B: DefaultMember>(dst: Ptr) {
    unsafe {
        A::init(dst);
        B::init(second::<A, B>(dst));
    }
}

#[inline]
pub(crate) unsafe fn xy(dst: Ptr, x: f32, y: f32) {
    unsafe { dst.cast::<[f32; 2]>().write([x, y]) }
}
#[inline]
pub(crate) unsafe fn rgba(dst: Ptr, r: f32, g: f32, b: f32, a: f32) {
    unsafe { dst.cast::<[f32; 4]>().write([r, g, b, a]) }
}
