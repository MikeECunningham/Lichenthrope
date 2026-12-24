//! Vulkan backend. Only queues and command pools are tied to the window
//! thread. Pipeline workers have read-only access to the device and limits.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

macro_rules! report {
    ($level:expr,$($arg:tt)*)=>{{
        crate::logging::Line::new($level,b"__",b"vk_backend.rs",line!() as i32)
            .bytes(format!($($arg)*).as_bytes()).newline();
    }}
}
mod display;
pub(crate) mod hooks;
mod retirement;
mod startup;
mod stream;
mod validation;

use super::{vk_draw, vk_ffx, vk_gl, vk_mem_alloc, vk_ngx};
use crate::{NULL, Ptr, c_text, graphics::drivers, utility::desktop};
use ash::vk;
pub(super) use retirement::Release;
use startup::Gpu;
use std::{
    cell::RefCell,
    ffi::{CStr, CString},
    ptr,
    sync::{Arc, RwLock, atomic::Ordering},
};
use stream::Stream;

thread_local! {
    static STREAM:RefCell<Option<Stream>>=const{RefCell::new(None)};
}
// Updated only before workers start and after they join. On the rendering
// thread queries use the local owner, avoiding per-draw locks or Arc clones.
static WORKERS: RwLock<Option<Arc<Gpu>>> = RwLock::new(None);

fn gpu<R>(f: impl FnOnce(&Gpu) -> R) -> Option<R> {
    STREAM.with(|slot| {
        if let Ok(stream) = slot.try_borrow()
            && let Some(s) = stream.as_ref()
        {
            return Some(f(&s.gpu));
        }
        WORKERS.read().unwrap().as_deref().map(f)
    })
}
fn stream<R>(f: impl FnOnce(&mut Stream) -> R) -> R {
    STREAM.with_borrow_mut(|slot| f(slot.as_mut().expect("Vulkan graphics thread")))
}
pub(crate) fn ready() -> bool {
    STREAM.try_with(|s| s.borrow().is_some()).unwrap_or(false)
}

fn result<T>(r: Result<T, vk::Result>, operation: &str) -> T {
    r.unwrap_or_else(|error|{
        let msg=CString::new(format!("{operation} ({error})")).unwrap();
        report!(16,"Vulkan: {operation}: {error}");
        unsafe{
            if let Some(restore)=hooks::take_recovery(){restore();}
            crate::internal::printing::fatal_s(c_text(c"Error"),
               c_text(c"Vulkan: %s. The game will start with OpenGL next time (Settings, Graphics, Renderer chooses again)."),
               msg.as_ptr().cast_mut().cast());
        }
        std::process::abort()
    })
}

/// Run on the device thread while the allocator is still alive. Don't
/// borrow the queue over callbacks, which can retire dependent resources.
unsafe fn release_finished(gpu: &Gpu, done: u64) {
    let pool = allocator(gpu);
    let device = &gpu.device;
    retirement::collect(done, |owned| unsafe {
        match owned {
            Release::Image(image, alloc) => vk_mem_alloc::destroy_image(pool, image, alloc),
            Release::Buffer(buf, alloc) => vk_mem_alloc::destroy_buffer(pool, buf, alloc),
            Release::View(v) => device.destroy_image_view(v, None),
            Release::BufferView(v) => device.destroy_buffer_view(v, None),
            Release::Sampler(h) => device.destroy_sampler(h, None),
            Release::Pipeline(p) => device.destroy_pipeline(p, None),
            Release::Acceleration(h) => gpu
                .acceleration
                .as_ref()
                .expect("acceleration enabled")
                .destroy_acceleration_structure(h, None),
            Release::Group(f) => f(),
        }
    });
}

pub(super) unsafe fn retire(resource: Release) {
    retirement::enqueue(vk_backend_recording_serial(), resource);
}
pub(super) unsafe fn defer(release: impl FnOnce() + 'static) {
    retirement::defer(vk_backend_recording_serial(), release)
}

