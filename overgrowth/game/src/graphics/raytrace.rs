//! Ray lighting for a Bevy render view. The device-wide attachments live on
//! the graphics thread. Motion history and scene extraction belong to the view.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
#[path = "bindings/raytrace.rs"]
mod ffi;
use super::vulkan::{
    vk_nrd,
    vk_rt::{self, LightingPass},
};
use crate::graphics::transform::{M, V, dot, multiply, row};
use crate::internal::config::lookup::{boolean, float, integer};
use crate::{Ptr, Storage, c_text, view};
use std::cell::RefCell;

macro_rules! report {
    ($($arg:tt)*)=>{{
        crate::logging::Line::new(4,b"__",b"raytrace.rs",line!() as i32)
            .bytes(format!($($arg)*).as_bytes()).newline();
    }}
}
mod lights;
mod probes;
pub use probes::ProbeBake;
mod scene;
mod targets;
use targets::Targets;
thread_local! {static TARGETS:RefCell<Targets>=RefCell::default()}

#[derive(Default)]
pub(crate) struct View {
    source: i32,
    prev: Option<History>,
    frame: u32,
    level: Option<Vec<u8>>,
    scene: scene::Scene,
    lights: lights::Lights,
    probes: probes::Probes,
    last_log: Option<f32>,
}

#[derive(Clone, Copy, Default)]
struct History {
    pos: V,
    view: M,
    projection_view: M,
    unjittered: M,
    nrd_proj: M,
    presented: u64,
    generation: u64,
    nrd: bool,
    indirect: bool,
    gi: bool,
}
impl History {
    fn follows(&self, next: &Self) -> bool {
        self.generation == next.generation
            && next.presented == self.presented.wrapping_add(1)
            && distance(next.pos, self.pos) < 3.
            && dot(row(&next.view, 2), row(&self.view, 2)) >= 0.5
    }
}
impl View {
    pub(crate) fn select(&mut self, source: i32) {
        if self.source != source {
            self.prev = None;
            self.source = source;
        }
    }
    pub(crate) unsafe fn prepare_grid(&mut self, scene: Ptr) -> Option<ProbeBake> {
        unsafe {
            if scene.is_null()
                || !ffi::use_vulkan()
                || !boolean("rt_gi")
                || !ffi::vk_rt_gi_supported()
            {
                self.probes.disable();
                return None;
            }
            self.level((&*scene.add(SCENE_GRAPH_LEVEL_PATH).cast::<crate::AssetPath>()).resolved());
            self.probes.request(scene)
        }
    }
    fn level(&mut self, name: &[u8]) {
        if self.level.as_deref() != Some(name) {
            self.level = Some(name.to_vec());
            self.scene.reset();
            self.probes = probes::Probes::default();
            self.prev = None;
        }
    }
}

fn offset(a: V, b: V) -> V {
    std::array::from_fn(|k| a[k] - b[k])
}
fn distance(a: V, b: V) -> f32 {
    let d = offset(a, b);
    dot(d, d).sqrt()
}
fn unit(v: V) -> V {
    let len = dot(v, v).sqrt();
    if len == 0. {
        [0.; 3]
    } else {
        v.map(|k| k / len)
    }
}
fn inverse(m: &M) -> M {
    let mut out = [0f32; 16];
    // The matrix adapter accepts two distinct column-major matrices.
    unsafe {
        ffi::invert(
            (&raw mut out).cast(),
            std::ptr::from_ref(m).cast_mut().cast(),
        );
    }
    out
}
unsafe fn pointers<'a>(p: Ptr) -> &'a [Ptr] {
    unsafe { view::elements::<8>(p).read_slice() }
}
pub(crate) fn invalidate() {
    TARGETS.with_borrow_mut(|t| t.generation = t.generation.wrapping_add(1))
}
pub(crate) unsafe fn raytrace_release_targets() {
    TARGETS.with_borrow_mut(|t| unsafe { t.release() })
}
pub(crate) unsafe fn raytrace_wanted() -> bool {
    unsafe {
        ffi::use_vulkan()
            && (boolean("rt_shadows")
                || boolean("rt_ao")
                || boolean("rt_light_shadows")
                || boolean("rt_reflections")
                || boolean("rt_gi"))
            && ffi::vk_rt_available()
    }
}
pub(crate) unsafe fn raytrace_grass_in_prepass() -> bool {
    unsafe { boolean("rt_grass") && raytrace_wanted() }
}
pub(crate) unsafe fn raytrace_grass_range() -> f32 {
    unsafe { float("rt_grass_range").max(0.) }
}

