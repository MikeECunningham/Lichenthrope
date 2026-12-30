// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Clocks for the UI, profiler and platform. The simulation consumes a fixed
//! step. The wrapping millisecond counter is never the simulation epoch.
use crate::host_abi::{Text, lich_host_timer};
use std::ffi::c_char;
#[cfg(unix)]
use std::ffi::c_int;

#[cfg(unix)]
unsafe extern "C" {
    fn prctl(op: c_int, ...) -> c_int;
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z17NameCurrentThreadPKc"))]
pub(crate) unsafe extern "C" fn name(label: *const c_char) {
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
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z15SDL_TS_GetTicksv"))]
pub(crate) extern "C" fn ticks() -> u32 {
    lichenthrope_platform::ticks()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16GetPrecisionTimev"))]
pub(crate) extern "C" fn precise() -> u64 {
    lichenthrope_platform::nanos()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z13ToNanosecondsm"))]
pub(crate) extern "C" fn ns(time: u64) -> u64 {
    time
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z20BusyWaitMillisecondsj"))]
extern "C" fn wait(ms: u32) {
    let start = ticks();
    while ticks().wrapping_sub(start) < ms {
        std::hint::spin_loop();
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9Stopwatch5StartEv"))]
unsafe extern "C" fn start(dest: *mut u32) {
    unsafe { dest.write(ticks()) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9Stopwatch18ReportMillisecondsEv"))]
extern "C" fn elapsed(start: &u32) -> u32 {
    ticks().wrapping_sub(*start)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9Stopwatch13StopAndReportEv"))]
extern "C" fn lap(start: &mut u32) -> u32 {
    let now = ticks();
    now.wrapping_sub(std::mem::replace(start, now))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9Stopwatch4StopENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
extern "C" fn stop(start: &mut u32, label: &Text) {
    unsafe { lich_host_timer(lap(start).into(), std::ptr::from_ref(label).cast_mut().cast()) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18PrecisionStopwatch5StartEv"))]
pub(crate) unsafe extern "C" fn start_precise(dest: *mut u64) {
    unsafe { dest.write(precise()) }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18PrecisionStopwatch24StopAndReportNanosecondsEv"))]
pub(crate) extern "C" fn lap_precise(start: &mut u64) -> u64 {
    let now = precise();
    ns(now.wrapping_sub(std::mem::replace(start, now)))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN18PrecisionStopwatch4StopENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"))]
extern "C" fn stop_precise(start: &mut u64, label: &Text) {
    unsafe { lich_host_timer(lap_precise(start), std::ptr::from_ref(label).cast_mut().cast()) }
}
