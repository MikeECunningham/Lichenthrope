//! Render-thread instrumentation from Overdone. Portions copyright 2022
//! Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
mod samples;
use crate::{Ptr, globals, job, json::jsoncpp::Value};
pub use samples::FrameMetrics;
use samples::{Device, Sampler, Snapshot};
use std::{
    cell::{Cell, RefCell},
    ffi::CStr,
    marker::PhantomData,
    rc::Rc,
    time::Instant,
};

thread_local! {
    // Only the renderer installs a sampler. Simulation workers can traverse
    // an instrumented function without ever borrowing the graphics context.
    static TIMER: RefCell<Option<Sampler>> = const { RefCell::new(None) };
    static TOKEN: Cell<u64> = const { Cell::new(0) };
    static PENDING: Cell<Option<FrameMetrics>> = const { Cell::new(None) };
    static CPU: Cell<bool> = const { Cell::new(false) };
    static DEBUG: Cell<bool> = const { Cell::new(false) };
}

/// The Bevy host consumes one copy per completed window. The overlay and
/// remote test bridge still see the last complete sample.
pub fn take_frame_metrics() -> Option<FrameMetrics> {
    PENDING.take()
}

// Only constructed inside a render-thread TIMER borrow, between creation
// of the graphics context and its destruction. Every query belongs to this
// context. Driver calls do not retain a borrowed label.
struct Driver;
use super::graphics as api;
impl Device for Driver {
    fn query(&mut self) -> u32 {
        const TIMESTAMP: u32 = 1;
        unsafe { api::graphics_create_query(crate::services::graphics_instance(), TIMESTAMP) }
    }
    fn delete(&mut self, query: u32) {
        unsafe { api::graphics_delete_query(crate::services::graphics_instance(), query) }
    }
    fn write(&mut self, query: u32) {
        unsafe { api::graphics_write_timestamp(crate::services::graphics_instance(), query) }
    }
    fn available(&mut self, query: u32) -> bool {
        unsafe { api::graphics_query_available(crate::services::graphics_instance(), query) }
    }
    fn result(&mut self, query: u32) -> u64 {
        unsafe { api::graphics_query_result(crate::services::graphics_instance(), query) }
    }
    fn push(&mut self, label: &[u8]) {
        let mut name = name_buffer(label);
        unsafe {
            api::graphics_push_debug_group(crate::services::graphics_instance(), name.as_mut_ptr())
        }
    }
    fn pop(&mut self) {
        unsafe { api::graphics_pop_debug_group(crate::services::graphics_instance()) }
    }
}

fn queries_available() -> bool {
    if globals::explicit_renderer() {
        super::vulkan::vk_backend::vk_backend_timestamp_valid_bits() > 0
    } else {
        globals::global_gl_version_3_3() || globals::global_gl_arb_timer_query()
    }
}

pub(crate) fn init(groups: bool, cpu: bool, enabled: bool) {
    let debug = groups && (globals::explicit_renderer() || globals::global_gl_khr_debug());
    DEBUG.set(debug);
    TIMER.with_borrow_mut(|slot| {
        let sampler = slot.get_or_insert_with(Sampler::default);
        sampler.debug = debug;
    });
    set_cpu_zones(cpu);
    set_enabled(enabled);
}

/// Called before either the GL context or the Vulkan device is released.
pub(crate) fn dispose() {
    if let Some(sampler) = TIMER.take() {
        sampler.release(&mut Driver);
    }
    DEBUG.set(false);
    CPU.set(false);
    PENDING.take();
    job::set_measuring(false);
}

fn set_enabled(mut on: bool) {
    if on && !queries_available() {
        crate::logging::Line::new(8, b"__", b"frame_timers.cpp", 273)
            .bytes(b"Frame timers require GPU timestamp queries")
            .newline();
        on = false;
    }
    TIMER.with_borrow_mut(|slot| {
        if let Some(sampler) = slot {
            if on != sampler.enabled {
                PENDING.take();
            }
            sampler.configure(&mut Driver, on);
            job::set_measuring(on);
        }
    });
}

fn set_cpu_zones(on: bool) {
    CPU.set(on);
}

