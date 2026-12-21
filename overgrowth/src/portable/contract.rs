//! Include results of simulation arithmetic in the existing build tag.
//! Compare behaviour, never a CPU model, OS path or compiler identity. This
//! is an early compatibility check. Per-tick observations are still required.
use std::hint::black_box;

#[cfg(all(test, target_arch = "x86_64"))]
mod fixture {
    pub(super) fn control() -> u32 {
        let mut word = 0u32;
        // SAFETY: STMXCSR writes one u32 to our stack slot.
        unsafe {
            core::arch::asm!("stmxcsr [{0}]", in(reg) &mut word, options(nostack, preserves_flags));
        }
        word
    }

    pub(super) struct Restore(pub(super) u32);
    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: the control word was read from this thread.
            unsafe { super::super::set_sse(self.0) }
        }
    }
}
#[cfg(all(test, target_arch = "x86_64"))]
use fixture::{Restore, control};

/// Run on the connecting thread, which may have inherited audio or
/// graphics control flags and may not yet have a running game.
pub(crate) fn build_tag() -> std::io::Result<[u8; 12]> {
    lichenthrope_game::with_nearest_rounding(checked_tag)
}

fn checked_tag() -> std::io::Result<[u8; 12]> {
    super::check::arithmetic()?;
    let mut hash = blake3::Hasher::new();
    hash.update(env!("CARGO_PKG_VERSION").as_bytes());
    for result in basics() {
        hash.update(&result.to_le_bytes());
    }
    // Exercise the actual software library used by physics and scripts,
    // including large-argument reduction and signed axes.
    for x in black_box([-0.0, 1.0e-300, -0.75, 0.125, 1.0 / 120.0, 67.125, 1.0e26]) {
        for y in [
            libm::sin(x),
            libm::cos(x),
            libm::atan2(x, -1.0),
            libm::pow(0.83, libm::fabs(x)),
            libm::sqrt(libm::fabs(x)),
        ] {
            hash.update(&y.to_bits().to_le_bytes());
        }
    }
    Ok(hash.finalize().as_bytes()[..12].try_into().unwrap())
}

// Dynamic operands prevent the constant evaluator from hiding an FMA,
// a rounding-mode difference, or lost subnormal inputs/outputs.
fn basics() -> [u64; 10] {
    let mut bits = [0u64; 10];
    macro_rules! sample {
        ($f:ty, $i:expr) => {{
            let [one, eps, min, tiny, two] = black_box([
                1.0,
                <$f>::EPSILON,
                <$f>::MIN_POSITIVE,
                <$f>::from_bits(1),
                2.0,
            ]);
            for (i, v) in [
                (one + eps) * (one - eps) - one,
                one + eps / two,
                min / two,
                tiny * two,
                two.sqrt(),
            ]
            .into_iter()
            .enumerate()
            {
                bits[$i + i] = v.to_bits() as u64;
            }
        }};
    }
    sample!(f32, 0);
    sample!(f64, 5);
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_matches_binary32_and_binary64() {
        assert_eq!(
            basics(),
            [
                0,
                0x3f80_0000,
                0x0040_0000,
                2,
                0x3fb5_04f3,
                0,
                0x3ff0_0000_0000_0000,
                0x0008_0000_0000_0000,
                2,
                0x3ff6_a09e_667f_3bcd,
            ]
        );
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn probe_detects_lost_subnormal_results() {
        let restore = Restore(control());
        // SAFETY: all exceptions masked, but deliberately flush underflow
        // results. Restore the caller's environment before the assertion.
        unsafe { super::super::set_sse(0x9f80) }
        let result = super::super::check::arithmetic();
        drop(restore);
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("arithmetic mismatch")
        );
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn audio_control_flags_do_not_change_the_tag_or_escape_the_probe() {
        let _restore = Restore(control());
        let expected = build_tag().unwrap();
        // SAFETY: flush results to zero, mask exceptions, round down.
        unsafe { super::super::set_sse(0xbf80) }
        let got = build_tag().unwrap();
        assert_eq!(control(), 0xbf80);
        assert_eq!(got, expected);
    }
}
