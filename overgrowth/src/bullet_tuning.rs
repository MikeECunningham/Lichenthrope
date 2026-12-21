//! Numeric controls shared with the Bullet SDK. SDK clients may update a
//! control only between simulations. These are native-width atomic loads on
//! both supported targets. No control publishes any other memory.
#![forbid(unsafe_code)]
pub(super) use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed as ORDER};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[repr(transparent)]
pub(super) struct Float(AtomicU32);
impl Float {
    pub(super) const fn new(value: f32) -> Self {
        Self(AtomicU32::new(value.to_bits()))
    }
    #[inline]
    pub(super) fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
}
const _: () = {
    assert!(size_of::<Float>() == size_of::<f32>());
    assert!(align_of::<Float>() == align_of::<f32>());
    assert!(size_of::<AtomicBool>() == size_of::<bool>());
    assert!(align_of::<AtomicBool>() == align_of::<bool>());
    assert!(size_of::<AtomicI32>() == size_of::<i32>());
    assert!(align_of::<AtomicI32>() == align_of::<i32>());
};