pub(crate) fn begin_frame() {
    if !job::measuring() && !DEBUG.get() {
        return;
    }
    let log = TIMER.with_borrow_mut(|slot| {
        let state = slot.as_mut()?;
        if !state.frame(&mut Driver, Instant::now(), job::busy_ms) {
            return None;
        }
        PENDING.set(Some(state.latest.metrics));
        state.log_count += 1;
        if state.log_count < 10 {
            return None;
        }
        state.log_count = 0;
        Some(Rc::clone(&state.latest))
    });
    if let Some(snap) = log {
        use std::fmt::Write;
        let m = snap.metrics;
        let mut line = format!(
            "Frame timers: frame {:.3} ms (max {:.3})",
            m.frame_ms, m.frame_ms_max
        );
        for zone in &snap.zones {
            if zone.depth <= 3 && zone.gpu_ms + zone.cpu_ms >= 0.05 {
                let _ = write!(
                    line,
                    " | {} gpu {:.3} cpu {:.3}",
                    zone.leaf(),
                    zone.gpu_ms,
                    zone.cpu_ms
                );
            }
        }
        crate::logging::Line::new(4, b"__", b"frame_timers.cpp", 253)
            .bytes(line.as_bytes())
            .newline();
    }
}

fn last() -> Rc<Snapshot> {
    TIMER.with_borrow(|timer| {
        timer
            .as_ref()
            .map(|t| Rc::clone(&t.latest))
            .unwrap_or_default()
    })
}

pub(crate) fn report(request: &Value, output: &mut Value) {
    if request.lookup(b"enable").is_some() {
        set_enabled(request.field_bool(b"enable"));
    }
    if request.lookup(b"cpu_zones").is_some() {
        set_cpu_zones(request.field_bool(b"cpu_zones"));
    }
    let snapshot = last();
    let metrics = snapshot.metrics;
    *output.member(b"on") = Value::boolean(job::measuring());
    *output.member(b"window_s") = Value::real(metrics.window_s);
    *output.member(b"frames") = Value::integer(metrics.frames as i32);
    *output.member(b"frame_ms") = Value::real(metrics.frame_ms);
    *output.member(b"frame_ms_max") = Value::real(metrics.frame_ms_max);
    *output.member(b"frame_ms_p99") = Value::real(metrics.frame_ms_p99);
    *output.member(b"worker_busy_ms") = Value::real(metrics.worker_busy_ms);
    *output.member(b"workers") = Value::integer(job::workers());
    *output.member(b"job_violations") = Value::integer(job::violations());
    if request.field_bool(b"frame_list") {
        let mut list = Value::array();
        for &ms in &snapshot.frame_list {
            list.push(Value::real(f64::from(ms)));
        }
        *output.member(b"frame_list") = list;
    }
    let mut zones = Value::array();
    for zone in &snapshot.zones {
        let mut row = Value::object();
        *row.member(b"path") = Value::string(&zone.path);
        *row.member(b"depth") = Value::integer(zone.depth as i32);
        *row.member(b"gpu_ms") = Value::real(zone.gpu_ms);
        *row.member(b"cpu_ms") = Value::real(zone.cpu_ms);
        *row.member(b"calls") = Value::real(zone.calls);
        *row.member(b"cpu_only") = Value::boolean(zone.cpu_only);
        zones.push(row);
    }
    *output.member(b"zones") = zones;
}

pub(crate) fn draw_overlay() {
    let snapshot = last();
    let m = snapshot.metrics;
    crate::gui::controls::with(|ui| {
        ui.next.size = Some((lichenthrope_interface::vec2(560., 420.), 4));
        if ui.begin("Frame timers", None, 0) {
            ui.label(
                &format!(
                    "Frame {:.2} ms (max {:.2}), {} frames timed in {:.1} s",
                    m.frame_ms, m.frame_ms_max, m.frames, m.window_s
                ),
                None,
                false,
            );
            ui.separator();
            ui.legacy_columns(4, true);
            for label in ["Zone", "GPU ms", "CPU ms", "Calls"] {
                ui.label(label, None, false);
                ui.next_cell(None);
            }
            for row in &snapshot.zones {
                ui.label(
                    &format!(
                        "{:indent$}{}",
                        "",
                        row.leaf(),
                        indent = (row.depth * 2).min(2048)
                    ),
                    None,
                    false,
                );
                ui.next_cell(None);
                for value in [
                    format!("{:.3}", row.gpu_ms),
                    format!("{:.3}", row.cpu_ms),
                    format!("{:.1}", row.calls),
                ] {
                    ui.label(&value, None, false);
                    ui.next_cell(None);
                }
            }
            ui.legacy_columns(1, true);
        }
        ui.end();
    });
}

