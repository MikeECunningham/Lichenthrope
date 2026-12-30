// Altered Rust port of btThreads.cpp (Bullet 2.89).
// Copyright Erwin Coumans and contributors, see ../BULLET-LICENSE.txt.
//! Thread state shared by the Bevy scheduler and the native comparison driver.
use std::{
    mem::MaybeUninit,
    sync::atomic::{AtomicI32, AtomicU32, Ordering::*},
};

/// A scoped Bullet operation. The owner keeps the captured arrays alive until
/// the scheduler joins every subrange. The operation itself never leaves here.
pub(super) struct Work<'a, F>(&'a F);

// SAFETY: Only new() can create one, and process() requires the caller to
// partition the index space. No unpartitioned access to F is exposed.
unsafe impl<F: Fn(i32, i32)> Sync for Work<'_, F> {}

impl<'a, F: Fn(i32, i32)> Work<'a, F> {
    /// The operation must support concurrent calls on disjoint subranges,
    /// including the reads and writes through any captured physics pointers.
    pub(super) unsafe fn new(operation: &'a F) -> Self {
        Self(operation)
    }
    /// The interval belongs to the submission and is executed exactly once.
    pub(super) unsafe fn process(&self, begin: i32, end: i32) {
        (self.0)(begin, end)
    }
}

pub(super) static NEXT: AtomicU32 = AtomicU32::new(u32::MAX);
thread_local! {
    static INDEX:u32={
        let prior=NEXT.try_update(Relaxed,Relaxed,|x|Some(next(x))).unwrap();
        next(prior)
    };
}
const fn next(old: u32) -> u32 {
    let id = old.wrapping_add(1);
    if id >= 64 { 1 } else { id }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(export_name = "_Z23btGetCurrentThreadIndexv")
)]
pub(crate) extern "C" fn index() -> u32 {
    INDEX.with(|v| *v)
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(export_name = "_ZN11btSpinMutex7tryLockEv")
)]
pub(super) extern "C" fn try_lock(word: &AtomicI32) -> bool {
    word.compare_exchange(0, 1, Acquire, Relaxed).is_ok()
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btSpinMutex4lockEv"))]
pub(super) extern "C" fn lock(word: &AtomicI32) {
    while !try_lock(word) {
        while word.load(Relaxed) != 0 {
            std::hint::spin_loop()
        }
    }
}
#[cfg_attr(
    not(feature = "game"),
    unsafe(export_name = "_ZN11btSpinMutex6unlockEv")
)]
pub(super) extern "C" fn unlock(word: &AtomicI32) {
    word.store(0, Release)
}

