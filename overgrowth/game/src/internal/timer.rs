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

use crate::{Ptr, view::vector::Ops};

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
struct Layer {
    end: u32,
    start: u32,
    scale: f32,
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
fn fixed_effects(timer: Ptr) -> bool {
    timer == (&raw mut GAME).cast() && crate::timeline::active()
}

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
    );
    use super::*;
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

/// Both clocks are shared by the renderer, script callbacks, and the tick
/// driver. Keep the Timer layout for those consumers. No pointers or
/// renderer frame timings enter the command history.
#[repr(C)]
struct Timer {
    target: f32,
    scale: f32,
    timestep: f32,
    error: f32,
    game_time: f32,
    wall_time: f32,
    wall_ticks: u32,
    updates_since_last_frame: i32,
    frequency: i32,
    frame_count: u64,
    frozen: bool,
    frozen_render_time: f32,
    last_tick: u32,
    substep_millis: f64,
    frame: [u64; N],
    layers: [*mut Layer; 3],
}

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<Timer>() == 336 && align_of::<Timer>() == 8);
    assert!(offset_of!(Timer, wall_ticks) == 24);
    assert!(offset_of!(Timer, frame_count) == 40);
    assert!(offset_of!(Timer, frozen) == 48);
    assert!(offset_of!(Timer, substep_millis) == 64);
    assert!(offset_of!(Timer, frame) == 72);
    assert!(offset_of!(Timer, layers) == 312);
    assert!(size_of::<Layer>() == 12);
};

const LAYERS: Ops = Ops::plain(size_of::<Layer>());

impl Timer {
    const NEW: Self = Self {
        target: 1.0,
        scale: 1.0,
        timestep: 0.,
        error: 0.,
        game_time: 0.,
        wall_time: 0.,
        wall_ticks: 0,
        updates_since_last_frame: 0,
        frequency: 30,
        frame_count: 0,
        frozen: false,
        frozen_render_time: 0.,
        last_tick: 0,
        substep_millis: 0.,
        frame: [0; N],
        layers: [std::ptr::null_mut(); 3],
    };

    fn storage(&mut self) -> Ptr {
        (&raw mut self.layers).cast()
    }

    unsafe fn advance(&mut self, now: Option<u32>) {
        unsafe {
            let storage = self.storage();
            let layers = crate::view::elements::<12>(storage).write_slice();
            if now.is_none() {
                elapse(layers, self.timestep, self.scale);
            }
            let count = timer_tick(
                now.unwrap_or_default(),
                &mut self.frame_count,
                &mut self.game_time,
                self.timestep,
                &mut self.scale,
                self.target,
                layers,
            );
            LAYERS.resize(storage, count as u64);
        }
    }
}

#[unsafe(export_name = "game_timer")]
static mut GAME: Timer = Timer::NEW;
#[unsafe(export_name = "ui_timer")]
static mut UI: Timer = Timer::NEW;

pub(crate) unsafe extern "C" fn global_game_timer() -> Ptr {
    (&raw mut GAME).cast()
}
pub(crate) unsafe extern "C" fn global_ui_timer() -> Ptr {
    (&raw mut UI).cast()
}

pub(crate) unsafe fn game_time() -> f32 {
    unsafe { GAME.game_time }
}

// Only the two static timers lack a caller-owned destructor. Register
// cleanup before the first layer allocation, once for the process.
fn cleanup_at_exit() {
    unsafe extern "C" fn cleanup(_: Ptr) {
        unsafe {
            LAYERS.free((&raw mut GAME.layers).cast());
            LAYERS.free((&raw mut UI.layers).cast());
        }
    }
    unsafe extern "C" {
        fn __cxa_atexit(callback: unsafe extern "C" fn(Ptr), data: Ptr, dso: Ptr) -> i32;
    }
    static REGISTER: std::sync::Once = std::sync::Once::new();
    REGISTER.call_once(|| unsafe {
        assert_eq!(__cxa_atexit(cleanup, crate::NULL, crate::NULL), 0);
    });
}

pub(crate) unsafe extern "C" fn timer_update_wall_time(this: Ptr) {
    unsafe {
        let now = ffi::sdl_ts_get_ticks();
        let timer = &mut *this.cast::<Timer>();
        timer.wall_ticks = now;
        timer.wall_time = now as f32 / 1000.;
    }
}

