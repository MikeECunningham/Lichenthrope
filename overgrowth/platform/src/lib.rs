// SPDX-License-Identifier: Apache-2.0
//! Main-thread platform services. Interactive input uses physical keys
//! and normalized controllers. Only command sampling enters the simulator.
#![deny(unsafe_op_in_unsafe_fn)]
mod clock;
mod context;
pub mod event;
pub mod keys;
pub mod pads;
mod pointer;
pub mod window;
pub use clock::{nanos, ticks};
