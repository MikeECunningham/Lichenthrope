//! Display-only frame timing, simulation rate and bandwidth.
//! The command link counts complete frames on its reader and writer threads.
//! No simulation decisions or checkpoint data depend on these counters.
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static UP: AtomicU64 = AtomicU64::new(0);
static DOWN: AtomicU64 = AtomicU64::new(0);
static TICKS: AtomicU64 = AtomicU64::new(0);

/// Report one forward scene update. The timeline clock itself can jump
/// backwards during reconciliation, seeking or a checkpoint load.
pub fn simulation_tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn sent(bytes: usize) {
    UP.fetch_add(bytes as u64, Ordering::Relaxed);
}

pub fn received(bytes: usize) {
    DOWN.fetch_add(bytes as u64, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
struct Sample {
    at: Instant,
    ticks: u64,
    up: u64,
    down: u64,
}

#[derive(Default)]
pub(crate) struct Rates {
    ticks_per_second: f64,
    incoming: f64,
    outgoing: f64,
}

impl Rates {
    pub(crate) fn frame_labels(&self, [mean, fastest, slowest]: [f64; 3]) -> (String, String) {
        if mean <= 0.0 {
            return (
                "FPS: sampling   TPS: sampling".into(),
                "Frame time: sampling".into(),
            );
        }
        let fps = |ms: f64| {
            if ms > 0.0 {
                (1000.0 / ms).round() as u32
            } else {
                0
            }
        };
        (
            format!(
                "FPS: [{}, {}] avg: {}   TPS: {:.0}",
                fps(slowest),
                fps(fastest),
                fps(mean),
                self.ticks_per_second
            ),
            format!("Frame time: [{fastest:.3}, {slowest:.3}] ms avg: {mean:.3} ms"),
        )
    }

    pub(crate) fn add_peer(&mut self, incoming: f32, outgoing: f32) {
        if incoming.is_finite() && incoming > 0.0 {
            self.incoming += f64::from(incoming);
        }
        if outgoing.is_finite() && outgoing > 0.0 {
            self.outgoing += f64::from(outgoing);
        }
    }

    pub(crate) fn label(&self) -> String {
        let rx = self.incoming * 0.008;
        let tx = self.outgoing * 0.008;
        format!("Net avg: {:.1} kbit/s (in {rx:.1}, out {tx:.1})", rx + tx)
    }
}

impl Sample {
    fn rates(self, previous: Option<Self>) -> Rates {
        let Some(old) = previous else {
            return Rates::default();
        };
        let seconds = self.at.duration_since(old.at).as_secs_f64();
        Rates {
            ticks_per_second: self.ticks.wrapping_sub(old.ticks) as f64 / seconds,
            incoming: self.down.wrapping_sub(old.down) as f64 / seconds,
            outgoing: self.up.wrapping_sub(old.up) as f64 / seconds,
        }
    }
}

#[derive(Clone, Copy)]
struct Window {
    start: Sample,
    last: Instant,
    fastest: Duration,
    slowest: Duration,
    frames: u32,
}

impl Window {
    fn new(start: Sample) -> Self {
        Self {
            start,
            last: start.at,
            fastest: Duration::MAX,
            slowest: Duration::ZERO,
            frames: 0,
        }
    }

    fn frame(&mut self, at: Instant) -> Option<[f64; 3]> {
        let delta = at.duration_since(self.last);
        self.last = at;
        self.fastest = self.fastest.min(delta);
        self.slowest = self.slowest.max(delta);
        self.frames += 1;
        let elapsed = at.duration_since(self.start.at);
        (elapsed >= Duration::from_secs(1)).then(|| {
            [
                1000.0 * elapsed.as_secs_f64() / f64::from(self.frames),
                1000.0 * self.fastest.as_secs_f64(),
                1000.0 * self.slowest.as_secs_f64(),
            ]
        })
    }
}

// Only the render thread samples the counters. Use the same real intervals
// for frame statistics and command traffic without changing the game timer.
pub(crate) fn sample(visible: bool) -> Option<(Rates, [f64; 3])> {
    thread_local! {
        static WINDOW: Cell<Option<Window>> = const { Cell::new(None) };
    }
    if !visible {
        WINDOW.set(None);
        return None;
    }
    let at = Instant::now();
    let mut previous = WINDOW.get();
    let frame_times = if let Some(ref mut window) = previous {
        let Some(times) = window.frame(at) else {
            WINDOW.set(previous);
            return None;
        };
        times
    } else {
        [0.0; 3]
    };
    let now = Sample {
        at,
        ticks: TICKS.load(Ordering::Relaxed),
        up: UP.load(Ordering::Relaxed),
        down: DOWN.load(Ordering::Relaxed),
    };
    WINDOW.set(Some(Window::new(now)));
    Some((now.rates(previous.map(|w| w.start)), frame_times))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combine_peer_rates_and_real_time_command_deltas_once() {
        let first = Sample {
            at: Instant::now(),
            ticks: 600,
            up: 100,
            down: 300,
        };
        let second = Sample {
            at: first.at + Duration::from_millis(1250),
            ticks: 750,
            up: 1350,
            down: 2800,
        };
        let mut rates = second.rates(Some(first));
        rates.add_peer(500., 125.);
        rates.add_peer(250., 875.);
        rates.add_peer(f32::NAN, -1.);
        assert_eq!(rates.label(), "Net avg: 38.0 kbit/s (in 22.0, out 16.0)");
        assert_eq!(rates.ticks_per_second, 120.0);
        assert_eq!(
            second.rates(None).label(),
            "Net avg: 0.0 kbit/s (in 0.0, out 0.0)"
        );
    }

    #[test]
    fn catch_up_and_pause_change_tps_independently_of_rendering() {
        let mut now = Sample {
            at: Instant::now(),
            ticks: u64::MAX - 50,
            up: 0,
            down: 0,
        };
        assert_eq!(
            now.rates(None).frame_labels([0.; 3]).0,
            "FPS: sampling   TPS: sampling"
        );
        for (steps, expected) in [(3, 120), (0, 0), (1, 40)] {
            let first = now;
            let mut window = Window::new(first);
            for frame in 1..=40 {
                now.at += Duration::from_millis(25);
                now.ticks = now.ticks.wrapping_add(steps);
                let times = window.frame(now.at);
                if frame < 40 {
                    assert!(times.is_none());
                } else {
                    let (label, _) = now.rates(Some(first)).frame_labels(times.unwrap());
                    assert_eq!(label, format!("FPS: [40, 40] avg: 40   TPS: {expected}"));
                }
            }
            assert_eq!(now.rates(Some(first)).ticks_per_second, f64::from(expected));
        }
    }

    #[test]
    fn frame_statistics_count_elapsed_intervals_and_ignore_uptime() {
        let start = Instant::now() + Duration::from_secs(72000);
        let mut window = Window::new(Sample {
            at: start,
            ticks: 0,
            up: 0,
            down: 0,
        });
        for i in 1..=49 {
            assert!(
                window
                    .frame(start + Duration::from_millis(20 * i))
                    .is_none()
            );
        }
        assert_eq!(
            window.frame(start + Duration::from_millis(1050)),
            Some([21., 20., 70.])
        );
    }

    #[test]
    fn toggling_resets_the_measurement_window() {
        assert!(sample(false).is_none());
        assert!(sample(true).is_some());
        assert!(sample(true).is_none());
        assert!(sample(false).is_none());
        assert!(sample(true).is_some());
    }
}