#[cfg(windows)]
extern "C" fn direct3d_log(data: *const u8, len: usize) {
    // SAFETY: the renderer borrows each message through this call.
    let msg = unsafe { std::slice::from_raw_parts(data, len) };
    let message = String::from_utf8_lossy(msg);
    if message.starts_with("Direct3D ") && message.contains(" on ") {
        report!(4, "{}", message);
    } else {
        report!(16, "Direct3D: {}", message);
    }
}

pub(crate) fn vk_backend_load_vulkan() -> bool {
    drivers::entry().is_some()
}

pub(crate) unsafe fn vk_backend_init(_window: Ptr, vsync: bool, validation: i32) -> bool {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if !super::vk_compile::available() {
            eprintln!("Direct3D requires the glslang shader compiler");
            return false;
        }
        let window = lichenthrope_platform::window::with(|w| w.hwnd());
        let Some(hwnd) = window else { return false };
        let path = crate::internal::filesystem::write_dir().to_string_lossy();
        let cache = std::path::PathBuf::from(path.as_ref()).join("Data/Direct3D");
        let renderer = crate::globals::renderer();
        // SAFETY: graphics shutdown precedes destruction of this winit window.
        return unsafe {
            super::dx::start(
                renderer as u32,
                hwnd,
                vsync,
                Some(cache),
                Some(direct3d_log),
                lichenthrope_platform::window::pump_pending,
            )
        };
    }
    if ready() {
        return true;
    }
    match unsafe { Gpu::open(validation) }.and_then(|gpu| Ok(Stream::new(gpu, vsync)?)) {
        Ok(queue) => {
            let device = queue.gpu.clone();
            *WORKERS.write().unwrap() = Some(device.clone());
            STREAM.set(Some(queue));
            for begin in hooks::begin() {
                unsafe { begin() };
            }
            report!(4, "Vulkan renderer on {}", device.description);
            if validation > 0 && std::env::var_os("LICH_VALIDATE_READBACK").is_some() {
                unsafe { vk_gl::readback::validate_device() };
            }
            true
        }
        Err(e) => {
            report!(16, "Vulkan didn't start: {e}. Using OpenGL");
            // No stream or worker device was published. Partial surfaces,
            // pools and swapchains are released by their respective owners.
            let _ = hooks::shutdown();
            false
        }
    }
}

pub(crate) unsafe fn vk_backend_shutdown() {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        for stop in hooks::shutdown() {
            unsafe { stop() };
        }
        super::dx::dx_shutdown();
        return;
    }
    if !ready() {
        return;
    }
    let device = stream(|s| s.gpu.clone());
    unsafe {
        let _ = device.device.device_wait_idle();
        vk_ffx::shutdown();
        vk_ngx::shutdown();
        // Includes joining any in-flight pipeline builders.
        for stop in hooks::shutdown() {
            stop();
        }
        release_finished(&device, u64::MAX);
    }
    WORKERS.write().unwrap().take();
    drop(STREAM.take());
}

pub(crate) fn vk_backend_ready() -> bool {
    ready() || WORKERS.read().unwrap().is_some()
}
pub(crate) unsafe fn vk_backend_get_drawable_size(window: Ptr, width: Ptr, height: Ptr) {
    unsafe { desktop::get_window_size(window, width, height) }
}
pub(crate) unsafe fn vk_backend_window_size(width: Ptr, height: Ptr) {
    if crate::globals::direct3d() || ready() {
        unsafe { desktop::get_window_size(NULL, width, height) }
    } else {
        unsafe {
            width.cast::<i32>().write(0);
            height.cast::<i32>().write(0);
        }
    }
}
pub(crate) fn vk_backend_set_vsync(vsync: bool) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_vsync(vsync.into());
    }
    if ready() {
        stream(|s| s.display.vsync = vsync);
    }
}

