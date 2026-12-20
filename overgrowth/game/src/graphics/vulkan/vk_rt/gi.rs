// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The radiance cache is presentation-only. A discontinuity or a new
//! light-probe grid must clear it before the first trace reads any entry.
use super::{
    LightingPass,
    descriptors::{Binding, Image},
    device::{Buffer, Commands, Context},
    lighting::extend,
    pipelines::{GiPasses, Programs},
    scene::World,
    vk, vk_gl, vk_nrd,
};
use vk::BufferUsageFlags as Usage;
const VOXELS: u32 = 1 << 20;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::NoUninit)]
pub(super) struct GiPush {
    inv_view_proj: [f32; 16],
    camera: [f32; 4],
    sun: [f32; 4],
    sun_color: [f32; 4],
    info: [u32; 4],
    params: [f32; 4],
    debug: [u32; 4],
    look: [f32; 4],
}
pub(super) struct Gi {
    pub passes: GiPasses,
    data: [Buffer; 4],
    probes: Option<(u64, Buffer)>,
}
impl Gi {
    pub fn supported(ctx: &Context) -> bool {
        ctx.fetch
            && super::backend::with_device(|_, p, _| {
                p.limits.max_push_constants_size as usize >= size_of::<GiPush>()
            })
    }
    pub fn new(ctx: &Context, p: &mut Programs) -> Option<Self> {
        if !Self::supported(ctx) {
            return None;
        }
        let passes = p.gi()?;
        let flags = Usage::STORAGE_BUFFER;
        let size = u64::from(VOXELS) * 4;
        let data = [
            ctx.buffer(size, flags | Usage::TRANSFER_DST, false)?,
            ctx.buffer(size * 4, flags, false)?,
            ctx.buffer(size * 4, flags, false)?,
            ctx.buffer(size, flags, false)?,
        ];
        report!(
            4,
            "Ray tracing: GI on (a radiance cache of {VOXELS} voxels)"
        );
        Some(Self {
            passes,
            data,
            probes: None,
        })
    }
    fn update(&self, c: &Commands<'_>, clear: bool) {
        let pass = self.passes.cache;
        c.bind(pass.pipelines[0]);
        c.bindings(
            pass.layout,
            None,
            &self.data.each_ref().map(|b| Binding::buffer(b.handle)),
        );
        c.dispatch(
            pass.layout,
            &[32u32, 240, clear as u32, 0],
            [VOXELS / 64, 1],
        );
    }
    pub fn trace(
        &mut self,
        c: &Commands<'_>,
        p: &Programs,
        v: &LightingPass,
        world: &World,
        depth: &Image,
        images: &[Image; 6],
    ) -> Option<()> {
        let sky = vk_gl::image(v.sky).filter(|s| s.layers == 6)?;
        let changed = self
            .probes
            .as_ref()
            .is_none_or(|(version, _)| *version != v.probe_grid_version);
        if changed {
            let grid: &[u32] = if v.probe_grid.len() < 16 {
                &[0; 16]
            } else {
                v.probe_grid
            };
            let bytes = size_of_val(grid) as u64;
            // Don't overwrite an old grid still referenced by an earlier view.
            let probes = c.buffer(bytes, Usage::STORAGE_BUFFER | Usage::TRANSFER_DST, false)?;
            let mut staging = c.buffer(bytes, Usage::TRANSFER_SRC, true)?;
            staging.put(0, grid);
            c.copy(&staging, &probes);
            c.uploaded();
            self.probes = Some((v.probe_grid_version, probes));
        }
        if changed || v.gi_cache_reset {
            self.update(c, true);
            c.compute();
        }
        let pass = self.passes.trace;
        c.bind(pass.pipelines[(depth.samples > 1) as usize]);
        c.bindings(
            pass.layout,
            Some(&world.scene),
            &[
                Binding::sampled(depth, p.depth),
                Binding::buffer(world.scene.materials),
                Binding::buffer(world.lights),
                Binding::sampled(&sky, self.passes.sky),
                Binding::storage(images[0].view),
                Binding::buffer(self.data[0].handle),
                Binding::buffer(self.data[1].handle),
                Binding::buffer(self.data[2].handle),
                Binding::storage(images[1].view),
                Binding::buffer(self.probes.as_ref()?.1.handle),
            ],
        );
        let checkerboard = v.nrd && !v.gi_rr;
        let push = GiPush {
            inv_view_proj: v.inv_view_proj,
            camera: extend(v.camera, v.bias),
            sun: extend(v.sun, v.gi_lights.clamp(0., 1.)),
            sun_color: extend(v.sun_color, v.time),
            info: [v.width, v.height, v.frame, world.count],
            params: [
                v.gi_voxel.max(0.05),
                v.gi_emission,
                v.gi_sky_lod,
                v.gi_sky_scale,
            ],
            debug: [
                v.gi_debug,
                vk_nrd::frame_index() & 1,
                checkerboard as u32,
                0,
            ],
            look: [
                v.gi_strength.max(0.),
                v.ambient_contrib.max(0.),
                v.gi_bounce.max(0.),
                v.gi_raster_ambient.clamp(0., 1.),
            ],
        };
        let mut groups = v.groups();
        if checkerboard {
            groups[0] = v.width.div_ceil(16)
        }
        c.dispatch(pass.layout, &push, groups);
        c.compute();
        self.update(c, false);
        Some(())
    }
}
