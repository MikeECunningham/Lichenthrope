//! A host and guest can both inherit the same bad floating-point settings.
//! Exercise the operations used in simulation against the integer script
//! implementation before opening a command stream. This check is local and
//! leaves the wire tag unchanged on compatible machines.
use lichenthrope_language::binary::{self, double, single};
use std::{hint::black_box, io};

#[cold]
fn mismatch(label: &str, actual: u64, expected: u64) -> io::Error {
    io::Error::other(format!(
        "Simulation arithmetic mismatch in {label} (got {actual:x}, expected {expected:x})"
    ))
}

macro_rules! verify {
    ($op:expr, $reference:expr) => {{
        let got = $op.to_bits();
        let want = $reference.to_bits();
        if got != want {
            return Err(mismatch(stringify!($op), got as u64, want as u64));
        }
    }};
}

// Include the first and last subnormal, values next to 1, the midpoint
// above 1, large scales, negative zero and the actual tick interval.
macro_rules! exercise {
    ($real:ty, $fp:ident) => {{
        let values: [$real; 17] = black_box([
            -0.0,
            0.0,
            <$real>::from_bits(1),
            -<$real>::from_bits(3),
            <$real>::from_bits(<$real>::MIN_POSITIVE.to_bits() - 1),
            <$real>::MIN_POSITIVE,
            <$real>::EPSILON * 0.5,
            1.0 - <$real>::EPSILON,
            1.0 + <$real>::EPSILON,
            1.0,
            -3.0,
            1.0 / 120.0,
            9.81,
            -77.125,
            0.99995,
            -2048.0,
            <$real>::MAX,
        ]);
        for a in values {
            verify!(a.abs().sqrt(), $fp::sqrt(a.abs()));
            for b in values {
                verify!((a + b), $fp::add(a, b));
                verify!((a - b), $fp::sub(a, b));
                verify!((a * b), $fp::mul(a, b));
                if !$fp::zero(b) {
                    verify!((a / b), $fp::div(a, b));
                    verify!((a % b), $fp::rem(a, b));
                }
                // Dot products must round the product before accumulation.
                verify!((a * b - 1.0), $fp::sub($fp::mul(a, b), 1.0));
            }
        }
    }};
}

pub(super) fn arithmetic() -> io::Result<()> {
    exercise!(f32, single);
    exercise!(f64, double);
    for val in black_box([
        0.0,
        -0.0,
        1.0e-45,
        1.0e-30,
        3.0 / 120.0,
        1.0000000596046448,
        f64::MAX,
    ]) {
        verify!((val as f32), binary::narrow(val));
        verify!((val as f32 as f64), binary::widen(binary::narrow(val)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_precisions_agree_with_integer_arithmetic() {
        super::arithmetic().unwrap();
    }
}
