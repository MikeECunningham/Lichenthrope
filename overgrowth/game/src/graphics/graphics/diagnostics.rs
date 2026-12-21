// SPDX-License-Identifier: Apache-2.0
//! Display timing is local to the render thread. It never enters a tick,
//! state hash or checkpoint. Only copy the diagnostic snapshot on a spike.
#![forbid(unsafe_code)]

use crate::graphics::vulkan::{vk_backend, vk_draw};
use crate::wall::{self, Time};
use std::cell::RefCell;
use std::fmt::Write;

const HISTORY: usize = 120;

struct Timing {
    previous: Option<Time>,
    pipelines: u64,
    frames: u64,
    times: [f64; HISTORY],
}

thread_local! {
    static TIMING: RefCell<Timing> = const { RefCell::new(Timing::new()) };
}

impl Timing {
    const fn new() -> Self {
        Self {
            previous: None,
            pipelines: 0,
            frames: 0,
            times: [0.; HISTORY],
        }
    }

    fn interval(&mut self, ms: f64) -> Option<f64> {
        let count = self.frames.min(HISTORY as u64) as usize;
        let slow = if count >= 60 {
            // Match the old upper median, using the preceding frames only.
            let mut copy = self.times;
            let (_, &mut median, _) =
                copy[..count].select_nth_unstable_by(count / 2, f64::total_cmp);
            (ms > (median * 1.6).max(median + 2.)).then_some(median)
        } else {
            None
        };
        self.times[(self.frames % HISTORY as u64) as usize] = ms;
        self.frames = self.frames.wrapping_add(1);
        slow
    }

    fn sample(&mut self, now: Time, pipelines: u64) -> Option<(u64, f64, f64, u64)> {
        let last = self.previous.replace(now);
        let added = pipelines.wrapping_sub(std::mem::replace(&mut self.pipelines, pipelines));
        let ms = (now - last?).ms();
        let median = self.interval(ms)?;
        Some((self.frames.wrapping_add(1), ms, median, added))
    }
}

pub(super) fn present(vulkan: bool) {
    let now = wall::now();
    let pipelines = if vulkan {
        vk_draw::stats().pipelines
    } else {
        0
    };
    let Some((frame, ms, median, count)) =
        TIMING.with_borrow_mut(|times| times.sample(now, pipelines))
    else {
        return;
    };
    let mut text = format!("Slow frame {frame}: {ms:.3} ms (median {median:.3})");
    if vulkan {
        let d = vk_backend::last_frame();
        let _ = write!(
            text,
            ": slot wait {:.3} ms, submits {}, GPU waits {} ({:.3} ms), pipelines +{}",
            d.slot_wait_ms, d.submits, d.waits, d.wait_ms, count
        );
    }
    crate::logging::Line::new(super::INFO, b"__", b"graphics.cpp", 2511)
        .bytes(text.as_bytes())
        .newline();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cold_start_upper_median_and_moving_window() {
        let mut times = Timing::new();
        for ms in [10.; 30].into_iter().chain([20.; 30]) {
            assert_eq!(times.interval(ms), None);
        }
        assert_eq!(times.interval(32.), None);
        assert_eq!(times.interval(32.01), Some(20.));
        for _ in 0..HISTORY {
            times.interval(1.);
        }
        assert_eq!(times.interval(3.), None);
        assert_eq!(times.interval(3.01), Some(1.));
    }
}
