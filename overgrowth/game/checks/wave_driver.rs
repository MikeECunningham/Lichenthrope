// SPDX-License-Identifier: Apache-2.0
//! Original level fixture's callback ABI. Gameplay calls the typed planner.
use crate::director::{WaveRaider as Raider, WaveRequest as Request, survival::plan};
#[unsafe(no_mangle)]
extern "C" fn lich_plan_wave(
    request: &Request,
    rows: *mut u8,
    write: unsafe extern "C" fn(*mut u8, *const Raider, usize),
) {
    let result = plan(*request);
    // The callback copies the values synchronously into the VM's array.
    unsafe { write(rows, result.as_ptr(), result.len()) };
}
