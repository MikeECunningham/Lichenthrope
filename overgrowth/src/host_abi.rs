// SPDX-License-Identifier: Apache-2.0
//! Borrow the game's in-place byte strings directly.
pub(crate) use lichenthrope_game::EngineText as Text;
use std::ffi::c_void;
pub(crate) type Handle = *mut c_void;
pub(crate) type Const = *const c_void;
unsafe extern "C" {
    pub(crate) fn lich_host_timer(elapsed: u64, label: *const Text);
}
