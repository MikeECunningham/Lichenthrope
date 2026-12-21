//! Internal/timer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: timer.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The timer handles fixed or dynamic timeSteps
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------


#[rustfmt::skip]
#[path = "bindings/timer.rs"]
mod ffi;

use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed},
};

fn steps(
    tick: u32,
    last: &mut u32,
    fraction: &mut f64,
    error: &mut f32,
    frequency: i32,
    time_scale: f32,
) -> i32 {
    let elapsed = tick.wrapping_sub(*last);
    *last = tick;
    if !time_scale.is_finite() || time_scale <= 0.0 {
        return 0;
    }
    let scaled = *fraction + elapsed as f64 * frequency as f64 * time_scale as f64;
    *fraction = scaled % 1000.;
    *error = (*fraction / 1000.) as f32;
    // Drop excess whole steps after a level load. Never carry a stale backlog.
    (scaled / 1000.).min(4.) as i32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub end: u32,
    pub start: u32,
    pub scale: f32,
}

fn slow_layer(now: u32, scale: f32, duration: f32, delay: f32) -> Layer {
    let start = now.wrapping_add_signed((delay * 1000.) as i32);
    Layer {
        start,
        end: start.wrapping_add_signed((duration * 1000.) as i32),
        scale,
    }
}

// A fixed replay cannot consult SDL time. Count remaining cue time in
// 1/120 milliseconds so one ordinary 120 Hz step is exactly 1000 units.
// Both counters already travel in the layer checkpoint. A rewind therefore
// restores delays, overlaps and the precise phase of the slowdown together.
fn fixed_layer(scale: f32, duration: f32, delay: f32) -> Layer {
    let ms = |seconds: f32| (seconds * 1000.) as i32;
    let units = |millis: i32| (millis.max(0) as u32).saturating_mul(120);
    let start = ms(delay);
    Layer {
        start: units(start),
        end: units(start.saturating_add(ms(duration))),
        scale,
    }
}

fn elapse(layers: &mut [Layer], dt: f32, scale: f32) {
    if layers.is_empty() || scale <= 0. || !scale.is_finite() {
        return;
    }
    let elapsed = ((dt * 120_000.) / scale).round() as u32;
    for layer in layers {
        layer.start = layer.start.saturating_sub(elapsed);
        layer.end = layer.end.saturating_sub(elapsed);
    }
}

fn timer_tick(
    now: u32,
    frames: &mut u64,
    time: &mut f32,
    dt: f32,
    scale: &mut f32,
    target: f32,
    layers: &mut [Layer],
) -> usize {
    *frames = frames.wrapping_add(1);
    let mut goal = target;
    let mut retained = 0;
    for i in 0..layers.len() {
        let layer = layers[i];
        // Apply before expiry. The last tick of a slow-motion effect matters.
        if layer.start <= now {
            goal = goal.min(layer.scale);
        }
        if layer.end > now {
            layers[retained] = layer;
            retained += 1;
        }
    }
    const INERTIA: f32 = 0.6;
    *scale = goal * (1. - INERTIA) + *scale * INERTIA;
    *time += dt;
    retained
}

fn interp(error: f32, period: i32, progress: i32) -> f32 {
    let w = 1. / period as f32;
    w * progress as f32 + error * w
}

fn render_time(game: f32, error: f32, dt: f32, frozen: bool, freeze_time: f32) -> f32 {
    if frozen {
        freeze_time
    } else {
        game + error * dt
    }
}