unsafe fn options(camera: Ptr, scene: Ptr, frame: u32) -> LightingPass<'static> {
    unsafe {
        let denoise = boolean("rt_denoise");
        let nrd = denoise && boolean("rt_nrd") && ffi::vk_rt_nrd_available();
        let mut sun_rays = if boolean("rt_shadows") {
            integer("rt_shadow_rays").clamp(1, 64)
        } else {
            0
        };
        if nrd {
            sun_rays = sun_rays.min(1)
        }
        let graphics = ffi::graphics_instance();
        let depth = if graphics
            .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
            .cast::<bool>()
            .read()
        {
            GRAPHICS_MULTISAMPLE_DEPTH_TEX
        } else {
            GRAPHICS_SCREEN_DEPTH_TEX
        };
        LightingPass {
            denoise,
            nrd,
            sun_rays,
            frame,
            gi_rr: ffi::temporal_ray_reconstruction(),
            depth: ffi::textures_return_texture_2(ffi::textures_instance(), graphics.add(depth)),
            camera: ffi::camera_get_pos(camera).0,
            near_plane: ffi::camera_get_near_plane(camera).cast::<f32>().read(),
            sun: unit(
                scene
                    .add(SCENE_GRAPH_PRIMARY_LIGHT + SCENE_LIGHT_POS)
                    .cast::<V>()
                    .read(),
            ),
            cone: float("rt_sun_size").clamp(0., 10.) * 0.5 * std::f32::consts::PI / 180.,
            ao_rays: if boolean("rt_ao") {
                integer("rt_ao_rays").clamp(1, 64)
            } else {
                0
            },
            ao_range: float("rt_ao_range").clamp(0.05, 20.),
            time: ffi::timer_get_render_time(ffi::global_game_timer()),
            bias: float("rt_shadow_bias").max(0.),
            light_rays: if boolean("rt_light_shadows") {
                integer("rt_light_rays").clamp(1, 16)
            } else {
                0
            },
            light_size: float("rt_light_size").clamp(0., 2.),
            light_clearance: float("rt_light_clearance").clamp(0., 2.5),
            light_cull: !ffi::config_has_key(ffi::global_config(), c_text(c"rt_light_cull"))
                || boolean("rt_light_cull"),
            ..LightingPass::default()
        }
    }
}
unsafe fn indirect<'a>(
    probes: &'a mut probes::Probes,
    scene: Ptr,
    pass: &mut LightingPass<'a>,
    sky: Ptr,
) {
    unsafe {
        pass.sky = ffi::textures_return_texture_2(ffi::textures_instance(), sky);
        pass.gi_debug = integer("rt_gi_debug").clamp(0, 5) as u32;
        let sun = scene.add(SCENE_GRAPH_PRIMARY_LIGHT);
        let intensity = sun.add(SCENE_LIGHT_INTENSITY).cast::<f32>().read();
        pass.sun_color = sun
            .add(SCENE_LIGHT_COLOR)
            .cast::<V>()
            .read()
            .map(|v| v * intensity);
        pass.gi_voxel = float("rt_gi_voxel").clamp(0.05, 4.);
        pass.gi_emission = float("rt_gi_emission").clamp(0., 100.);
        pass.gi_sky_lod = float("rt_gi_sky_lod").clamp(0., 8.);
        pass.gi_sky_scale = float("rt_gi_sky").clamp(0., 10.);
        pass.gi_lights = float("rt_gi_lights").clamp(0., 1.);
        pass.gi_strength = float("rt_gi_strength").clamp(0., 8.);
        pass.gi_bounce = float("rt_gi_bounce").clamp(0., 8.);
        pass.gi_raster_ambient = float("rt_gi_raster_ambient").clamp(0., 1.);
        probes.update(scene);
        pass.probe_grid = &probes.data;
        pass.probe_grid_version = probes.version;
        pass.ambient_contrib = (1.5 - intensity * 0.5).max(0.);
    }
}

