//! Opt-in DLSS and Ray Reconstruction. The C adapter only links in
//! developer builds that explicitly select a local NVIDIA SDK.
// SPDX-License-Identifier: Apache-2.0

use super::upscale::{Frame, RayGuides};
use ash::vk;
use std::ffi::CString;

#[cfg(lich_dlss)]
include!(concat!(env!("OUT_DIR"), "/ngx.rs"));
#[cfg(lich_dlss)]
use ngx::api;
#[cfg(lich_dlss)]
use std::ffi::CStr;
#[cfg(lich_dlss)]
pub const PROJECT: &CStr = c"481e7eb8-449f-48a9-90a6-d5162aa58f05";
#[cfg(lich_dlss)]
pub const ENGINE: &CStr = c"1.0";
#[cfg(all(windows, lich_dlss))]
use overdone_direct3d::driver;
#[cfg(lich_dlss)]
mod discovery;
#[cfg(lich_dlss)]
mod session;

pub(crate) unsafe fn vk_ngx_requested() -> bool {
    #[cfg(lich_dlss)]
    unsafe {
        use crate::internal::config::lookup;
        match lookup::integer("upscaler") {
            1 => true,
            2 => false,
            _ => (2..=6).contains(&lookup::integer("temporal_aa")),
        }
    }
    #[cfg(not(lich_dlss))]
    false
}

/// The caller keeps the owned extensions alive until it creates the instance
/// or the device. The loader never retains the borrowed names.
pub(super) unsafe fn extensions(
    _device: Option<(vk::Instance, vk::PhysicalDevice)>,
    _available: &[vk::ExtensionProperties],
) -> Vec<CString> {
    #[cfg(lich_dlss)]
    unsafe {
        discovery::extensions(_device, _available)
    }
    #[cfg(not(lich_dlss))]
    Vec::new()
}

pub(crate) unsafe fn vk_ngx_dlss_available() -> bool {
    #[cfg(lich_dlss)]
    unsafe {
        if crate::globals::use_vulkan() {
            return session::supported(false);
        }
        let direct = crate::globals::direct3d();
        if !direct && !crate::graphics::drivers::gl_current() {
            return false;
        }
        #[cfg(windows)]
        if direct && super::dx::dx_vendor() != 0x10de {
            return false;
        }
        use crate::internal::{config::lookup, filesystem};
        use lichenthrope_storage::OsStrExt;
        let path = std::ffi::OsStr::from_bytes(filesystem::write_dir().to_bytes());
        ngx::available(
            direct,
            std::path::Path::new(path),
            lookup::boolean("dlss_log"),
            |symbol| lichenthrope_platform::window::with(|w| w.proc(symbol).cast()),
        )
    }
    #[cfg(not(lich_dlss))]
    false
}
pub(crate) unsafe fn vk_ngx_rr_available() -> bool {
    #[cfg(lich_dlss)]
    unsafe {
        session::supported(true)
    }
    #[cfg(not(lich_dlss))]
    false
}

pub(crate) unsafe fn vk_ngx_evaluate_dlss(
    _f: &Frame,
    _quality: i32,
    _preset: i32,
    _rays: Option<&RayGuides>,
) -> bool {
    #[cfg(lich_dlss)]
    unsafe {
        if crate::globals::use_vulkan() {
            return session::evaluate(_f, _quality, _preset, _rays);
        }
        _rays.is_none()
            && ngx::draw(&ngx::Frame {
                images: [_f.color, _f.depth, _f.motion, _f.output],
                render: _f.render,
                display: _f.display,
                jitter: _f.jitter,
                motion_scale: _f.motion_scale,
                quality: _quality,
                preset: _preset.max(0) as u32,
                reset: u32::from(_f.reset),
                elapsed_ms: _f.elapsed_ms,
            })
    }
    #[cfg(not(lich_dlss))]
    false
}

pub(crate) fn shutdown_interop() {
    #[cfg(lich_dlss)]
    ngx::shutdown();
}

pub(super) fn shutdown() {
    #[cfg(lich_dlss)]
    session::shutdown()
}