pub(super) unsafe fn present(frame: u32) {
    if !ready() {
        return;
    }
    vk_draw::end_pass();
    let target = result(
        stream(Stream::acquire),
        "could not acquire a swapchain image",
    );
    let (device, cmd) = stream(|s| (s.gpu.clone(), s.command()));
    if let Some(image) = target {
        unsafe {
            image.fill(&device, cmd, frame);
            vk_draw::end_pass();
        }
    }
    let done = result(stream(|s| s.present(target)), "the GPU stopped taking work");
    unsafe { release_finished(&device, done) };
    for begin in hooks::begin() {
        unsafe { begin() };
    }
}

fn allocator(gpu: &Gpu) -> Ptr {
    gpu.pool
        .as_deref()
        .map_or(NULL, |pool| ptr::from_ref(pool).cast_mut().cast())
}

// Narrow interface to renderer modules which still use untyped handles.
// Pointers refer to immutable fields in the published allocation. Workers
// must finish and release them before the device is destroyed.
pub(crate) fn vk_backend_frames_presented() -> u64 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_frames();
    }
    STREAM.with_borrow(|q| q.as_ref().map_or(0, |s| s.display.presented))
}
pub(super) fn physical_device() -> vk::PhysicalDevice {
    gpu(|g| g.physical).expect("active Vulkan device")
}
pub(super) fn push_descriptors() -> ash::khr::push_descriptor::Device {
    gpu(|g| g.push.clone()).expect("active Vulkan device")
}
pub(crate) fn vk_backend_allocator() -> Ptr {
    gpu(allocator).unwrap_or(NULL)
}
pub(super) fn uniform_limit() -> u64 {
    gpu(|g| g.properties.limits.max_uniform_buffer_range as u64).expect("active Vulkan device")
}
/// Borrow the same device and command buffer for the complete bind and
/// draw. The callback contains only driver commands, no engine calls.
pub(super) fn record_draw(
    f: impl FnOnce(&ash::Device, &ash::khr::push_descriptor::Device, vk::CommandBuffer, bool),
) {
    stream(|s| {
        let cmd = s.record();
        let g = &s.gpu;
        f(&g.device, &g.push, cmd, g.features.wide_lines != 0);
    })
}
pub(super) fn start_compute() -> vk::CommandBuffer {
    vk_draw::end_pass();
    stream(Stream::record)
}

pub(super) fn ray_device() -> Option<(
    ash::Device,
    ash::khr::acceleration_structure::Device,
    ash::khr::push_descriptor::Device,
    u64,
)> {
    gpu(|g| {
        Some((
            g.device.clone(),
            g.acceleration.clone()?,
            g.push.clone(),
            g.scratch_alignment(),
        ))
    })
    .flatten()
}

pub(super) fn commands() -> vk::CommandBuffer {
    stream(Stream::record)
}
pub(crate) fn vk_backend_max_push_descriptors() -> u32 {
    gpu(|g| g.max_push_descriptors).unwrap_or_default()
}
pub(crate) fn vk_backend_rt_position_fetch() -> bool {
    gpu(|g| g.position_fetch).unwrap_or_default()
}
pub(crate) fn vk_backend_fence_serial() -> u64 {
    stream(|s| s.fence())
}
pub(crate) fn vk_backend_recording_serial() -> u64 {
    stream(|s| s.recording())
}
pub(crate) fn vk_backend_completed_serial() -> u64 {
    stream(Stream::completed)
}

pub(crate) unsafe fn vk_backend_flush() {
    if ready() {
        vk_draw::end_pass();
        result(stream(Stream::flush), "could not flush the graphics queue");
    }
}

pub(crate) unsafe fn vk_backend_wait_serial(serial: u64, timeout_ns: u64) -> bool {
    if serial == 0 {
        return true;
    }
    if !ready() {
        return false;
    }
    if serial <= vk_backend_completed_serial() {
        return true;
    }
    if stream(|s| s.needs_flush(serial)) {
        unsafe {
            vk_backend_flush();
        }
    }
    stream(|s| s.wait(serial, timeout_ns))
}