const N: usize = 30;
fn frame_sample(window: &mut [u64; N], stamp: u64) {
    // The first SDL sample is an absolute counter, often days of uptime.
    // Treat it as the origin. A zero -> uptime interval overflows the FPS
    // label and skews the fastest and slowest readings during warmup.
    if window[N - 1] == 0 || stamp < window[N - 1] {
        window.fill(stamp);
        return;
    }
    window.copy_within(1.., 0);
    window[N - 1] = stamp;
}
fn frame_span(window: &[u64; N], kind: i32) -> u64 {
    if kind == 0 {
        return window[N - 1].wrapping_sub(window[0]);
    }
    window
        .windows(2)
        .map(|w| w[1].wrapping_sub(w[0]))
        .fold(0, |best, d| {
            if kind > 0 {
                best.max(d)
            } else if best == 0 {
                d
            } else {
                best.min(d)
            }
        })
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "FixedStepTimer",
        frame_counter_warmup_does_not_count_machine_uptime,
        wrap_pause_resume_and_hours_in_lobby,
        expired_layer_applies_once_delayed_layer_is_kept,
        a_slow_camera_does_not_slow_its_own_expiry,
        a_delayed_layer_can_begin_during_an_earlier_slowdown,
        interpolates_substeps_and_honors_capture_freeze,
        restore_rewinds_effects_without_rewinding_the_display,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn restore_rewinds_effects_without_rewinding_the_display() {
        let timer = Timer::new();
        timer.timestep.set(1. / 120.);
        timer.frequency.store(120, Relaxed);
        timer
            .cadence
            .lock()
            .unwrap()
            .layers
            .extend([fixed_layer(0.3, 0.18, 0.), fixed_layer(0.1, 0.06, 0.12)]);
        for _ in 0..3 {
            timer.advance(None);
        }
        let checkpoint = timer.snapshot();
        assert_eq!(checkpoint.layers.len(), 2);
        let run = || {
            (0..128)
                .map(|_| {
                    timer.advance(None);
                    (timer.scale.get().to_bits(), timer.time.get().to_bits())
                })
                .collect::<Vec<_>>()
        };
        let first = run();
        assert!(!timer.has_slow_motion());
        timer.error.set(0.625);
        timer.wall_time.set(1000.);
        timer.restore(checkpoint);
        assert_eq!(timer.error.get(), 0.625);
        assert_eq!(timer.wall_time.get(), 1000.);
        assert_eq!(first, run());
    }

    #[cfg_attr(test, test)]
    fn frame_counter_warmup_does_not_count_machine_uptime() {
        let mut window = [0; N];
        let boot = 141_358_672_000_000u64;
        frame_sample(&mut window, boot);
        for kind in -1..=1 {
            assert_eq!(frame_span(&window, kind), 0);
        }
        for frame in 1..=50 {
            frame_sample(&mut window, boot + 16_000_000 * frame);
            assert_eq!(frame_span(&window, 1), 16_000_000);
            assert_eq!(frame_span(&window, -1), 16_000_000);
            assert_eq!(frame_span(&window, 0), 16_000_000 * frame.min(29));
        }
        frame_sample(&mut window, 42);
        assert_eq!(frame_span(&window, 0), 0);
    }
    #[cfg_attr(test, test)]
    fn wrap_pause_resume_and_hours_in_lobby() {
        let (mut tick, mut rest, mut error) = (u32::MAX - 4, 0., 0.);
        assert_eq!(steps(5, &mut tick, &mut rest, &mut error, 120, 1.), 1);
        assert_eq!(error, 0.2);
        assert_eq!(steps(500, &mut tick, &mut rest, &mut error, 120, 0.), 0);
        assert_eq!(
            steps(36_000_500, &mut tick, &mut rest, &mut error, 120, 1.),
            4
        );
        assert_eq!(error, 0.2);
        assert_eq!(
            steps(36_000_507, &mut tick, &mut rest, &mut error, 120, 1.),
            1
        );
    }
    #[cfg_attr(test, test)]
    fn expired_layer_applies_once_delayed_layer_is_kept() {
        let delayed = slow_layer(10, 0.1, 2., 1.);
        let mut layers = [slow_layer(10, 0.25, 0.5, 0.), delayed];
        let (mut frames, mut time, mut scale) = (0, 0., 1.);
        let n = timer_tick(
            510,
            &mut frames,
            &mut time,
            0.125,
            &mut scale,
            1.,
            &mut layers,
        );
        assert_eq!((n, layers[0], frames, time), (1, delayed, 1, 0.125));
        assert!((scale - 0.7).abs() < 1e-6);
    }
    #[cfg_attr(test, test)]
    fn a_slow_camera_does_not_slow_its_own_expiry() {
        for target in [1., 0.8, 0.5] {
            let mut layers = [fixed_layer(0.1, 0.7, 0.05)];
            let (mut frame, mut time, mut scale) = (0, 0., target);
            let mut elapsed = 0.;
            let dt = 1. / 120.;
            for _ in 0..100 {
                let interval = dt / scale;
                elapsed += interval;
                elapse(&mut layers, dt, scale);
                let n = timer_tick(
                    0,
                    &mut frame,
                    &mut time,
                    dt,
                    &mut scale,
                    target,
                    &mut layers,
                );
                if elapsed < 0.049 {
                    assert_eq!(scale, target);
                }
                if n == 0 {
                    assert!(scale < 0.11);
                    assert!((0.749..=0.751 + interval).contains(&elapsed));
                    break;
                }
            }
            assert_eq!(layers[0].end, 0);
        }
    }

    #[cfg_attr(test, test)]
    fn a_delayed_layer_can_begin_during_an_earlier_slowdown() {
        let mut layers = [fixed_layer(0.25, 0.1, 0.), fixed_layer(0.1, 0.1, 0.05)];
        elapse(&mut layers, 1. / 120., 0.25);
        assert_eq!(layers[1].start, 2000);
        let mut restored = layers;
        elapse(&mut restored, 1. / 120., 0.25);
        assert_eq!(restored[1].start, 0);
        assert_eq!(restored[0].end, 4000);
        assert_eq!(restored[1].end, 10000);
    }

    #[cfg_attr(test, test)]
    fn interpolates_substeps_and_honors_capture_freeze() {
        assert_eq!(interp(0.5, 4, 1), 0.375);
        assert_eq!(render_time(10., 0.5, 0.125, false, 2.), 10.0625);
        assert_eq!(render_time(10., 0.5, 0.125, true, 2.), 2.);
    }
}