fn project(
    p: &mut LightingPass<'_>,
    prior: Option<History>,
    view: M,
    proj: M,
    unjittered: M,
    presented: u64,
    generation: u64,
) -> History {
    let projection_view = multiply(&proj, &view);
    let mut nrd_proj = multiply(&unjittered, &inverse(&view));
    for j in (1..16).step_by(4) {
        nrd_proj[j] = -nrd_proj[j]
    }
    let next = History {
        pos: p.camera,
        view,
        projection_view,
        unjittered,
        nrd_proj,
        presented,
        generation,
        ..History::default()
    };
    let prev = prior.filter(|h| h.follows(&next));
    p.has_history = prev.is_some();
    p.inv_view_proj = inverse(&projection_view);
    if let Some(last) = prev {
        p.reprojection = multiply(&last.projection_view, &p.inv_view_proj)
    }
    p.pixel_angle = 2. / (proj[5].max(1e-6) * p.height as f32);
    if p.nrd {
        let old = prev.filter(|h| h.nrd);
        p.nrd_reset = old.is_none();
        let old = old.unwrap_or(next);
        p.view_proj = unjittered;
        p.prev_view_proj = old.unjittered;
        p.nrd_view = view;
        p.nrd_proj = nrd_proj;
        p.nrd_view_prev = old.view;
        p.nrd_proj_prev = old.nrd_proj;
    }
    p.gi_cache_reset = prior.is_none_or(|h| !h.gi || h.generation != generation);
    p.gi_history = prev.is_some_and(|h| h.indirect);
    next
}

pub(crate) unsafe fn raytrace_trace_lighting(
    state: &mut View,
    scene: Ptr,
    camera: Ptr,
    projection: Ptr,
    view: Ptr,
    width: i32,
    height: i32,
) {
    unsafe {
        if width <= 0 || height <= 0 || !raytrace_wanted() {
            raytrace_release_targets();
            state.prev = None;
            return;
        }
        state.level((&*scene.add(SCENE_GRAPH_LEVEL_PATH).cast::<crate::AssetPath>()).resolved());
        let mut p = options(camera, scene, state.frame);
        state.frame = state.frame.wrapping_add(1);
        let gi = boolean("rt_gi") && ffi::vk_rt_gi_supported();
        let builtin = !p.nrd && !p.gi_rr;
        let generation = TARGETS.with_borrow_mut(|t| {
            t.prepare(
                &mut p,
                [width, height],
                gi,
                state.prev.is_some_and(|h| h.nrd),
                integer("rt_nrd_percent"),
            );
            t.generation
        });
        let _zone = crate::graphics::frame_timers::gpu_zone(c"RT lighting");
        state.scene.gather(scene, camera, p.camera, p.time);
        let now = ffi::timer_get_wall_time(ffi::global_game_timer());
        if state.last_log.is_none_or(|last| now - last > 30.) {
            state.last_log = Some(now);
            let [x, y, z] = p.camera;
            let [u, v, w] = ffi::camera_get_facing(camera).cast::<V>().read();
            report!("Ray tracing: camera at {x}, {y}, {z} looking {u}, {v}, {w}");
        }
        let view = view.cast::<M>().read();
        let proj = projection.cast::<M>().read();
        let unjittered = if ffi::temporal_in_scene() {
            ffi::temporal_view_proj()
        } else {
            multiply(&proj, &view)
        };
        let mut next = project(
            &mut p,
            state.prev,
            view,
            proj,
            unjittered,
            ffi::vk_backend_frames_presented(),
            generation,
        );
        let sky = scene.add(SCENE_GRAPH_SKY).cast::<Ptr>().read();
        if gi && !sky.is_null() {
            let texture = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            let tex = texture.create(|dst| {
                ffi::sky_get_specular_cube_map_texture(dst, sky);
            });
            if ffi::texture_ref_valid(tex) {
                TARGETS.with_borrow_mut(|t| t.indirect(&mut p, builtin));
                indirect(&mut state.probes, scene, &mut p, tex);
            }
        }
        if p.light_rays > 0 || p.gi {
            state.lights.gather(
                scene,
                &state.scene.emitters,
                &next.projection_view,
                p.camera,
            );
            p.lights = &state.lights.packed;
        }
        state.prev = if vk_rt::vk_rt_trace_lighting(&p) {
            next.nrd = ffi::vk_rt_last_nrd_dispatch_count() > 0;
            next.gi = TARGETS.with_borrow_mut(|t| {
                t.publish(&p, builtin);
                t.gi_ready
            });
            next.indirect = next.gi && builtin && p.denoise;
            Some(next)
        } else {
            None
        };
    }
}
pub(crate) fn raytrace_lighting_size() -> view::WindowSize {
    TARGETS.with_borrow(|t| view::WindowSize(t.size))
}
pub(crate) fn raytrace_mask_ready() -> bool {
    TARGETS.with_borrow(|t| t.ready)
}
pub(crate) fn raytrace_gi_ready() -> bool {
    TARGETS.with_borrow(|t| t.gi_ready)
}
pub(crate) unsafe fn raytrace_reflections_ready() -> bool {
    unsafe {
        raytrace_mask_ready()
            && boolean("rt_reflections")
            && ffi::vk_rt_draws_can_trace()
            && vk_rt::draw_scene().is_some()
    }
}
pub(crate) unsafe fn raytrace_end_scene() {
    TARGETS.with_borrow_mut(|t| unsafe { t.unpin() });
    ffi::vk_rt_end_scene();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::transform::identity;
    #[test]
    fn history_requires_one_continuous_view_and_successful_presentations() {
        let first = History {
            view: identity(),
            generation: 5,
            presented: 10,
            ..History::default()
        };
        let mut next = History {
            presented: 11,
            ..first
        };
        assert!(first.follows(&next));
        for p in [9, 10, 12] {
            assert!(!first.follows(&History {
                presented: p,
                ..next
            }))
        }
        assert!(!first.follows(&History {
            generation: 6,
            ..next
        }));
        assert!(!first.follows(&History {
            pos: [3., 0., 0.],
            ..next
        }));
        next.view[10] = -1.;
        assert!(!first.follows(&next));
        let mut v = View::default();
        v.level(b"a");
        v.prev = Some(first);
        v.select(0);
        v.level(b"a");
        assert!(v.prev.is_some());
        v.select(1);
        assert!(v.prev.is_none());
        v.prev = Some(first);
        v.level(b"b");
        assert!(v.prev.is_none());
    }
}

