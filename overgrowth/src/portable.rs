//! Strict simulation math for the client, physics and script runtime.
//! A 32-bit argument is promoted exactly and rounded once
//! after evaluating the pinned Rust binary64 function, as in the solver.
//! Desktop audio, decoding and render-only work use native math. The owner
//! propagates that choice to scoped jobs, independently of concurrent ticks.
//!
//! Basic arithmetic and square root are IEEE operations on our SSE2 target.
//! The build disables fused contractions. Native audio / graphics drivers
//! occasionally set flush-to-zero, so re-establish round-to-nearest, denormal
//! support and masked exceptions at the simulation boundary.
mod check;
mod contract;
pub(crate) use contract::build_tag;
pub(crate) use lichenthrope_game::job::presenting;
#[must_use]
pub(crate) struct Presentation(lichenthrope_game::job::Presentation);
pub(crate) fn presentation(on: bool) -> Presentation {
    Presentation(lichenthrope_game::job::presentation(on))
}
impl Drop for Presentation {
    fn drop(&mut self) {
        if self.0.restore() {
            rounding();
        }
    }
}

pub(crate) fn begin_simulation() {
    lichenthrope_language::register_simulation_math(
        || {
            if enabled() { Some(libm::pow) } else { None }
        },
    );
    lichenthrope_game::timeline::set_active(true);
    rounding();
}

#[inline]
fn enabled() -> bool {
    crate::precision::pinned()
}

#[cfg(target_arch = "x86_64")]
unsafe fn set_sse(control: u32) {
    // SAFETY: the caller supplies an MXCSR with no reserved bits set.
    unsafe {
        core::arch::asm!("ldmxcsr [{0}]", in(reg) &control,options(nostack,preserves_flags,readonly));
    }
}

#[inline]
pub(crate) fn rounding() {
    #[cfg(target_arch = "x86_64")]
    if enabled() {
        // SAFETY: this is the architecture's initial control word. Only
        // the current worker is affected. No unmasked exceptions.
        unsafe { set_sse(0x1f80) }
    }
}

#[cfg(test)]
mod tests {
    use std::{hint::black_box, process::Command};

    // Run with a private timeline so other tests cannot change its policy.
    #[test]
    fn game_and_script_calls_share_rounding() {
        const CHILD: &str = "LICH_TEST_PRIVATE_FP";
        if std::env::var_os(CHILD).is_none() {
            assert!(
                Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "portable::tests::game_and_script_calls_share_rounding"
                    ])
                    .env(CHILD, "1")
                    .status()
                    .unwrap()
                    .success()
            );
            return;
        }
        unsafe extern "C" {
            #[link_name = "_Z18asStringScanDoublePKcPm"]
            fn read_literal(text: *const i8, end: *mut usize) -> f64;
        }
        #[cfg(target_arch = "x86_64")]
        // SAFETY: model a library leaving both denormal flags enabled.
        unsafe {
            super::set_sse(0x9fc0)
        }
        super::begin_simulation();
        assert_eq!(
            (black_box(f32::MIN_POSITIVE) * black_box(0.5)).to_bits(),
            1 << 22
        );
        let parse = |e: i32| {
            let token = std::ffi::CString::new(format!("1e{e}")).unwrap();
            let mut used = 0;
            // SAFETY: the SDK reads a null-terminated token and writes the byte count.
            let value = unsafe { read_literal(token.as_ptr(), &mut used) };
            assert_eq!(used, token.as_bytes().len());
            value.to_bits()
        };
        for e in -330..=315 {
            assert_eq!(parse(e), libm::pow(10.0, e.into()).to_bits(), "1e{e}");
        }
        {
            let _frame = super::presentation(true);
            assert!(!super::enabled());
            assert_eq!(parse(-5), 1e-5f64.to_bits());
            std::thread::spawn(|| assert!(super::enabled()))
                .join()
                .unwrap();
        }
        assert_eq!(parse(-5), libm::pow(10.0, -5.0).to_bits());
        use crate::precision::{atan2f, cosf, powf, sin_cos, sinf};
        // Windows can lower two identical native expressions to different
        // CRT routines depending on inlining (e.g. sincosf vs cosf). Keep
        // this tolerance strictly inside the render-only part of the test.
        fn check_presentation(actual: f32, native: f32) {
            assert!(!super::enabled());
            assert!(actual.is_finite() && native.is_finite());
            let allowed_ulps = if cfg!(windows) { 2 } else { 0 };
            assert!(
                actual.to_bits().abs_diff(native.to_bits()) <= allowed_ulps,
                "presentation result {actual:?} differs from native {native:?}"
            );
        }
        for i in 1..8192 {
            assert!(super::enabled());
            let f = black_box((i as f32 - 4096.) / 31.);
            let (s, c) = sin_cos(f);
            assert_eq!(s.to_bits(), (libm::sin(f.into()) as f32).to_bits());
            assert_eq!(c.to_bits(), (libm::cos(f.into()) as f32).to_bits());
            assert_eq!(sinf(f).to_bits(), s.to_bits());
            assert_eq!(cosf(f).to_bits(), c.to_bits());
            assert_eq!(
                atan2f(s, c).to_bits(),
                (libm::atan2(s.into(), c.into()) as f32).to_bits()
            );
            assert_eq!(
                powf(f.abs(), 1.75).to_bits(),
                (libm::pow(f.abs().into(), 1.75) as f32).to_bits()
            );
            let _frame = super::presentation(true);
            let (s, c) = sin_cos(f);
            let expected = f.sin_cos();
            check_presentation(s, expected.0);
            check_presentation(c, expected.1);
            check_presentation(powf(f.abs(), 1.75), f.abs().powf(1.75));
        }
    }
}
