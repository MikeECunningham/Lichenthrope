// SPDX-License-Identifier: Apache-2.0
//! One SDK callback word. The plugin ABI uses nullable C function pointers.
//! Foreign writes must be exclusive, before any threads start using the slot.
//! Rust callers publish a whole pointer and never hold a lock while calling it.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicPtr, Ordering};

#[repr(transparent)]
pub struct Callback<F> {
    address: AtomicPtr<()>,
    signature: PhantomData<fn() -> F>,
}

impl<F: Copy> Callback<F> {
    /// # Safety
    /// F must be a C function pointer, with the data pointer representation
    /// used by the x86-64 SDK. Foreign code must publish only null or a live
    /// function of exactly that signature, and keep it loaded until quiescent.
    pub const unsafe fn new(initial: Option<F>) -> Self {
        assert!(size_of::<Option<F>>() == size_of::<AtomicPtr<()>>());
        assert!(align_of::<Option<F>>() == align_of::<AtomicPtr<()>>());
        Self {
            // SAFETY: the constructor contract includes Option's null niche.
            address: AtomicPtr::new(unsafe { std::mem::transmute_copy(&initial) }),
            signature: PhantomData,
        }
    }

    #[inline]
    pub fn load(&self) -> Option<F> {
        let value = self.address.load(Ordering::Acquire);
        // SAFETY: only the constructor, store and same-signature ABI write
        // this word. Keep pointer provenance across the atomic operation.
        unsafe { std::mem::transmute_copy(&value) }
    }

    #[inline]
    pub fn store(&self, value: Option<F>) {
        // SAFETY: new established F's representation for the slot's lifetime.
        self.address.store(
            unsafe { std::mem::transmute_copy(&value) },
            Ordering::Release,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type Hook = extern "C" fn(i32) -> i32;
    extern "C" fn next(n: i32) -> i32 {
        n + 1
    }
    extern "C" fn prev(n: i32) -> i32 {
        n - 1
    }

    #[test]
    fn one_word_callbacks_can_be_replaced_and_cleared() {
        let hook: Callback<Hook> = unsafe { Callback::new(Some(next)) };
        assert_eq!(size_of_val(&hook), size_of::<Hook>());
        let previous = hook.load().unwrap();
        hook.store(Some(prev));
        assert_eq!(previous(5), 6);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                assert_eq!(hook.load().unwrap()(5), 4);
                hook.store(None);
            });
        });
        assert!(hook.load().is_none());
    }
}