use crate::switch::Scalar;

struct Cadence {
    last_tick: u32,
    fraction: f64,
    frames: [u64; N],
    layers: Vec<Layer>,
}

/// Fields are sampled independently by the graphics, audio and simulation
/// jobs. Only the owner updates the clock, outside the worker phases.
pub(crate) struct Timer {
    pub(crate) target: Scalar,
    pub(crate) scale: Scalar,
    pub(crate) timestep: Scalar,
    pub(crate) error: Scalar,
    pub(crate) time: Scalar,
    pub(crate) wall_time: Scalar,
    pub(crate) freeze_time: Scalar,
    frozen: AtomicBool,
    wall_ticks: AtomicU32,
    updates: AtomicI32,
    frequency: AtomicI32,
    frame_count: AtomicU64,
    cadence: Mutex<Cadence>,
}
pub(crate) static GAME: Timer = Timer::new();
pub(crate) static UI: Timer = Timer::new();

impl Timer {
    const fn new() -> Self {
        Self {
            target: Scalar::new(1.),
            scale: Scalar::new(1.),
            timestep: Scalar::new(0.),
            error: Scalar::new(0.),
            time: Scalar::new(0.),
            wall_time: Scalar::new(0.),
            wall_ticks: AtomicU32::new(0),
            updates: AtomicI32::new(0),
            frequency: AtomicI32::new(30),
            frame_count: AtomicU64::new(0),
            frozen: AtomicBool::new(false),
            freeze_time: Scalar::new(0.),
            cadence: Mutex::new(Cadence {
                last_tick: 0,
                fraction: 0.,
                frames: [0; N],
                layers: Vec::new(),
            }),
        }
    }

    fn fixed_effects(&self) -> bool {
        std::ptr::eq(self, &GAME) && crate::timeline::active()
    }

    pub(crate) fn update_wall_time(&self) {
        let now = wall_ticks();
        self.wall_ticks.store(now, Relaxed);
        self.wall_time.set(now as f32 / 1000.);
    }

    pub(crate) fn update(&self) {
        let now = (!self.fixed_effects()).then(|| simulation_millis(wall_ticks()));
        self.advance(now);
    }

    fn advance(&self, now: Option<u32>) {
        let dt = self.timestep.get();
        let mut scale = self.scale.get();
        let mut game_time = self.time.get();
        let mut frames = self.frame_count.load(Relaxed);
        let layers = &mut self.cadence.lock().unwrap().layers;
        if now.is_none() {
            elapse(layers, dt, scale);
        }
        let count = timer_tick(
            now.unwrap_or_default(),
            &mut frames,
            &mut game_time,
            dt,
            &mut scale,
            self.target.get(),
            layers,
        );
        layers.truncate(count);
        self.scale.set(scale);
        self.time.set(game_time);
        self.frame_count.store(frames, Relaxed);
    }

    pub(crate) fn reset_time(&self) {
        self.frame_count.store(0, Relaxed);
        self.time.set(0.);
        self.cancel_slow_motion();
    }
    pub(crate) fn updates(&self) -> i32 {
        self.updates.load(Relaxed)
    }
    pub(crate) fn frequency(&self) -> i32 {
        self.frequency.load(Relaxed)
    }
    pub(crate) fn set_frozen(&self, frozen: bool) {
        self.frozen.store(frozen, Relaxed)
    }
    pub(crate) fn wall_ticks(&self) -> u32 {
        self.wall_ticks.load(Relaxed)
    }
    pub(crate) fn interp(&self, period: i32, progress: i32) -> f32 {
        interp(self.error.get(), period, progress)
    }
    pub(crate) fn render_time(&self) -> f32 {
        render_time(
            self.time.get(),
            self.error.get(),
            self.timestep.get(),
            self.frozen.load(Relaxed),
            self.freeze_time.get(),
        )
    }
    pub(crate) fn set_frequency(&self, sims: i32) {
        let now = wall_ticks();
        self.frequency.store(sims, Relaxed);
        {
            let mut cadence = self.cadence.lock().unwrap();
            cadence.last_tick = now;
            cadence.fraction = 0.;
        }
        self.error.set(0.);
        self.timestep.set(1. / sims as f32);
        crate::random::reseed(crate::random::clock_seed(now));
    }
    pub(crate) fn steps_needed(&self, tick: u32) -> i32 {
        let mut error = self.error.get();
        let Cadence {
            last_tick,
            fraction,
            ..
        } = &mut *self.cadence.lock().unwrap();
        let n = steps(
            tick,
            last_tick,
            fraction,
            &mut error,
            self.frequency(),
            self.scale.get(),
        );
        self.error.set(error);
        n
    }
    pub(crate) fn begin_frame(&self, tick: u32) -> i32 {
        let n = self.steps_needed(tick);
        self.updates.store(n, Relaxed);
        n
    }
    pub(crate) fn report_frame(&self) {
        // SAFETY: reads the monotonic process timer, with no borrowed buffers.
        let stamp = unsafe { ffi::get_precision_time() };
        frame_sample(&mut self.cadence.lock().unwrap().frames, stamp);
    }
    pub(crate) fn cancel_slow_motion(&self) {
        self.cadence.lock().unwrap().layers.clear();
        self.scale.set(self.target.get());
    }
    pub(crate) fn slow_motion(&self, target: f32, duration: f32, delay: f32) {
        let layer = if self.fixed_effects() {
            fixed_layer(target, duration, delay)
        } else {
            slow_layer(simulation_millis(wall_ticks()), target, duration, delay)
        };
        self.cadence.lock().unwrap().layers.push(layer);
    }
    pub(crate) fn has_slow_motion(&self) -> bool {
        !self.cadence.lock().unwrap().layers.is_empty()
    }
}

