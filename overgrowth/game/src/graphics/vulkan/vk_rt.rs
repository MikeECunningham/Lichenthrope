//! Ray query scene for one Vulkan device. Model and animation data are
//! borrowed only while extracting the scene. Device work, descriptors and
//! acceleration structures are all owned by the render thread.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
macro_rules! report {
    ($level:expr,$($arg:tt)*)=>{{
        crate::logging::Line::new($level,b"__",b"vk_rt.rs",line!() as i32)
            .bytes(format!($($arg)*).as_bytes()).newline();
    }}
}
mod acceleration;
mod descriptors;
mod device;
mod dynamic;
mod gi;
mod lighting;
mod model;
mod pipelines;
mod scene;

use super::{vk_backend as backend, vk_compile, vk_gl, vk_mem_alloc as mem, vk_nrd};
use crate::Ptr;
use ash::vk;
use model::Model;
pub(crate) use scene::DrawScene;
use std::cell::RefCell;
const FRAMES: usize = 4;

#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Surface {
    pub texture: u32,
    pub alpha_tested: bool,
    pub scroll: f32,
    pub double_sided: bool,
    pub emitter: bool,
    pub emission: f32,
    pub waterfall: bool,
    pub grass: bool,
    pub tint: [f32; 3],
    pub tint_mask: u32,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            texture: 0,
            alpha_tested: false,
            scroll: 0.,
            double_sided: false,
            emitter: false,
            emission: 0.,
            waterfall: false,
            grass: false,
            tint: [1.; 3],
            tint_mask: 0,
        }
    }
}
pub(crate) struct PlantPose {
    pub transform: [f32; 16],
    pub scale: [f32; 3],
    pub rotation: [f32; 4],
    pub translation: [f32; 3],
    pub time: f32,
    pub shake: f32,
    pub scroll: f32,
    pub waterfall: bool,
}

#[derive(Default)]
pub(crate) struct LightingPass<'a> {
    pub depth: u32,
    pub raw: u32,
    pub raw_prev: u32,
    pub history_prev: u32,
    pub history: u32,
    pub mask: u32,
    pub extra: u32,
    pub width: u32,
    pub height: u32,
    pub inv_view_proj: [f32; 16],
    pub reprojection: [f32; 16],
    pub has_history: bool,
    pub denoise: bool,
    pub camera: [f32; 3],
    pub near_plane: f32,
    pub pixel_angle: f32,
    pub sun: [f32; 3],
    pub cone: f32,
    pub sun_rays: i32,
    pub ao_rays: i32,
    pub ao_range: f32,
    pub frame: u32,
    pub bias: f32,
    pub time: f32,
    pub lights: &'a [[f32; 8]],
    pub light_rays: i32,
    pub light_size: f32,
    pub light_clearance: f32,
    pub nrd: bool,
    pub nrd_reset: bool,
    pub gi: bool,
    pub gi_raw: u32,
    pub gi_dir: u32,
    pub gi_sh0: u32,
    pub gi_sh1: u32,
    pub sky: u32,
    pub gi_rr: bool,
    pub gi_sh0_prev: u32,
    pub gi_sh1_prev: u32,
    pub gi_history: bool,
    pub gi_debug: u32,
    pub sun_color: [f32; 3],
    pub gi_cache_reset: bool,
    pub gi_voxel: f32,
    pub gi_emission: f32,
    pub gi_sky_lod: f32,
    pub gi_sky_scale: f32,
    pub gi_strength: f32,
    pub gi_bounce: f32,
    pub gi_raster_ambient: f32,
    pub probe_grid: &'a [u32],
    pub probe_grid_version: u64,
    pub ambient_contrib: f32,
    pub light_cull: bool,
    pub gi_lights: f32,
    pub view_proj: [f32; 16],
    pub prev_view_proj: [f32; 16],
    pub nrd_view: [f32; 16],
    pub nrd_proj: [f32; 16],
    pub nrd_view_prev: [f32; 16],
    pub nrd_proj_prev: [f32; 16],
}
struct Trace {
    ctx: device::Context,
    passes: pipelines::Programs,
    scene: scene::Scene,
    frames: [scene::Frame; FRAMES],
    next: usize,
    drawn: Option<(usize, DrawScene)>,
    gi: Option<Option<gi::Gi>>,
    gi_drawn: bool,
    dispatches: u32,
}
impl Trace {
    fn open() -> Option<Self> {
        let ctx = device::Context::open()?;
        let Some(passes) = pipelines::Programs::new(&ctx) else {
            report!(16, "Ray tracing: unable to load lighting pipelines");
            return None;
        };
        let scene = scene::Scene::new(&ctx);
        report!(
            4,
            "Ray tracing: ray queries on (BLAS scratch alignment {})",
            ctx.align
        );
        Some(Self {
            ctx,
            passes,
            scene,
            frames: Default::default(),
            next: 0,
            drawn: None,
            gi: None,
            gi_drawn: false,
            dispatches: 0,
        })
    }
}
#[derive(Default)]
struct State {
    tried: bool,
    active: Option<Box<Trace>>,
}
thread_local! {
    static STATE:RefCell<State>=const{RefCell::new(State{tried:false,active:None})};
}
unsafe extern "C" fn shutdown() {
    drop(STATE.take());
}
fn with<R: Default>(visit: impl FnOnce(&mut Trace) -> R) -> R {
    STATE.with_borrow_mut(|s| s.active.as_deref_mut().map(visit).unwrap_or_default())
}
pub(crate) fn vk_rt_available() -> bool {
    STATE.with_borrow_mut(|s| {
        if !s.tried && backend::ready() {
            s.tried = true;
            backend::hooks::register(backend::hooks::Owner::Tracing, shutdown, None);
            s.active = Trace::open().map(Box::new);
        }
        s.active.is_some()
    })
}
pub(crate) fn vk_rt_nrd_available() -> bool {
    vk_rt_available() && vk_nrd::vk_nrd_available()
}
pub(crate) fn vk_rt_last_nrd_dispatch_count() -> u32 {
    with(|s| s.dispatches)
}
pub(crate) fn vk_rt_scene_instances() -> i32 {
    with(|s| s.scene.len())
}
pub(crate) fn vk_rt_gi_supported() -> bool {
    vk_rt_available() && with(|s| gi::Gi::supported(&s.ctx))
}
pub(crate) fn vk_rt_gi_traced() -> bool {
    with(|s| s.gi_drawn)
}
pub(crate) fn vk_rt_draws_can_trace() -> bool {
    vk_rt_available() && with(|s| s.ctx.fetch)
}
pub(crate) fn vk_rt_textures_layout() -> Option<vk::DescriptorSetLayout> {
    vk_rt_available().then(|| with(|s| s.passes.texture_layout))
}
pub(crate) fn vk_rt_end_scene() {
    with(|s| s.drawn = None)
}
pub(crate) fn draw_scene() -> Option<DrawScene> {
    with(|s| {
        let (i, scene) = s.drawn?;
        let frame = &mut s.frames[i];
        frame.serial = frame.serial.max(backend::vk_backend_recording_serial());
        Some(scene)
    })
}

