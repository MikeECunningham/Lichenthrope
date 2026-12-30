//! AI/sample_interfaces from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/sample_interfaces.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text, zero_bytes};

const BUILD_CONTEXT_M_MESSAGE_COUNT: usize = 8016;
const BUILD_CONTEXT_M_TEXT_POOL_SIZE: usize = 16020;
const BUILD_CONTEXT_M_TEXT_POOL: usize = 8020;
const BUILD_CONTEXT_M_MESSAGES: usize = 16;
const FILE_IO_M_FP: usize = 8;
const FILE_IO_M_MODE: usize = 16;

// BuildContext::BuildContext
pub(crate) unsafe extern "C" fn initialize_build_context_build_context(this: Ptr) {
    unsafe {
        context::init(this);
        this.cast::<*const ()>().write(build::VIRTUALS);
        *this.add(BUILD_CONTEXT_M_MESSAGE_COUNT).cast::<i32>() = 0i32;
        *this.add(BUILD_CONTEXT_M_TEXT_POOL_SIZE).cast::<i32>() = 0i32;
        ffi::rc_context_reset_timers(this);
    }
}

// BuildContext::doResetLog

// Virtual functions for custom implementations.
pub(crate) unsafe extern "C" fn build_context_do_reset_log(this: Ptr) {
    unsafe {
        *this.add(BUILD_CONTEXT_M_MESSAGE_COUNT).cast::<i32>() = 0i32;
        *this.add(BUILD_CONTEXT_M_TEXT_POOL_SIZE).cast::<i32>() = 0i32;
    }
}

// BuildContext::doLog
pub(crate) unsafe extern "C" fn build_context_do_log(this: Ptr, category: u32, msg: Ptr, len: i32) {
    unsafe {
        if !(len != 0i32) {
            return;
        }
        if *this.add(BUILD_CONTEXT_M_MESSAGE_COUNT).cast::<i32>() >= 1000i32 {
            return;
        }
        let dst_value: Ptr = array_element::<1>(
            this.add(BUILD_CONTEXT_M_TEXT_POOL),
            *this.add(BUILD_CONTEXT_M_TEXT_POOL_SIZE).cast::<i32>() as isize,
        );
        let n: i32 = 8000i32.wrapping_sub(*this.add(BUILD_CONTEXT_M_TEXT_POOL_SIZE).cast::<i32>());
        if n < 2i32 {
            return;
        }
        let cat: Ptr = dst_value;
        let text: Ptr = dst_value.wrapping_offset(1i32 as isize);
        let maxtext: i32 = n.wrapping_sub(1i32);
        // Store category
        *cat.cast::<i8>() = category as i8;
        // Store message
        let count: i32 = i32::min(len.wrapping_add(1i32), maxtext);
        ffi::memcpy(text, msg, count as u64);
        *(array_element::<1>(text, count.wrapping_sub(1i32) as isize)).cast::<i8>() = 0i8;
        {
            let place = this.add(BUILD_CONTEXT_M_TEXT_POOL_SIZE);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32.wrapping_add(count));
        };
        *(array_element::<8>(this.add(BUILD_CONTEXT_M_MESSAGES), {
            let place = this.add(BUILD_CONTEXT_M_MESSAGE_COUNT);
            let previous = *place.cast::<i32>();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            previous
        } as isize))
        .cast::<Ptr>() = dst_value;
    }
}

// BuildContext::doResetTimers
pub(crate) unsafe extern "C" fn build_context_do_reset_timers(_this: Ptr) {
    {}
}

// BuildContext::doStartTimer
pub(crate) unsafe extern "C" fn build_context_do_start_timer(_this: Ptr, _label: u32) {
    {}
}

// BuildContext::doStopTimer
pub(crate) unsafe extern "C" fn build_context_do_stop_timer(_this: Ptr, _label: u32) {
    {}
}

// BuildContext::doGetAccumulatedTime
pub(crate) unsafe extern "C" fn build_context_do_get_accumulated_time(
    _this: Ptr,
    _label: u32,
) -> i32 {
    0i32
}

