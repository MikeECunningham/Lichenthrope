// SPDX-License-Identifier: Apache-2.0
//! Value references passed by the script VM can occupy unaligned stack
//! storage and two arguments can refer to the same object (e.g. v += v).
//! Borrow the slot without asserting exclusivity, then copy the operand
//! before writing. Only construction destinations may be uninitialized.
#![forbid(unsafe_code)]
use std::{cell::Cell, mem::MaybeUninit};

#[derive(Clone, Copy)]
#[repr(C, packed)]
struct Packed<T: Copy>(T);

#[repr(transparent)]
pub(crate) struct Arg<T: Copy>(Cell<Packed<T>>);

impl<T: Copy> Arg<T> {
    #[inline]
    pub(crate) fn read(&self) -> T {
        self.0.get().0
    }
    #[inline]
    pub(crate) fn assign(&self, value: T) -> crate::Ptr {
        self.0.set(Packed(value));
        self.0.as_ptr().cast()
    }
}
pub(crate) type Output<T> = Arg<MaybeUninit<T>>;
impl<T: Copy> Arg<MaybeUninit<T>> {
    #[inline]
    pub(crate) fn init(&self, value: T) {
        self.store(value);
    }
    /// The register return of an ABI call with a hidden output parameter.
    #[inline]
    pub(crate) fn store(&self, value: T) -> crate::Ptr {
        self.assign(MaybeUninit::new(value))
    }
}

const _: () = {
    assert!(size_of::<Arg<[f32; 3]>>() == 12 && align_of::<Arg<[f32; 3]>>() == 1);
    assert!(size_of::<Output<[i32; 4]>>() == 16 && align_of::<Output<[i32; 4]>>() == 1);
};

pub(crate) extern "C" fn origin<T: Copy + From<u8>, const N: usize>(out: &Output<[T; N]>) {
    let mut value = [T::from(0); N];
    if N == 4 {
        value[3] = T::from(1);
    }
    out.init(value);
}
pub(crate) extern "C" fn copy<T: Copy>(src: &Arg<T>, out: &Output<T>) {
    out.init(src.read());
}
pub(crate) extern "C" fn splat<T: Copy, const N: usize>(x: T, out: &Output<[T; N]>) {
    out.init([x; N]);
}
pub(crate) extern "C" fn pair<T: Copy>(x: T, y: T, out: &Output<[T; 2]>) {
    out.init([x, y]);
}
pub(crate) extern "C" fn triple<T: Copy>(x: T, y: T, z: T, out: &Output<[T; 3]>) {
    out.init([x, y, z]);
}
pub(crate) extern "C" fn quad<T: Copy>(x: T, y: T, z: T, w: T, out: &Output<[T; 4]>) {
    out.init([x, y, z, w]);
}
pub(crate) extern "C" fn extend(src: &Arg<[f32; 3]>, w: f32, out: &Output<[f32; 4]>) {
    let [x, y, z] = src.read();
    out.init([x, y, z, w]);
}
