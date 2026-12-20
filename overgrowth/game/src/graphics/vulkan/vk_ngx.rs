//! Opt-in Linux DLSS and Ray Reconstruction. The C adapter only links in
//! developer builds that explicitly select a local NVIDIA SDK.
// SPDX-License-Identifier: Apache-2.0

use super::upscale::{Frame, RayGuides};
use ash::vk;
use std::ffi::CString;

#[cfg(lich_dlss)]
mod api;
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
        session::supported(false)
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
        session::evaluate(_f, _quality, _preset, _rays)
    }
    #[cfg(not(lich_dlss))]
    false
}

pub(super) fn shutdown() {
    #[cfg(lich_dlss)]
    session::shutdown()
}