// Reserve 28 bytes for the x87 environment and four for MXCSR. Set the
// environment on every worker as well as the submitting thread and restore
// the caller's sticky exceptions, rounding mode and MXCSR on return.
/// Captures and restores the current thread's floating-point environment.
/// Keep the guard on that thread. Moving it to a worker would restore the
/// wrong environment there and leak the simulation's state on the caller.
#[must_use = "hold the environment guard through the physics step"]
#[repr(C, align(16))]
pub struct Floating([MaybeUninit<u8>; 32], std::marker::PhantomData<*mut ()>);
#[cfg(unix)]
unsafe extern "C" {
    fn fegetenv(out: *mut Floating) -> i32;
    fn fesetenv(src: *const Floating) -> i32;
}
impl Floating {
    /// Enter the default x87 and SSE environment, preserving sticky flags
    /// and caller-specific rounding. Safe to nest inside a simulation tick.
    pub fn canonical() -> Self {
        let mut saved = Self([MaybeUninit::uninit(); 32], std::marker::PhantomData);
        // MinGW's fenv_t is a pair of CRT control words. It does not
        // reliably reset the SSE modes inherited from a Windows driver.
        // Save both units explicitly, including denormal and sticky flags.
        #[cfg(windows)]
        unsafe {
            // SAFETY: FNSTENV uses 28 bytes, STMXCSR the remaining four.
            // 0x1f80 is the architectural default, with all exceptions masked.
            core::arch::asm!(
                "fnstenv [{env}]",
                "stmxcsr [{env} + 28]",
                "fninit",
                "ldmxcsr [{control}]",
                env = in(reg) saved.0.as_mut_ptr(),
                control = in(reg) &0x1f80_u32,
                options(nostack, preserves_flags)
            );
        }
        #[cfg(unix)]
        // SAFETY: The aligned guard can hold the platform environment. On these Unix targets
        // FE_DFL_ENV is the sentinel pointer -1.
        unsafe {
            if fegetenv(&mut saved) != 0 || fesetenv(std::ptr::without_provenance(usize::MAX)) != 0
            {
                std::process::abort()
            }
        }
        saved
    }
}
impl Drop for Floating {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            // SAFETY: the environment was saved on this same thread.
            core::arch::asm!(
                "fldenv [{env}]",
                "ldmxcsr [{env} + 28]",
                env = in(reg) self.0.as_ptr(),
                options(nostack, preserves_flags, readonly)
            );
        }
        #[cfg(unix)]
        // SAFETY: The guard is thread-bound and contains the caller’s captured environment.
        if unsafe { fesetenv(self) } != 0 {
            std::process::abort()
        }
    }
}
#[cfg(all(test, target_arch = "x86_64"))]
mod fp_checks {
    use super::Floating;
    #[cfg(unix)]
    unsafe extern "C" {
        fn fegetround() -> i32;
        fn fesetround(mode: i32) -> i32;
        fn nearbyintf(value: f32) -> f32;
    }

    // MSVCRT and UCRT MinGW distributions disagree on FE_* encodings.
    // Exercise the x87 and SSE units directly, using their two-bit modes.
    #[cfg(windows)]
    unsafe fn fegetround() -> i32 {
        let mut sse = 0u32;
        let mut x87 = 0u16;
        unsafe {
            core::arch::asm!("stmxcsr [{}]", "fnstcw [{}]", in(reg) &mut sse, in(reg) &mut x87,
                options(nostack, preserves_flags));
        }
        let mode = (sse >> 13) & 3;
        assert_eq!(mode, u32::from(x87 >> 10) & 3);
        mode as i32
    }

    #[cfg(windows)]
    unsafe fn fesetround(mode: i32) -> i32 {
        assert!((0..=3).contains(&mode));
        let sse = 0x1f80 | ((mode as u32) << 13);
        let x87 = 0x037f | ((mode as u16) << 10);
        unsafe {
            core::arch::asm!("ldmxcsr [{}]", "fldcw [{}]", in(reg) &sse, in(reg) &x87,
                options(nostack, preserves_flags, readonly));
        }
        0
    }

    #[cfg(windows)]
    unsafe fn nearbyintf(value: f32) -> f32 {
        let result: i32;
        unsafe {
            core::arch::asm!("cvtss2si {result:e}, {value}", value = in(xmm_reg) value,
                result = out(reg) result, options(nostack, preserves_flags));
        }
        result as f32
    }

    #[test]
    fn restores_nested_and_worker_rounding_after_simulation() {
        let downward = if cfg!(windows) { 1 } else { 0x400 };
        let values = [downward, 2 * downward, 3 * downward].map(|mode| {
            std::thread::spawn(move || {
                let initial = unsafe { fegetround() };
                {
                    let _outer = Floating::canonical();
                    assert_eq!(unsafe { fesetround(mode) }, 0);
                    let result = {
                        let _inner = Floating::canonical();
                        assert_eq!(unsafe { fegetround() }, 0);
                        unsafe { nearbyintf(std::hint::black_box(1.5)) }
                    };
                    assert_eq!(result, 2.);
                    assert_eq!(unsafe { fegetround() }, mode);
                }
                assert_eq!(unsafe { fegetround() }, initial);
            })
        });
        for job in values {
            job.join().unwrap();
        }
    }
}
