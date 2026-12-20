// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Per-view lighting. The scene selected here can also be borrowed by
//! forward material draws (reflections) until the end of this view.
use super::{
    LightingPass, Trace, backend,
    descriptors::{Binding, Image, Images},
    device::{BUILD, COMPUTE, Commands, SHADERS},
    gi::Gi,
    pipelines::Programs,
    scene::World,
    vk, vk_nrd,
};
use crate::graphics::frame_timers::gpu_zone;
use vk::{AccessFlags2 as Access, ImageLayout as Layout, ImageView as View};

#[derive(Copy, Clone, bytemuck::NoUninit)]
#[repr(C)]
pub(super) struct ShadowPush {
    inverse: [f32; 16],
    sun: [f32; 4],
    info: [u32; 4],
    camera: [f32; 4],
    ao: [f32; 4],
}
#[derive(Copy, Clone, bytemuck::NoUninit)]
#[repr(C)]
pub(super) struct FilterPush {
    reprojection: [f32; 16],
    info: [u32; 4],
    params: [f32; 4],
    extra: [f32; 4],
}
#[derive(Copy, Clone, bytemuck::NoUninit)]
#[repr(C)]
pub(super) struct NrdPush {
    inverse: [f32; 16],
    current: [f32; 16],
    previous: [f32; 16],
    params: [f32; 4],
    info: [u32; 4],
}

pub(super) fn extend([x, y, z]: [f32; 3], w: f32) -> [f32; 4] {
    [x, y, z, w]
}

impl LightingPass<'_> {
    pub fn groups(&self) -> [u32; 2] {
        [self.width.div_ceil(8), self.height.div_ceil(8)]
    }
    fn shadows(
        &self,
        c: &Commands<'_>,
        p: &Programs,
        world: &World,
        depth: &Image,
        images: &[View; 6],
    ) {
        let pass = p.shadow;
        c.bind(pass.pipelines[(depth.samples > 1) as usize]);
        c.bindings(
            pass.layout,
            Some(&world.scene),
            &[
                Binding::sampled(depth, p.depth),
                Binding::storage(images[0]),
                Binding::buffer(world.scene.materials),
                Binding::storage(images[5]),
                Binding::buffer(world.lights),
            ],
        );
        let rays = if world.count == 0 {
            0
        } else {
            self.light_rays.clamp(0, 127) as u8
        };
        let packed = u32::from_le_bytes([
            self.sun_rays.clamp(0, 255) as u8,
            self.ao_rays.clamp(0, 255) as u8,
            rays | if self.light_cull { 0 } else { 128 },
            (self.light_clearance * 100. + 0.5) as u8,
        ]);
        let push = ShadowPush {
            inverse: self.inv_view_proj,
            sun: extend(self.sun, self.cone),
            info: [self.width, self.height, self.frame, packed],
            camera: extend(self.camera, self.bias),
            ao: [
                self.ao_range,
                self.time,
                world.count as f32,
                self.light_size.max(0.),
            ],
        };
        let _zone = unsafe { gpu_zone(c"RT shadows") };
        c.dispatch(pass.layout, &push, self.groups());
    }
    fn nrd(
        &self,
        c: &Commands<'_>,
        p: &mut Programs,
        images: &[View; 6],
        gi: Option<&[View; 6]>,
        ring: usize,
    ) -> Option<u32> {
        if !self.nrd || !self.denoise || !vk_nrd::vk_nrd_available() {
            return None;
        }
        let [prepare, composite] = p.nrd()?;
        let channels = vk_nrd::prepare(c.cmd, [self.width, self.height])?;
        let frame = vk_nrd::Frame {
            width: self.width,
            height: self.height,
            view: self.nrd_view,
            proj: self.nrd_proj,
            view_prev: self.nrd_view_prev,
            proj_prev: self.nrd_proj_prev,
            sun: self.sun,
            ao_range: self.ao_range,
            sun_shadow: self.sun_rays > 0,
            ao: self.ao_rays > 0,
            lights: self.light_rays > 0 && !self.lights.is_empty(),
            gi: gi.is_some(),
            reset: self.nrd_reset,
            denoising_range: 100000.,
            sh: gi.map_or([View::null(); 4], |v| [v[0], v[1], v[2], v[3]]),
        };
        let signals = frame.signals();
        let push = NrdPush {
            inverse: self.inv_view_proj,
            current: self.view_proj,
            previous: self.prev_view_proj,
            params: [self.cone.tan(), -2. * frame.denoising_range, 0., 0.],
            info: [self.width, self.height, signals, 0],
        };
        c.compute();
        let [z, normal, motion, sun, light, translucency, ao] = channels.inputs;
        c.filter(
            prepare.layout,
            prepare.pipelines[0],
            [
                images[0],
                images[5],
                z,
                normal,
                motion,
                sun,
                light,
                translucency,
                ao,
            ],
            &push,
            self.groups(),
        );
        let dispatches = if signals != 0 {
            vk_nrd::denoise(c.cmd, &frame, ring as i32)
        } else {
            0
        };
        let info = [
            self.width,
            self.height,
            if dispatches > 0 { signals } else { 0 },
            0,
        ];
        let [sun, light, ao] = channels.outputs;
        c.filter(
            composite.layout,
            composite.pipelines[0],
            [images[0], sun, light, ao, images[4]],
            &info,
            self.groups(),
        );
        Some(dispatches)
    }
    fn filter(
        &self,
        c: &Commands<'_>,
        p: &Programs,
        views: [View; 6],
        gi: Option<(&[View; 6], vk::Pipeline)>,
    ) {
        let pass = p.denoise;
        let mut push = FilterPush {
            reprojection: self.reprojection,
            info: [
                self.width,
                self.height,
                0,
                self.gi_history as u32 | ((self.denoise as u32) << 1),
            ],
            params: [0.; 4],
            extra: [0.; 4],
        };
        if let Some((g, filter)) = gi {
            c.compute();
            for i in 0..2 {
                c.filter(
                    pass.layout,
                    filter,
                    [views[0], views[1], g[i], g[4 + i], g[2 + i]],
                    &push,
                    self.groups(),
                );
            }
        }
        push.info[2] = self.frame;
        push.info[3] = self.has_history as u32 | ((self.denoise as u32) << 1);
        push.params = [0.1, 32., self.near_plane, self.pixel_angle];
        push.extra = [2. * self.cone.tan(), self.ao_range, 0., 0.];
        let mut input = views;
        for pipe in pass.pipelines {
            c.compute();
            c.filter(pass.layout, pipe, input, &push, self.groups());
            input.swap(2, 3);
        }
    }
}