// Scene record offsets. CPU projection, ray history and GPU inputs are typed.
const ENV_OBJECT_TEXTURE_REF: usize = 808;
const ENV_OBJECT_PLANT_COMPONENT: usize = 656;
const ENV_OBJECT_SPHERE_RADIUS: usize = 688;
const ENV_OBJECT_ATTACHED: usize = 1080;
const ENV_OBJECT_SPHERE_CENTER: usize = 692;
const MODEL_VERTICES: usize = 8;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES: usize = 13192;
const OBJECT_ENABLED: usize = 45;
const OBJECT_TRANSPARENT: usize = 226;
const ENV_OBJECT_OFR: usize = 664;
const OBJECT_FILE_DOUBLE_SIDED: usize = 737;
const ENV_OBJECT_NORMAL_TEXTURE_REF: usize = 832;
const ENV_OBJECT_MODEL_ID: usize = 1072;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const TERRAIN_OBJECT_TERRAIN: usize = 664;
const TERRAIN_COLOR_TEXTURE_REF: usize = 224;
const TERRAIN_DETAIL_OBJECT_SURFACES: usize = 136;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const RIGGED_OBJECT_NETWORK_PROXY: usize = 2328;
const RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES: usize = 2304;
const RIGGED_OBJECT_DISPLAY_BONE_MATRICES: usize = 2392;
const RIGGED_OBJECT_LOD_LEVEL: usize = 6560;
const RIGGED_OBJECT_MODEL_ID: usize = 1044;
const RIGGED_OBJECT_TEXTURE_REF: usize = 976;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION: usize = 584;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_TO_PROCESS: usize = 144;
const SCENE_GRAPH_DECAL_OBJECTS: usize = 13312;
const DECAL_OBJECT_DECAL_FILE_REF: usize = 704;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS: usize = 1160;
const GRAPHICS_MULTISAMPLE_DEPTH_TEX: usize = 1284;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_GRAPH_SKY: usize = 48;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const TERRAIN_TYPE: u32 = 11u32;
const ITEM_OBJECT: u32 = 32u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