// BuildContext::dumpLog
crate::variadic::entry!("_ZN12BuildContext7dumpLogEPKcz", build_context_dump_log);
pub(crate) unsafe extern "C" fn build_context_dump_log(this: Ptr, format: Ptr, variadic_args: Ptr) {
    unsafe {
        // Print header.
        let ap = variadic_args;

        ffi::vprintf(format, ap);

        ffi::printf(c_text(c"\x0a"));
        // Print messages
        let tab_stops_storage = std::pin::pin!(Storage::<16>::new(None));
        let tab_stops = tab_stops_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<i32>() = 28i32;
                *dst.add(4).cast::<i32>() = 36i32;
                *dst.add(8).cast::<i32>() = 44i32;
                *dst.add(12).cast::<i32>() = 52i32;
            };
        });
        {
            let mut i: i32 = 0i32;
            while i < *this.add(BUILD_CONTEXT_M_MESSAGE_COUNT).cast::<i32>() {
                {
                    let mut msg: Ptr =
                        (*(array_element::<8>(this.add(BUILD_CONTEXT_M_MESSAGES), i as isize))
                            .cast::<Ptr>())
                        .wrapping_offset(1i32 as isize);
                    let mut n: i32 = 0i32;
                    while *msg.cast::<i8>() != 0i8 {
                        if (*msg.cast::<i8>() as i32) == (9i8 as i32) {
                            let mut count: i32 = 1i32;
                            {
                                let range4: Ptr = tab_stops;
                                let mut begin4: Ptr = range4;
                                let end4: Ptr = range4.wrapping_offset((4i64 as isize) * 4);
                                'cycle_3: while begin4 != end4 {
                                    {
                                        let j: i32 = *begin4.cast::<i32>();
                                        {
                                            if n < j {
                                                count = j.wrapping_sub(n);
                                                break 'cycle_3;
                                            }
                                        }
                                    }
                                    begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                            while ({
                                count = count.wrapping_sub(1i32);
                                count
                            } != 0i32)
                            {
                                ffi::putchar(32i8 as i32);
                                n = n.wrapping_add(1i32);
                            }
                        } else {
                            ffi::putchar(*msg.cast::<i8>() as i32);
                            n = n.wrapping_add(1i32);
                        }
                        msg = msg.wrapping_offset(1i32 as isize);
                    }
                    ffi::putchar(10i8 as i32);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// FileIO::~FileIO
pub(crate) unsafe extern "C" fn destroy_file_io_file_io(this: Ptr) {
    unsafe {
        if !(*this.add(FILE_IO_M_FP).cast::<Ptr>()).is_null() {
            ffi::fclose(*this.add(FILE_IO_M_FP).cast::<Ptr>());
        }
    }
}

// FileIO::isWriting
pub(crate) unsafe extern "C" fn file_io_is_writing(this: Ptr) -> bool {
    unsafe { *this.add(FILE_IO_M_MODE).cast::<i32>() == 1i32 }
}

// FileIO::isReading
pub(crate) unsafe extern "C" fn file_io_is_reading(this: Ptr) -> bool {
    unsafe { *this.add(FILE_IO_M_MODE).cast::<i32>() == 2i32 }
}

// FileIO::write
pub(crate) unsafe extern "C" fn file_io_write(this: Ptr, ptr_2: Ptr, size: u64) -> bool {
    unsafe {
        if (*this.add(FILE_IO_M_FP).cast::<Ptr>()).is_null()
            || (*this.add(FILE_IO_M_MODE).cast::<i32>() != 1i32)
        {
            return false;
        }
        ffi::fwrite(
            ptr_2,
            size,
            1i32 as u64,
            *this.add(FILE_IO_M_FP).cast::<Ptr>(),
        );
        true
    }
}

// FileIO::read
pub(crate) unsafe extern "C" fn file_io_read(this: Ptr, ptr_2: Ptr, size: u64) -> bool {
    unsafe {
        if (*this.add(FILE_IO_M_FP).cast::<Ptr>()).is_null()
            || (*this.add(FILE_IO_M_MODE).cast::<i32>() != 2i32)
        {
            return false;
        }
        let read_len: u64 = ffi::fread(
            ptr_2,
            size,
            1i32 as u64,
            *this.add(FILE_IO_M_FP).cast::<Ptr>(),
        );
        read_len == (1i32 as u64)
    }
}

mod context {
    use crate::Ptr;
    // rcContext has two switches. Its default log and profiling callbacks
    // deliberately do nothing. BuildContext replaces them during construction.
    crate::class::root_class!("9rcContext"; end,delete,reset,log,reset,timer,timer,elapsed);
    pub(crate) unsafe extern "C" fn init(p: Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            p.add(8).write(1);
            p.add(9).write(1);
        }
    }
    unsafe extern "C" fn end(_: Ptr) {}
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<16>(p) }
    }
    unsafe extern "C" fn reset(_: Ptr) {}
    unsafe extern "C" fn log(_: Ptr, _: u32, _: Ptr, _: i32) {}
    unsafe extern "C" fn timer(_: Ptr, _: u32) {}
    unsafe extern "C" fn elapsed(_: Ptr, _: u32) -> i32 {
        -1
    }
}

mod build {
    use super::*;
    crate::class::derived_class!("12BuildContext", crate::ai::sample_interfaces::context::INFO;
        release,delete,build_context_do_reset_log,build_context_do_log,build_context_do_reset_timers,
        build_context_do_start_timer,build_context_do_stop_timer,build_context_do_get_accumulated_time);
    unsafe extern "C" fn release(_: Ptr) {}
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<16024>(p) }
    }
}
mod file {
    use super::*;
    crate::class::derived_class!("6FileIO", crate::ai::recast_dump::IO_CLASS;
        destroy_file_io_file_io,delete,file_io_is_writing,file_io_is_reading,file_io_write,file_io_read);
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            destroy_file_io_file_io(p);
            crate::view::allocations::delete_scalar::<24>(p)
        }
    }
}