pub(crate) unsafe extern "C" fn timer_update(this: Ptr) {
    unsafe {
        let now = (!fixed_effects(this)).then(|| ffi::lich_sim_millis(ffi::sdl_ts_get_ticks()));
        (*this.cast::<Timer>()).advance(now);
    }
}

pub(crate) unsafe extern "C" fn timer_get_interp_weight(this: Ptr) -> f32 {
    unsafe { (*this.cast::<Timer>()).error }
}

// This guard borrows only the presentation phase for one draw. The raw
// timer stays owned by the engine so neither callbacks nor the next UI
// update inherit a spectator's playback rate.
pub(crate) struct DrawPhase(Ptr, f32);
impl DrawPhase {
    pub(crate) unsafe fn enter(timer: Ptr, phase: Option<f32>) -> Option<Self> {
        phase.map(|phase| unsafe {
            let old = std::mem::replace(&mut (*timer.cast::<Timer>()).error, phase.clamp(0., 1.));
            Self(timer, old)
        })
    }
}
impl Drop for DrawPhase {
    fn drop(&mut self) {
        unsafe {
            (*self.0.cast::<Timer>()).error = self.1;
        }
    }
}

pub(crate) unsafe extern "C" fn timer_get_interp_weight_x(
    this: Ptr,
    num: i32,
    progress: i32,
) -> f32 {
    unsafe { interp((*this.cast::<Timer>()).error, num, progress) }
}

pub(crate) unsafe extern "C" fn timer_get_render_time(this: Ptr) -> f32 {
    unsafe {
        let timer = &*this.cast::<Timer>();
        render_time(
            timer.game_time,
            timer.error,
            timer.timestep,
            timer.frozen,
            timer.frozen_render_time,
        )
    }
}

pub(crate) unsafe extern "C" fn timer_set_step_frequency(this: Ptr, sims: i32) {
    unsafe {
        let now = ffi::sdl_ts_get_ticks();
        let timer = &mut *this.cast::<Timer>();
        timer.frequency = sims;
        timer.last_tick = now;
        timer.substep_millis = 0.;
        timer.error = 0.;
        timer.timestep = 1. / sims as f32;
        crate::random::reseed(crate::random::clock_seed(now));
    }
}

pub(crate) unsafe extern "C" fn timer_get_steps_needed(this: Ptr, tick: u32) -> i32 {
    unsafe {
        let timer = &mut *this.cast::<Timer>();
        steps(
            tick,
            &mut timer.last_tick,
            &mut timer.substep_millis,
            &mut timer.error,
            timer.frequency,
            timer.scale,
        )
    }
}

pub(crate) unsafe extern "C" fn timer_report_frame_for_fps_count(this: Ptr) {
    unsafe {
        let stamp = ffi::get_precision_time();
        frame_sample(&mut (*this.cast::<Timer>()).frame, stamp);
    }
}

pub(crate) unsafe extern "C" fn timer_get_wall_time(this: Ptr) -> f32 {
    unsafe { (*this.cast::<Timer>()).wall_time }
}

pub(crate) unsafe extern "C" fn timer_get_wall_ticks(this: Ptr) -> u32 {
    unsafe { (*this.cast::<Timer>()).wall_ticks }
}

pub(crate) unsafe extern "C" fn timer_cancel_timed_slow_motion(this: Ptr) {
    unsafe {
        let timer = &mut *this.cast::<Timer>();
        LAYERS.clear(timer.storage());
        timer.scale = timer.target;
    }
}

pub(crate) unsafe extern "C" fn timer_add_timed_slow_motion_layer(
    this: Ptr,
    target: f32,
    duration: f32,
    delay: f32,
) {
    unsafe {
        cleanup_at_exit();
        let mut layer = if fixed_effects(this) {
            fixed_layer(target, duration, delay)
        } else {
            slow_layer(
                ffi::lich_sim_millis(ffi::sdl_ts_get_ticks()),
                target,
                duration,
                delay,
            )
        };
        LAYERS.push_move((*this.cast::<Timer>()).storage(), (&raw mut layer).cast());
    }
}

pub(crate) unsafe extern "C" fn has_timed_slow_motion(this: Ptr) -> bool {
    unsafe {
        let timer = this.cast::<Timer>();
        let layers = &raw const (*timer).layers;
        (*layers)[0] != (*layers)[1]
    }
}
