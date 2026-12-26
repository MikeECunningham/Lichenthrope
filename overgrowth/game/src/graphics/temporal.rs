//! Temporal resolution for a Bevy view. Only the executing render pass may
//! access the active view. Shader calls never retain a reference to ECS memory.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
#[path = "bindings/temporal.rs"]
mod ffi;
mod passes;
mod state;
use super::{attachment::Texture, drivers::api as gl, frame_timers::gpu_zone};
use crate::internal::config::lookup::{boolean, float, integer};
use crate::{Ptr, wall};
use state::{DLSS, FSR, History};
use std::cell::RefCell;

#[derive(Default)]
pub struct ViewTemporal {
    camera: History,
    last: wall::Time,
    source: Option<i32>,
    epoch: u64,
}
#[derive(Default)]
struct Targets {
    size: [i32; 2],
    display: [i32; 2],
    history: [Texture; 2],
    motion: Texture,
    output: Texture,
    opaque: Texture,
    reactive: Texture,
}

#[derive(Default)]
struct Screen {
    view: ViewTemporal,
    textures: Targets,
    epoch: u64,
    attached: bool,
}
thread_local! {static SCREEN:RefCell<Screen>=RefCell::default()}
pub(crate) struct Active<'a>(&'a mut ViewTemporal);
impl ViewTemporal {
    pub(crate) fn attach(&mut self, source: i32, count: u32) -> Active<'_> {
        SCREEN.with_borrow_mut(|s| {
            assert!(!s.attached, "nested temporal views");
            // One device history pair is shared by consecutive single-view
            // frames. An intervening viewport or reset invalidates it.
            if self.source != Some(source) || self.epoch != s.epoch || count != 1 {
                state::reset(&mut self.camera);
                self.camera.pending = false;
                self.source = (count == 1).then_some(source);
            }
            s.epoch = s.epoch.wrapping_add(1);
            self.epoch = s.epoch;
            std::mem::swap(&mut s.view, self);
            s.attached = true;
        });
        Active(self)
    }
}
impl Drop for Active<'_> {
    fn drop(&mut self) {
        SCREEN.with_borrow_mut(|s| {
            std::mem::swap(&mut s.view, self.0);
            s.attached = false;
        });
    }
}
impl Targets {
    unsafe fn clear(&mut self) {
        unsafe {
            for t in &mut self.history {
                t.clear()
            }
            self.motion.clear();
            self.output.clear();
            self.opaque.clear();
            self.reactive.clear();
        }
    }
    unsafe fn prepare(&mut self, size: [i32; 2], display: [i32; 2], setup: &state::Setup) {
        unsafe {
            if setup.resize {
                self.size = size;
                for t in &mut self.history {
                    t.clear()
                }
                self.motion.clear();
                self.opaque.clear();
                self.reactive.clear();
                self.history[0].raster(size, gl::RGBA16F, c"TAA::History 0");
                self.history[1].raster(size, gl::RGBA16F, c"TAA::History 1");
                self.motion.raster(size, gl::RG16F, c"TAA::Motion");
            }
            if setup.release_output || self.display != display {
                self.display = display;
                self.output.clear()
            }
        }
    }
}
pub(crate) unsafe fn shutdown() {
    SCREEN.with_borrow_mut(|s| unsafe {
        s.textures.clear();
        *s = Screen::default()
    });
}
pub(crate) fn temporal_reset() {
    SCREEN.with_borrow_mut(|s| {
        s.epoch = s.epoch.wrapping_add(1);
        state::reset(&mut s.view.camera);
    });
    super::raytrace::invalidate();
}
pub(crate) unsafe fn temporal_mode() -> i32 {
    unsafe { ffi::graphics_config_temporal_aa(ffi::graphics_instance().add(GRAPHICS_CONFIG)) }
}
pub(crate) unsafe fn temporal_enabled() -> bool {
    unsafe {
        temporal_mode() != 0
            && ffi::graphics_features_hdr_enable(ffi::graphics_features(ffi::graphics_instance()))
    }
}
pub(crate) unsafe fn temporal_ray_reconstruction_wanted() -> bool {
    unsafe {
        ffi::use_vulkan()
            && temporal_enabled()
            && state::resolver(temporal_mode()) == DLSS
            && boolean("rt_rr")
            && ffi::raytrace_wanted()
            && ffi::vk_ngx_rr_available()
    }
}
pub(crate) unsafe fn temporal_ray_reconstruction() -> bool {
    unsafe {
        temporal_in_scene()
            && ffi::graphics_instance()
                .add(GRAPHICS_RR_GUIDES)
                .cast::<bool>()
                .read()
            && temporal_ray_reconstruction_wanted()
    }
}
pub(crate) unsafe fn temporal_render_scale() -> f32 {
    unsafe {
        if !temporal_enabled() {
            return 1.;
        }
        let mode = temporal_mode();
        let supported = match state::resolver(mode) {
            DLSS => ffi::vk_ngx_dlss_available(),
            FSR => ffi::use_vulkan() && ffi::vk_ffx_available(),
            _ => false,
        };
        if supported {
            state::scale(mode, float("dlss_render_scale"))
        } else {
            1.
        }
    }
}