/// Neither a CPU scope nor a timestamp pair may leave its opening thread.
#[must_use]
pub(crate) struct Zone(u64, PhantomData<*const ()>);
pub(crate) type GpuZone = Zone;

impl Zone {
    const OFF: Self = Self(0, PhantomData);

    fn begin(gpu: bool, label: &[u8], literal: Option<usize>) -> Self {
        TIMER.with(|timer| {
            // A graphics driver can call back while itself being timed.
            // Never open another span through that same live borrow.
            let Ok(mut state) = timer.try_borrow_mut() else {
                return Self::OFF;
            };
            let Some(state) = state.as_mut() else {
                return Self::OFF;
            };
            let token = TOKEN.get().wrapping_add(1).max(1);
            TOKEN.set(token);
            state.begin(&mut Driver, token, gpu, label, literal);
            Self(token, PhantomData)
        })
    }
}
impl Drop for Zone {
    fn drop(&mut self) {
        if self.0 != 0 {
            let _ = TIMER.try_with(|timer| {
                if let Ok(mut timer) = timer.try_borrow_mut()
                    && let Some(state) = timer.as_mut()
                {
                    state.end(&mut Driver, self.0);
                }
            });
        }
    }
}

#[inline]
fn cpu_capture() -> bool {
    job::measuring() && CPU.get()
}
#[inline]
fn gpu_capture() -> bool {
    job::measuring() || DEBUG.get()
}

#[inline]
pub(crate) fn zone(name: &'static CStr) -> Zone {
    if !cpu_capture() {
        return Zone::OFF;
    }
    Zone::begin(false, name.to_bytes(), Some(name.as_ptr().addr()))
}

#[inline]
pub(crate) fn gpu_zone(name: &'static CStr) -> GpuZone {
    if !gpu_capture() {
        return Zone::OFF;
    }
    Zone::begin(true, name.to_bytes(), Some(name.as_ptr().addr()))
}

pub(crate) fn gpu_frame(frame: i32) -> GpuZone {
    // Frame numbers always collapse into a single token.
    gpu_zone(if frame < 0 {
        c"Draw frame -#"
    } else {
        c"Draw frame #"
    })
}

/// Dynamic asset names may be non-UTF-8. Reserve the final byte for NUL.
fn name_buffer(raw: &[u8]) -> [u8; 192] {
    let mut out = [0u8; 192];
    let n = raw.len().min(191);
    out[..n].copy_from_slice(&raw[..n]);
    out
}

fn draw_label(kind: &[u8], id: i32) -> [u8; 192] {
    use std::io::Write;
    let mut name = name_buffer(kind);
    let _ = write!(&mut name[kind.len().min(191)..191], " {id} draw");
    name
}

/// The caller supplies a live, NUL-terminated SDK path or object kind.
pub(crate) unsafe fn label_zone(label: Ptr) -> Zone {
    if !cpu_capture() {
        return Zone::OFF;
    }
    let name = unsafe { CStr::from_ptr(label.cast()) }.to_bytes();
    Zone::begin(false, &name[..name.len().min(191)], None)
}
pub(crate) unsafe fn draw_zone(object: impl FnOnce() -> (Ptr, i32)) -> Zone {
    if !cpu_capture() {
        return Zone::OFF;
    }
    let (kind, id) = object();
    let kind = unsafe { CStr::from_ptr(kind.cast()) }.to_bytes();
    Zone::begin(false, &draw_label(kind, id), None)
}
pub(crate) unsafe fn gpu_draw(kind: Ptr, id: i32) -> GpuZone {
    if !gpu_capture() {
        return Zone::OFF;
    }
    let kind = unsafe { CStr::from_ptr(kind.cast()) }.to_bytes();
    Zone::begin(true, &draw_label(kind, id), None)
}
