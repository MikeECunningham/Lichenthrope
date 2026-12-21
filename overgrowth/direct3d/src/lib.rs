// SPDX-License-Identifier: Apache-2.0
//! Compile Overdone's Rust renderer directly into the Bevy game.
#[cfg(windows)]
include!(concat!(env!("OUT_DIR"), "/renderer.rs"));
