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
use glutin_winit::{DisplayBuilder, GlWindow};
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
        let (window, config) = DisplayBuilder::new()
            .with_window_attributes(Some(attrs))
            .build(el, template, |configs| {
                configs
                    .max_by_key(|c| {
                        (
                            !c.supports_transparency().unwrap_or(c.alpha_size() != 0),
                            c.num_samples() == 0,
                            c.srgb_capable(),
                            c.hardware_accelerated(),
                            c.alpha_size() == 0,
                        )
                    })
                    .expect("display has no OpenGL pixel formats")
            })?;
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
        let ctx = unsafe { display.create_context(&config, &context_attrs)? };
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
        self.surface.swap_buffers(&self.ctx)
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
