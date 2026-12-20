//! Constant folding must agree with executing the corresponding VM opcode.
//! The host provides pinned power functions in simulation. Presentation
//! and the standalone language library use the platform implementation.
use std::sync::OnceLock;

pub type Power = fn(f64, f64) -> f64;
type Select = fn() -> Option<Power>;
static SELECT: OnceLock<Select> = OnceLock::new();

/// Install once. Compiler workers consult the current thread's math policy.
pub fn register_simulation_math(select: Select) {
    SELECT.get_or_init(|| select);
}

pub(super) fn simulation_power() -> Option<Power> {
    SELECT.get().and_then(|select| select())
}

pub fn power(x: f64, exponent: f64) -> f64 {
    match simulation_power() {
        Some(pow) => pow(x, exponent),
        None => x.powf(exponent),
    }
}
pub fn power_single(x: f32, exponent: f32) -> f32 {
    match simulation_power() {
        Some(pow) => {
            crate::scalar::narrow(pow(crate::scalar::widen(x), crate::scalar::widen(exponent)))
        }
        None => x.powf(exponent),
    }
}
pub(super) fn power_integer(x: f64, exponent: i32) -> f64 {
    power(x, exponent.into())
}
