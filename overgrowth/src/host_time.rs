// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Clocks for the UI, profiler and platform. The simulation consumes a fixed
//! step. The wrapping millisecond counter is never the simulation epoch.
use crate::host_abi::{Text, lich_host_timer};
use std::ffi::c_char;
#[cfg(unix)]
use std::ffi::c_int;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(unix)]
unsafe extern "C" {
    fn prctl(op: c_int, ...) -> c_int;
}
static MAIN: AtomicUsize = AtomicUsize::new(0);
#[unsafe(export_name = "_Z20RegisterMainThreadIDv")]
extern "C" fn register() {
    MAIN.store(lichenthrope_storage::current_thread(), Ordering::Release);
}
#[unsafe(export_name = "_Z12IsMainThreadv")]
extern "C" fn main_thread() -> bool {
    MAIN.load(Ordering::Acquire) == lichenthrope_storage::current_thread()
}
#[unsafe(export_name = "_Z16AssertMainThreadv")]
extern "C" fn check_thread() -> bool {
    let here = main_thread();
    if !here {
        eprintln!(
            "It appears a thread has entered a code block that is limited only to the main thread"
        );
    }
    here
}
#[unsafe(export_name = "_Z17NameCurrentThreadPKc")]
unsafe extern "C" fn name(label: *const c_char) {
    #[cfg(unix)]
    unsafe {
        const PR_SET_NAME: c_int = 15;
        prctl(PR_SET_NAME, label, 0usize, 0usize, 0usize);
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadDescription};
        let title: Vec<_> = std::ffi::CStr::from_ptr(label)
            .to_string_lossy()
            .encode_utf16()
            .chain([0])
            .collect();
        SetThreadDescription(GetCurrentThread(), title.as_ptr());
    }
}
#[unsafe(export_name = "_Z15SDL_TS_GetTicksv")]
extern "C" fn ticks() -> u32 {
    lichenthrope_platform::ticks()
}
#[unsafe(export_name = "_Z16GetPrecisionTimev")]
extern "C" fn precise() -> u64 {
    lichenthrope_platform::nanos()
}
#[unsafe(export_name = "_Z13ToNanosecondsm")]
extern "C" fn ns(time: u64) -> u64 {
    time
}
#[unsafe(export_name = "_Z20BusyWaitMillisecondsj")]
extern "C" fn wait(ms: u32) {
    let start = ticks();
    while ticks().wrapping_sub(start) < ms {
        std::hint::spin_loop();
    }
}
#[unsafe(export_name = "_ZN9Stopwatch5StartEv")]
unsafe extern "C" fn start(dest: *mut u32) {
    unsafe { dest.write(ticks()) }
}
#[unsafe(export_name = "_ZN9Stopwatch18ReportMillisecondsEv")]
extern "C" fn elapsed(start: &u32) -> u32 {
    ticks().wrapping_sub(*start)
}
#[unsafe(export_name = "_ZN9Stopwatch13StopAndReportEv")]
extern "C" fn lap(start: &mut u32) -> u32 {
    let now = ticks();
    now.wrapping_sub(std::mem::replace(start, now))
}
#[unsafe(export_name = "_ZN9Stopwatch4StopENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn stop(start: &mut u32, label: &Text) {
    unsafe { lich_host_timer(lap(start).into(), label) }
}
#[unsafe(export_name = "_ZN18PrecisionStopwatch5StartEv")]
unsafe extern "C" fn start_precise(dest: *mut u64) {
    unsafe { dest.write(precise()) }
}
#[unsafe(export_name = "_ZN18PrecisionStopwatch24StopAndReportNanosecondsEv")]
extern "C" fn lap_precise(start: &mut u64) -> u64 {
    let now = precise();
    ns(now.wrapping_sub(std::mem::replace(start, now)))
}
#[unsafe(export_name = "_ZN18PrecisionStopwatch4StopENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn stop_precise(start: &mut u64, label: &Text) {
    unsafe { lich_host_timer(lap_precise(start), label) }
}