pub(crate) unsafe fn temporal_begin_scene(
    camera: Ptr,
    width: i32,
    height: i32,
    out_width: i32,
    out_height: i32,
    hold_view: bool,
) -> bool {
    unsafe {
        let enabled = temporal_enabled()
            && ffi::texture_ref_valid(ffi::graphics_instance().add(GRAPHICS_SCREEN_MV_TEX));
        let bias = if enabled {
            float("upscaler_lod_bias")
        } else {
            0.
        };
        let mut setup = state::Setup::default();
        if !SCREEN.with_borrow_mut(|s| {
            let dims = [width, height, out_width, out_height];
            if !state::prepare(
                &mut s.view.camera,
                enabled,
                s.textures.motion.valid() && s.textures.size == [width, height],
                &dims,
                bias,
                hold_view,
                &mut setup,
            ) {
                return false;
            }
            s.textures
                .prepare([width, height], [out_width, out_height], &setup);
            true
        }) {
            return false;
        }
        let [x, y] = setup.clip_jitter;
        ffi::camera_set_jitter(camera, x, y);
        ffi::textures_set_scene_lod_bias(ffi::textures_instance(), setup.lod_bias);
        let mut view = [0f32; 16];
        let mut proj = [0f32; 16];
        ffi::camera_get_view_matrix((&raw mut view).cast(), camera);
        ffi::camera_get_unjittered_proj_matrix((&raw mut proj).cast(), camera);
        let near = ffi::camera_get_near_plane(camera).cast::<f32>().read();
        let now = wall::now();
        SCREEN.with_borrow_mut(|s| {
            let ms = (now - std::mem::replace(&mut s.view.last, now)).ms_f32();
            state::begin(&mut s.view.camera, &view, &proj, near, ms)
        });
        true
    }
}
pub(crate) unsafe fn temporal_end_scene(camera: Ptr) {
    unsafe {
        ffi::camera_set_jitter(camera, 0., 0.);
        if SCREEN.with_borrow_mut(|s| state::end(&mut s.view.camera)) {
            ffi::textures_set_scene_lod_bias(ffi::textures_instance(), 0.);
        }
    }
}

