//! Reference counters derived from as_atomic.cpp. Altered for Lichenthrope.
//! © 2003-2017 Andreas Jonsson. See ../LICENSE.
//!
//! The two public functions use signed integers and the object uses
//! asDWORD. Both expose the post-operation value and the full barrier of
//! the original Linux __sync_*_and_fetch operations.
use super::Ptr;
use std::sync::atomic::{
    AtomicU32,
    Ordering::{Relaxed, SeqCst},
};

const _: () = assert!(size_of::<AtomicU32>() == 4 && align_of::<AtomicU32>() == 4);

#[unsafe(export_name = "_ZN9asCAtomicC1Ev")]
pub(super) unsafe extern "C" fn initialize(slot: Ptr) {
    unsafe { slot.cast::<AtomicU32>().write(AtomicU32::new(0)) }
}
#[unsafe(export_name = "_ZN9asCAtomicC2Ev")]
unsafe extern "C" fn base(slot: Ptr) {
    unsafe { initialize(slot) }
}
#[unsafe(export_name = "_ZNK9asCAtomic3getEv")]
pub(crate) unsafe extern "C" fn get(slot: Ptr) -> u32 {
    unsafe { AtomicU32::from_ptr(slot.cast()).load(Relaxed) }
}
#[unsafe(export_name = "_ZN9asCAtomic3setEj")]
pub(crate) unsafe extern "C" fn set(slot: Ptr, value: u32) {
    unsafe { AtomicU32::from_ptr(slot.cast()).store(value, Relaxed) }
}
#[unsafe(export_name = "_ZN9asCAtomic9atomicIncEv")]
pub(crate) unsafe extern "C" fn increment(slot: Ptr) -> u32 {
    unsafe {
        AtomicU32::from_ptr(slot.cast())
            .fetch_add(1, SeqCst)
            .wrapping_add(1)
    }
}
#[unsafe(export_name = "_ZN9asCAtomic9atomicDecEv")]
pub(crate) unsafe extern "C" fn decrement(slot: Ptr) -> u32 {
    unsafe {
        AtomicU32::from_ptr(slot.cast())
            .fetch_sub(1, SeqCst)
            .wrapping_sub(1)
    }
}
#[unsafe(export_name = "asAtomicInc")]
unsafe extern "C" fn public_increment(slot: Ptr) -> i32 {
    unsafe { increment(slot) as i32 }
}
#[unsafe(export_name = "asAtomicDec")]
unsafe extern "C" fn public_decrement(slot: Ptr) -> i32 {
    unsafe { decrement(slot) as i32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_refcount_returns_each_post_increment_once() {
        let count = AtomicU32::new(0);
        let mut values = std::thread::scope(|s| {
            let workers: Vec<_> = (0..4)
                .map(|_| {
                    s.spawn(|| {
                        (0..1024)
                            .map(|_| unsafe { increment(count.as_ptr().cast()) })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        });
        values.sort_unstable();
        assert!(values.into_iter().eq(1..=4096));
        let slot = count.as_ptr().cast();
        unsafe {
            assert_eq!(decrement(slot), 4095);
            set(slot, 0);
            assert_eq!(public_decrement(slot), -1);
            assert_eq!(public_increment(slot), 0);
            assert_eq!(get(slot), 0);
        }
    }
}
