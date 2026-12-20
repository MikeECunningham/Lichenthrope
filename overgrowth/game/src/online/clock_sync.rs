// Source/Online/clock_sync.cpp, Overgrowth Online (crxhvrd).
// Rust port for Lichenthrope. SPDX-License-Identifier: Apache-2.0

//! Every peer has its own rolling ping history. Estimate the remote clock
//! offset from the fastest round trips, limiting the bias from queued traffic.

use std::sync::OnceLock;
use std::time::Instant;

const CAPACITY: usize = 16;

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z13OnlineClockMsv"))]
pub(crate) extern "C" fn online_clock_ms() -> f64 {
    if let Some(ms) = crate::timeline::clock_ms() {
        return ms;
    }
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as f64 / 1_000_000.0
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Sample {
    rtt: f64,
    offset: f64,
}

#[derive(Default)]
#[repr(C)]
pub struct Window {
    samples: [Sample; CAPACITY],
    count: usize,
}

impl Window {
    fn active(&self) -> &[Sample] {
        &self.samples[..self.count.min(CAPACITY)]
    }
}

/// A negative return rejects a clock reversal. Otherwise the return value
/// tells the engine how many oldest samples to drop from its deque.
fn sample_trip(sent: f64, remote: f64, arrival: f64, count: usize, out: &mut Sample) -> i32 {
    let rtt = arrival - sent;
    if rtt < 0.0 {
        return -1;
    }
    *out = Sample {
        rtt,
        offset: remote - 0.5 * (sent + arrival),
    };
    count.saturating_sub(CAPACITY - 1) as i32
}

fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut sorted = [0.0; CAPACITY];
    let mut count = 0;
    for value in values {
        let mut at = count;
        while at > 0 && value < sorted[at - 1] {
            sorted[at] = sorted[at - 1];
            at -= 1;
        }
        sorted[at] = value;
        count += 1;
    }
    let mid = count / 2;
    if count == 0 {
        0.0
    } else if count % 2 == 1 {
        sorted[mid]
    } else {
        0.5 * (sorted[mid - 1] + sorted[mid])
    }
}

fn minimum(window: &Window) -> f64 {
    window
        .active()
        .iter()
        .map(|s| s.rtt)
        .reduce(|a, b| if b < a { b } else { a })
        .unwrap_or(0.0)
}

fn round_trip(window: &Window) -> f64 {
    median(window.active().iter().map(|s| s.rtt))
}

fn offset(window: &Window) -> f64 {
    let limit = minimum(window) * 1.25 + 2.0;
    median(
        window
            .active()
            .iter()
            .filter(|sample| sample.rtt <= limit)
            .map(|s| s.offset),
    )
}

// The peer owns its history. Both SDK and Rust callers operate on the same
// rolling samples, in arrival order. The wall clock never drives a timeline.
use crate::{Ptr, view::vector::Ops};

pub(super) const SAMPLES: Ops = Ops::plain(size_of::<Sample>());
const _: () = assert!(size_of::<Sample>() == 16);

unsafe fn window(this: Ptr) -> Window {
    unsafe {
        let count = (SAMPLES.deque_size(this) as usize).min(CAPACITY);
        let mut window = Window {
            count,
            ..Default::default()
        };
        for i in 0..count {
            window.samples[i] = SAMPLES.deque_at(this, i as u64).cast::<Sample>().read();
        }
        window
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN9ClockSync9AddSampleEddd"))]
pub(crate) unsafe extern "C" fn clock_sync_add_sample(
    this: Ptr,
    sent: f64,
    remote: f64,
    arrival: f64,
) {
    unsafe {
        let mut value = Sample::default();
        let discard = sample_trip(
            sent,
            remote,
            arrival,
            SAMPLES.deque_size(this) as usize,
            &mut value,
        );
        if discard < 0 {
            return;
        }
        SAMPLES.deque_emplace(this, false, |dst| dst.cast::<Sample>().write(value));
        for _ in 0..discard {
            SAMPLES.deque_pop(this, true);
        }
    }
}
pub(crate) unsafe extern "C" fn clock_sync_min_rtt(this: Ptr) -> f64 {
    minimum(&unsafe { window(this) })
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZNK9ClockSync3RttEv"))]
pub(crate) unsafe extern "C" fn clock_sync_rtt(this: Ptr) -> f64 {
    round_trip(&unsafe { window(this) })
}
pub(crate) unsafe extern "C" fn clock_sync_offset(this: Ptr) -> f64 {
    offset(&unsafe { window(this) })
}

pub(crate) unsafe fn clock_sync_samples(this: Ptr) -> i32 {
    unsafe { SAMPLES.deque_size(this) as i32 }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "ClockSync",
        ping_sample_rejects_clock_reversal_and_evicts_on_overflow,
        offset_uses_only_fast_samples_including_the_boundary,
        online_clock_is_monotonic,
        live_peer_window_evicts_across_deque_boundaries,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn live_peer_window_evicts_across_deque_boundaries() {
        let mut storage = [0u64; 10];
        let clock = storage.as_mut_ptr().cast();
        unsafe {
            SAMPLES.deque_init(clock);
            for i in 0..360 {
                let t = 10.0 * i as f64;
                clock_sync_add_sample(clock, t, t + 4.0, t + 2.0);
                clock_sync_add_sample(clock, t, t + 7.0, t - 1.0);
            }
            assert_eq!(SAMPLES.deque_size(clock), 16);
            assert_eq!(clock_sync_offset(clock), 3.0);
            assert_eq!(clock_sync_rtt(clock), 2.0);
            for i in 0..16 {
                let t = 3600.0 + 10.0 * i as f64;
                clock_sync_add_sample(clock, t, t + 2.0, t + 8.0);
            }
            assert_eq!(clock_sync_min_rtt(clock), 8.0);
            assert_eq!(clock_sync_offset(clock), -2.0);
            SAMPLES.deque_release(clock);
        }
    }

    #[cfg_attr(test, test)]
    fn ping_sample_rejects_clock_reversal_and_evicts_on_overflow() {
        let mut sample = Sample::default();
        assert_eq!(sample_trip(10.0, 31.0, 9.0, 0, &mut sample), -1);
        assert_eq!(sample, Sample::default());
        assert_eq!(sample_trip(10.0, 31.0, 14.0, 15, &mut sample), 0);
        assert_eq!(
            sample,
            Sample {
                rtt: 4.0,
                offset: 19.0
            }
        );
        assert_eq!(sample_trip(10.0, 31.0, 14.0, 16, &mut sample), 1);
    }

    #[cfg_attr(test, test)]
    fn offset_uses_only_fast_samples_including_the_boundary() {
        let mut window = Window::default();
        assert_eq!(round_trip(&window), 0.0);
        assert_eq!(offset(&window), 0.0);
        for (rtt, offset) in [(60.0, 45.0), (8.0, -10.0), (12.0, -14.0), (12.001, 75.0)] {
            window.samples[window.count] = Sample { rtt, offset };
            window.count += 1;
        }
        assert_eq!(minimum(&window), 8.0);
        assert_eq!(round_trip(&window), 0.5 * (12.0 + 12.001));
        assert_eq!(offset(&window), -12.0);
    }

    #[cfg_attr(test, test)]
    fn online_clock_is_monotonic() {
        let first = online_clock_ms();
        assert!(first >= 0.0 && online_clock_ms() >= first);
    }
}