// SAFETY: both host functions take and return plain numbers. Never call
// either host while holding the cadence lock (callbacks can read clocks).
fn wall_ticks() -> u32 {
    unsafe { ffi::sdl_ts_get_ticks() }
}
fn simulation_millis(real: u32) -> u32 {
    unsafe { ffi::lich_sim_millis(real) }
}

/// A checkpoint contains simulation state only. No wall time, interpolation
/// phase, frame history, VM pointer or collection storage is serialized.
#[derive(Clone, Debug, PartialEq)]
pub struct ClockState {
    pub target: f32,
    pub scale: f32,
    pub timestep: f32,
    pub time: f32,
    pub frequency: i32,
    pub layers: Vec<Layer>,
}
impl Timer {
    fn snapshot(&self) -> ClockState {
        ClockState {
            target: self.target.get(),
            scale: self.scale.get(),
            timestep: self.timestep.get(),
            time: self.time.get(),
            frequency: self.frequency(),
            layers: self.cadence.lock().unwrap().layers.clone(),
        }
    }
    fn restore(&self, state: ClockState) {
        self.target.set(state.target);
        self.scale.set(state.scale);
        self.timestep.set(state.timestep);
        self.time.set(state.time);
        self.frequency.store(state.frequency, Relaxed);
        self.cadence.lock().unwrap().layers = state.layers;
    }
}
impl ClockState {
    pub fn capture() -> Self {
        GAME.snapshot()
    }
    pub fn apply(self) {
        GAME.restore(self)
    }
}

/// Script UI time is a stable float reference. Override it for a fixed
/// step (including rollback) without advancing the live presentation clock.
pub(crate) struct TickPhase {
    ui_time: Option<f32>,
    error: f32,
    wall_time: f32,
    wall_ticks: u32,
    updates: i32,
}
impl TickPhase {
    pub(crate) fn enter(script_tick: Option<u64>, local: bool) -> Self {
        crate::timeline::watch::enter(script_tick);
        let phase = Self {
            ui_time: script_tick.map(|_| UI.time.get()),
            error: GAME.error.get(),
            wall_time: GAME.wall_time.get(),
            wall_ticks: GAME.wall_ticks(),
            updates: GAME.updates(),
        };
        if let Some(seconds) = crate::timeline::watch::seconds() {
            UI.time.set(seconds);
        }
        GAME.error.set(0.);
        if local {
            let ticks = simulation_millis(phase.wall_ticks);
            GAME.wall_ticks.store(ticks, Relaxed);
            GAME.wall_time.set(ticks as f32 * 0.001_f32);
        }
        GAME.updates.store(1, Relaxed);
        phase
    }
}
impl Drop for TickPhase {
    fn drop(&mut self) {
        crate::timeline::watch::leave();
        if let Some(time) = self.ui_time {
            UI.time.set(time);
        }
        GAME.error.set(self.error);
        GAME.wall_time.set(self.wall_time);
        GAME.wall_ticks.store(self.wall_ticks, Relaxed);
        GAME.updates.store(self.updates, Relaxed);
    }
}

/// Override interpolation for one spectator draw, never the next UI update.
pub(crate) struct DrawPhase(f32);
impl DrawPhase {
    pub(crate) fn enter(phase: Option<f32>) -> Option<Self> {
        phase.map(|phase| {
            let old = GAME.error.get();
            GAME.error.set(phase.clamp(0., 1.));
            Self(old)
        })
    }
}
impl Drop for DrawPhase {
    fn drop(&mut self) {
        GAME.error.set(self.0);
    }
}
