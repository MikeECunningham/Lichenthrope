// SPDX-License-Identifier: Apache-2.0
//! Native surface creation. Graphics resources drop before the native window.
//! No window handle escapes the desktop owner.
use ash::vk;
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, GlProfile, PossiblyCurrentContext, Version},
    display::{GetGlDisplay, GlDisplay},
    prelude::*,
    surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
#[cfg(not(windows))]
use glutin_winit::DisplayBuilder;
use glutin_winit::GlWindow;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::{
    ffi::{CStr, c_void},
    num::NonZeroU32,
};
use winit::{
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

pub struct Gl {
    ctx: PossiblyCurrentContext,
    surface: Surface<WindowSurface>,
    display: glutin::display::Display,
}

#[cfg(any(windows, test))]
fn wgl_failure(code: i64) -> Option<&'static str> {
    // WGL_ARB_create_context codes can arrive as a sign-extended Windows
    // status. FormatMessageW doesn't know these driver errors.
    match code as u32 {
        0x2095 | 0xc007_2095 => Some("The driver rejected OpenGL 4.6 (WGL 0x2095)"),
        0x2096 | 0xc007_2096 => Some("The driver rejected the OpenGL core profile (WGL 0x2096)"),
        _ => None,
    }
}

#[test]
fn signed_wgl_error_identifies_the_version_request() {
    assert_eq!(wgl_failure(-1073274731), wgl_failure(0x2095));
    assert!(wgl_failure(-1073274731).unwrap().contains("4.6"));
    assert_eq!(wgl_failure(0), None);
}

impl Gl {
    pub fn new(
        el: &ActiveEventLoop,
        attrs: WindowAttributes,
        debug: bool,
    ) -> Result<(Window, Self), Box<dyn std::error::Error>> {
        // Alpha belongs to our offscreen passes. An ARGB window visual lets
        // the desktop compositor apply the GUI's alpha a second time.
        // GLX treats the requested alpha size as a minimum, so also rank
        // formats by their actual visual when picking the config.
        let template = ConfigTemplateBuilder::new()
            .with_alpha_size(0)
            .with_transparency(false)
            .with_depth_size(24);
        let rank = |c: &glutin::config::Config| {
            (
                !c.supports_transparency().unwrap_or(c.alpha_size() != 0),
                c.num_samples() == 0,
                c.srgb_capable(),
                c.hardware_accelerated(),
                c.alpha_size() == 0,
            )
        };
        #[cfg(windows)]
        let (window, config) = {
            use glutin::display::{Display, DisplayApiPreference};
            // DisplayBuilder's picker must return a Config, even if the driver
            // offered none. Report failure cleanly and let this window be dropped.
            let window = el.create_window(attrs)?;
            let raw = window.window_handle()?.as_raw();
            let preference = DisplayApiPreference::WglThenEgl(Some(raw));
            let template = template.compatible_with_native_window(raw).build();
            // SAFETY: window and event loop own the native handles for the
            // entire selection and outlive all uses of the returned context.
            let display = unsafe { Display::new(el.display_handle()?.as_raw(), preference)? };
            let config = unsafe { display.find_configs(template)? }
                .max_by_key(rank)
                .ok_or("The display offered no OpenGL pixel formats")?;
            (window, config)
        };
        #[cfg(not(windows))]
        let (window, config) = DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(el, template, |configs| {
                configs
                    .max_by_key(rank)
                    .expect("display has no OpenGL pixel formats")
            })?;
        #[cfg(not(windows))]
        let window = window.ok_or("no window")?;
        let display = config.display();
        let context_attrs = ContextAttributesBuilder::new()
            .with_debug(debug)
            .with_profile(GlProfile::Core)
            .with_context_api(ContextApi::OpenGl(Some(Version::new(4, 6))))
            .build(Some(window.window_handle()?.as_raw()));
        let surface_attrs = window.build_surface_attributes(
            SurfaceAttributesBuilder::new().with_srgb(Some(config.srgb_capable())),
        )?;
        // SAFETY: same display and live window supplied to the config, context
        // and surface constructors. Desktop keeps the window alive until drop.
        let ctx = unsafe { display.create_context(&config, &context_attrs) }.map_err(|error| {
            #[cfg(windows)]
            if let Some(reason) = error.raw_code().and_then(wgl_failure) {
                return reason.to_owned();
            }
            format!("Could not create an OpenGL 4.6 core context ({error})")
        })?;
        let surface = unsafe { display.create_window_surface(&config, &surface_attrs)? };
        let ctx = ctx.make_current(&surface)?;
        Ok((
            window,
            Self {
                ctx,
                surface,
                display,
            },
        ))
    }
    pub fn address(&self, name: &CStr) -> *const c_void {
        self.display.get_proc_address(name)
    }
    pub fn interval(&self, interval: i32) -> bool {
        if interval < 0 {
            return false;
        }
        self.surface
            .set_swap_interval(
                &self.ctx,
                NonZeroU32::new(interval as u32).map_or(SwapInterval::DontWait, SwapInterval::Wait),
            )
            .is_ok()
    }
    pub fn resize(&self, size: [i32; 2]) {
        if size[0] > 0 && size[1] > 0 {
            self.surface.resize(
                &self.ctx,
                NonZeroU32::new(size[0] as u32).unwrap(),
                NonZeroU32::new(size[1] as u32).unwrap(),
            );
        }
    }
    pub fn swap(&self) -> glutin::error::Result<()> {
        let result = self.surface.swap_buffers(&self.ctx);
        #[cfg(windows)]
        if result.is_err() {
            // Restore the WGL drawable on this thread and retry just once.
            // Never discard a live scene's buffers by creating a new context.
            self.ctx.make_current(&self.surface)?;
            return self.surface.swap_buffers(&self.ctx);
        }
        result
    }
}
pub fn extensions(window: &Window) -> Option<&'static [*const std::ffi::c_char]> {
    ash_window::enumerate_required_extensions(window.display_handle().ok()?.as_raw()).ok()
}
/// # Safety
/// The graphics backend owns a live instance, created with the extensions
/// returned above. It must destroy the surface before its instance and window.
pub unsafe fn surface(
    window: &Window,
    entry: &ash::Entry,
    instance: &ash::Instance,
) -> Result<vk::SurfaceKHR, Box<dyn std::error::Error>> {
    let display = window.display_handle()?;
    let handle = window.window_handle()?;
    Ok(unsafe {
        ash_window::create_surface(entry, instance, display.as_raw(), handle.as_raw(), None)?
    })
}
