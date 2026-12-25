//! Reference harnesses compare unpinned C++ and Rust on the same machine.
#![allow(dead_code)]
pub fn sin_cos(x: f32) -> (f32, f32) {
    x.sin_cos()
}
pub fn atan2f(y: f32, x: f32) -> f32 {
    y.atan2(x)
}
pub fn roundf(x: f32) -> f32 {
    x.round()
}
pub fn tanf(x: f32) -> f32 {
    x.tan()
}
pub fn atanf(x: f32) -> f32 {
    x.atan()
}
pub fn pow(x: f64, n: f64) -> f64 {
    x.powf(n)
}