impl Trace {
    pub fn light(&mut self, v: &LightingPass) -> Option<()> {
        self.dispatches = 0;
        self.gi_drawn = false;
        self.drawn = None;
        if v.width == 0 || v.height == 0 {
            return None;
        }
        let ring = self.next;
        let frame = &mut self.frames[ring];
        // Waiting can flush the current stream, so do it before recording
        // transitions and before asking for a command buffer.
        if frame.serial != 0 && !unsafe { backend::vk_backend_wait_serial(frame.serial, u64::MAX) }
        {
            return None;
        }
        self.next = (ring + 1) % super::FRAMES;
        let depth = Images::begin([v.depth], Layout::DEPTH_STENCIL_READ_ONLY_OPTIMAL, 1)?;
        let images = Images::begin(
            [
                v.raw,
                v.raw_prev,
                v.history_prev,
                v.history,
                v.mask,
                v.extra,
            ],
            Layout::GENERAL,
            6,
        )?;
        let builtin = !v.nrd && !v.gi_rr;
        let indirect = if v.gi {
            Images::begin(
                [
                    v.gi_raw,
                    v.gi_dir,
                    v.gi_sh0,
                    v.gi_sh1,
                    v.gi_sh0_prev,
                    v.gi_sh1_prev,
                ],
                Layout::GENERAL,
                if builtin { 6 } else { 4 },
            )
        } else {
            None
        };
        let c = Commands {
            ctx: &self.ctx,
            cmd: backend::start_compute(),
        };
        c.barrier(
            BUILD | SHADERS,
            Access::SHADER_READ
                | Access::SHADER_WRITE
                | Access::ACCELERATION_STRUCTURE_READ_KHR
                | Access::ACCELERATION_STRUCTURE_WRITE_KHR,
            COMPUTE | BUILD,
            Access::SHADER_STORAGE_WRITE
                | Access::SHADER_STORAGE_READ
                | Access::ACCELERATION_STRUCTURE_WRITE_KHR
                | Access::ACCELERATION_STRUCTURE_READ_KHR,
        );
        // Even an unsuccessful build can have recorded uploads into the frame.
        frame.serial = backend::vk_backend_recording_serial();
        let world = self.scene.build(&c, &self.passes, frame, v.lights)?;
        self.drawn = Some((ring, world.scene));
        let views = images.views();
        let depth = &depth.info[0];
        v.shadows(&c, &self.passes, &world, depth, &views);
        let gi = {
            let _zone = unsafe { gpu_zone(c"RT GI") };
            indirect.as_ref().and_then(|images| {
                let state = self
                    .gi
                    .get_or_insert_with(|| Gi::new(&self.ctx, &mut self.passes))
                    .as_mut()?;
                state.trace(&c, &self.passes, v, &world, depth, &images.info)?;
                Some(images.views())
            })
        };
        let _zone = unsafe { gpu_zone(c"RT denoise") };
        let filtered = gi.as_ref().filter(|_| !v.gi_rr);
        if let Some(n) = v.nrd(&c, &mut self.passes, &views, filtered, ring) {
            self.dispatches = n;
            self.gi_drawn = gi.is_some() && (v.gi_rr || n != 0);
        } else {
            let filter = filtered
                .filter(|_| builtin)
                .and_then(|g| Some((g, self.gi.as_ref()?.as_ref()?.passes.filter?)));
            v.filter(&c, &self.passes, views, filter);
            self.gi_drawn = filter.is_some() || (gi.is_some() && v.gi_rr);
        }
        Some(())
    }
}