pub(crate) fn vk_backend_validation_problems() -> i32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_errors() as i32;
    }
    validation::ERRORS.load(Ordering::Relaxed)
}
unsafe fn put(output: Ptr, data: &str) -> Ptr {
    unsafe {
        crate::text::from_bytes(output, data.as_ptr().cast_mut(), data.len() as u64);
    }
    output
}
pub(crate) unsafe fn vk_backend_device_description(output: Ptr) -> Ptr {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return unsafe {
            put(
                output,
                &format!(
                    "{} on {}",
                    crate::globals::renderer().name(),
                    super::dx::device_name()
                ),
            )
        };
    }
    gpu(|g| unsafe { put(output, &g.description) }).unwrap_or_else(|| unsafe { put(output, "") })
}
pub(crate) fn vk_backend_vendor_id() -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_vendor();
    }
    gpu(|g| g.properties.vendor_id).unwrap_or_default()
}
pub(crate) fn last_frame() -> stream::Diagnostics {
    STREAM.with_borrow(|q| q.as_ref().map(|s| s.last).unwrap_or_default())
}
pub(crate) fn vk_backend_timestamp_valid_bits() -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_timestamp_bits();
    }
    gpu(|g| g.timestamp_bits).unwrap_or_default()
}
pub(crate) fn vk_backend_depth_resolve_modes() -> u32 {
    gpu(|g| g.depth_resolve_modes)
        .unwrap_or(vk::ResolveModeFlags::SAMPLE_ZERO)
        .as_raw()
}

pub(crate) unsafe fn vk_backend_begin_label(name: Ptr) {
    if !name.is_null() && ready() {
        stream(|s| {
            if let Some(api) = &s.gpu.labels {
                let label = vk::DebugUtilsLabelEXT::default()
                    .label_name(unsafe { CStr::from_ptr(name.cast()) });
                unsafe {
                    api.cmd_begin_debug_utils_label(s.command(), &label);
                }
            }
        });
    }
}
pub(crate) fn vk_backend_end_label() {
    if ready() {
        stream(|s| {
            if let Some(api) = &s.gpu.labels {
                unsafe {
                    api.cmd_end_debug_utils_label(s.command());
                }
            }
        });
    }
}

pub(crate) fn vk_backend_device_local_memory_available() -> Option<u64> {
    gpu(|g| {
        g.budget
            .then(|| unsafe { vk_mem_alloc::budget(allocator(g)) }[0])
    })
    .flatten()
}
pub(crate) unsafe fn vk_backend_memory_description(output: Ptr) -> Ptr {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        let description = format!(
            "{} MiB in textures, {} MiB in buffers",
            super::dx::dx_stat(1) >> 20,
            super::dx::dx_stat(3) >> 20
        );
        return unsafe { put(output, &description) };
    }
    let desc = gpu(|g| {
        let [available, budget, allocated] = unsafe { vk_mem_alloc::budget(allocator(g)) };
        let status = if g.budget {
            format!(
                "{} MiB available of {} MiB device-local budget",
                available >> 20,
                budget >> 20
            )
        } else {
            "device-local budget unavailable".to_owned()
        };
        format!(
            "{status}, {} MiB reserved by the game allocator",
            allocated >> 20
        )
    })
    .unwrap_or_default();
    unsafe { put(output, &desc) }
}

pub(super) fn with_device<R>(
    f: impl FnOnce(&ash::Device, &vk::PhysicalDeviceProperties, &vk::PhysicalDeviceFeatures) -> R,
) -> R {
    gpu(|g| f(&g.device, &g.properties, &g.features)).expect("active Vulkan device")
}
pub(super) fn format_features(format: vk::Format) -> vk::FormatFeatureFlags {
    gpu(|g| g.format_features(format)).unwrap_or_default()
}

pub(super) fn pipeline_support() -> (ash::Device, vk::PhysicalDeviceProperties) {
    gpu(|g| (g.device.clone(), g.properties)).expect("live Vulkan device")
}

pub(super) fn query_support() -> (ash::Device, u32, f64, bool) {
    gpu(|g| {
        (
            g.device.clone(),
            g.timestamp_bits,
            g.properties.limits.timestamp_period as f64,
            g.features.occlusion_query_precise != 0,
        )
    })
    .expect("live Vulkan device")
}