pub(crate) fn temporal_in_scene() -> bool {
    SCREEN.with_borrow(|s| s.view.camera.in_scene)
}
pub(crate) fn temporal_frame() -> u64 {
    SCREEN.with_borrow(|s| s.view.camera.frame)
}
pub(crate) fn temporal_view_proj() -> [f32; 16] {
    SCREEN.with_borrow(|s| s.view.camera.view_proj)
}
pub(crate) unsafe fn bind_matrices(shaders: Ptr) {
    SCREEN.with_borrow(|s| unsafe {
        passes::matrix(shaders, c"taa_view_proj", &s.view.camera.view_proj);
        passes::matrix(
            shaders,
            c"taa_prev_view_proj",
            &s.view.camera.prev_view_proj,
        );
    })
}
pub(crate) unsafe fn temporal_opaque_drawn() {
    unsafe {
        if !temporal_in_scene()
            || state::resolver(temporal_mode()) != FSR
            || !ffi::use_vulkan()
            || !ffi::vk_ffx_available()
            || integer("fsr_reactive") < 0
        {
            return;
        }
        SCREEN.with_borrow_mut(|s| {
            let h = &mut s.view.camera;
            let ts = &mut s.textures;
            let size = [h.width, h.height];
            ts.opaque.raster(size, gl::RGBA16F, c"FSR::Opaque Color");
            ts.reactive.raster(size, gl::R16F, c"FSR::Reactive");
            let _zone = gpu_zone(c"FSR opaque copy");
            let g = ffi::graphics_instance();
            ffi::graphics_push_render_target(g);
            passes::blit(
                g,
                g.add(GRAPHICS_SCREEN_COLOR_TEX),
                size,
                ts.opaque.handle(),
                size,
                false,
            );
            ffi::graphics_pop_render_target(g);
            h.opaque_drawn = true;
        });
    }
}
pub(crate) unsafe fn temporal_motion_suffix(out: Ptr, global_suffix: Ptr) -> Ptr {
    unsafe {
        let mut suffix = smallvec::SmallVec::<[u8; 128]>::from_slice(b"#TEMPORAL_MV ");
        let mut rest = if global_suffix.is_null() {
            &[][..]
        } else {
            std::ffi::CStr::from_ptr(global_suffix.cast()).to_bytes()
        };
        let flag = b"#NO_VELOCITY_BUF";
        while let Some(i) = rest.windows(flag.len()).position(|w| w == flag) {
            suffix.extend_from_slice(&rest[..i]);
            rest = &rest[i + flag.len()..];
        }
        suffix.extend_from_slice(rest);
        crate::text::from_bytes(out, suffix.as_mut_ptr(), suffix.len() as u64);
        out
    }
}

pub(crate) unsafe fn temporal_resolve(vertices: Ptr, indices: Ptr) -> bool {
    SCREEN.with_borrow_mut(|s| unsafe {
        let h = &mut s.view.camera;
        if !h.pending {
            return false;
        }
        let mut plan = state::Resolve::default();
        let mode = temporal_mode();
        let resolve = match state::resolver(mode) {
            DLSS => ffi::vk_ngx_dlss_available(),
            FSR => ffi::use_vulkan() && ffi::vk_ffx_available(),
            _ => false,
        };
        if !state::take(h, mode, resolve, &mut plan) {
            return false;
        }
        let _zone = gpu_zone(c"Temporal AA");
        let post = passes::resolve(vertices, indices, h, &mut s.textures, &plan);
        state::commit(h, &post);
        true
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_history_cannot_survive_a_seek_a_camera_change_or_an_intervening_view() {
        let mut primary = ViewTemporal::default();
        let set = |view: &mut ViewTemporal, source: i32| {
            let _active = view.attach(source, 1);
            SCREEN.with_borrow_mut(|s| std::mem::replace(&mut s.view.camera.history_valid, true))
        };
        assert!(!set(&mut primary, 0));
        assert!(set(&mut primary, 0));
        temporal_reset();
        assert!(!set(&mut primary, 0));
        assert!(!set(&mut primary, 1));
        assert!(set(&mut primary, 1));
        assert!(!set(&mut ViewTemporal::default(), 0));
        assert!(!set(&mut primary, 1));
        assert!(set(&mut primary, 1));
        {
            let _active = primary.attach(1, 2);
            SCREEN.with_borrow_mut(|s| s.view.camera.history_valid = true);
        }
        assert!(!set(&mut primary, 1));
    }
}

// Graphics fields.
const GRAPHICS_CONFIG: usize = 100;
const GRAPHICS_RR_GUIDES: usize = 1436;
const GRAPHICS_SCREEN_MV_TEX: usize = 1416;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const GRAPHICS_SCREEN_RR_ALBEDO_TEX: usize = 1424;
const GRAPHICS_SCREEN_RR_SPECULAR_TEX: usize = 1428;
const GRAPHICS_SCREEN_RR_NORMAL_TEX: usize = 1432;
const GRAPHICS_RENDER_DIMS: usize = 1756;
