//! The x86 control word belongs to the calling thread. Preserve it when a
//! connection probe may run inside an audio, graphics or foreign callback.
#[cfg(target_arch = "x86_64")]
mod sse {
    use std::marker::PhantomData;
    pub(super) const NEAREST: u32 = 0x1f80;

    #[inline]
    pub(super) fn control() -> u32 {
        let mut word = 0u32;
        // SAFETY: STMXCSR writes one word to this stack slot.
        unsafe {
            core::arch::asm!("stmxcsr [{0}]", in(reg) &mut word, options(nostack,preserves_flags));
        }
        word
    }

    /// The word must either be NEAREST or a value saved by this thread.
    #[inline]
    pub(super) unsafe fn set(word: u32) {
        // SAFETY: no reserved bits are set. Only the current thread is affected.
        unsafe {
            core::arch::asm!("ldmxcsr [{0}]", in(reg) &word,options(nostack,preserves_flags,readonly));
        }
    }

    pub(super) struct Restore(u32, PhantomData<*const ()>);
    impl Restore {
        pub(super) fn enter() -> Self {
            let prior = Self(control(), PhantomData);
            // SAFETY: initial control word with exceptions masked and subnormals enabled.
            unsafe {
                set(NEAREST);
            }
            prior
        }
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: the guard cannot cross threads or supply a custom word.
            unsafe { set(self.0) }
        }
    }
}

/// Check network compatibility even before a simulation is active.
pub fn nearest<T>(probe: impl FnOnce() -> T) -> T {
    #[cfg(target_arch = "x86_64")]
    let _prior = sse::Restore::enter();
    probe()
}

#[inline]
pub fn rounding() {
    #[cfg(target_arch = "x86_64")]
    if crate::precision::pinned() {
        // SAFETY: the architecture's initial control word.
        unsafe {
            sse::set(sse::NEAREST);
        }
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
pub(crate) mod tests {
    pub(crate) fn control() -> u32 {
        super::sse::control() & !0x3f // ignore per-operation sticky flags
    }
    pub(crate) fn contaminate() {
        // SAFETY: this test control word enables FTZ/DAZ and rounds down.
        unsafe { super::sse::set(0xbfc0) }
    }
}