/// One extraction scope per view. The model registry stays frozen until
/// the closure returns. Nothing in the device state borrows the scene.
pub(crate) struct Extract<'a>(&'a mut Trace);

pub(crate) fn extract(visit: impl FnOnce(&mut Extract<'_>)) {
    with(|s| {
        s.drawn = None;
        s.scene.begin();
        visit(&mut Extract(s))
    })
}
impl Extract<'_> {
    pub unsafe fn mesh(&mut self, model: Ptr, transform: &[f32; 16], surface: Surface) {
        unsafe { self.instances(model, std::slice::from_ref(transform), surface, false) }
    }
    pub unsafe fn instances(
        &mut self,
        model: Ptr,
        transforms: &[[f32; 16]],
        surface: Surface,
        detail: bool,
    ) {
        if transforms.is_empty() {
            return;
        }
        let s = &mut self.0;
        if s.scene.repeat(model as usize, surface, transforms, detail) {
            return;
        }
        if let Some(m) = unsafe { Model::borrow(model, None) } {
            s.scene
                .meshes(&s.ctx, &s.passes, &m, surface, transforms, detail);
        }
    }
    pub unsafe fn plant(
        &mut self,
        owner: Ptr,
        model: Ptr,
        pose: &PlantPose,
        surface: Surface,
        deform: bool,
    ) {
        let s = &mut self.0;
        if let Some(m) = unsafe { Model::borrow(model, None) } {
            s.scene
                .plant(&s.ctx, &s.passes, owner as usize, &m, surface, pose, deform);
        }
    }
    pub unsafe fn actor(
        &mut self,
        owner: Ptr,
        model: Ptr,
        pose: &[[f32; 3]],
        bones: &[[f32; 16]],
        texture: u32,
    ) {
        if bones.is_empty() {
            return;
        }
        let s = &mut self.0;
        if let Some(m) = unsafe { Model::borrow(model, Some(pose)) } {
            s.scene
                .actor(&s.ctx, &s.passes, owner as usize, &m, bones, texture);
        }
    }
}
pub(crate) fn vk_rt_trace_lighting(input: &LightingPass<'_>) -> bool {
    with(|s| s.light(input).is_some())
}
