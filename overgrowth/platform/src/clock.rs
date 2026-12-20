// SPDX-License-Identifier: Apache-2.0
//! Monotonic host time, deliberately independent of the simulation clock.
use std::{sync::LazyLock, time::Instant};
static START: LazyLock<Instant> = LazyLock::new(Instant::now);
pub fn nanos() -> u64 {
    START.elapsed().as_nanos() as u64
}
pub fn ticks() -> u32 {
    START.elapsed().as_millis() as u32
}
