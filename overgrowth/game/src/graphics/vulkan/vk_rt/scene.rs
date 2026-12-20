// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{
    PlantPose, Surface,
    acceleration::{Address, Instance, Meshes, Tlas},
    backend,
    device::{BUILD, Commands, Context, Growing, SHADERS},
    dynamic::{Dynamic, Workspace},
    model::{Model, Streams},
    pipelines::{Programs, TEXTURES},
    vk, vk_gl,
};
use std::collections::HashMap;
use vk::GeometryInstanceFlagsKHR as Flags;

const IDENTITY: [f32; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
const NONE: u32 = u32::MAX;
#[repr(C)]
#[derive(Copy, Clone, bytemuck::NoUninit)]
struct Material {
    indices: u64,
    uv: u64,
    texture: u32,
    scroll: f32,
    flags: u32,
    tint_mask: u32,
    tint: [f32; 3],
    emission: f32,
}
const _: () = assert!(size_of::<Material>() == 48);
struct Texture {
    image: vk_gl::ImageInfo,
    slot: u32,
    last: u64,
}
#[derive(Default)]
struct Textures {
    slots: HashMap<u32, Texture>,
    next: u32,
    free: Vec<(u32, u64)>,
    warned: bool,
}
impl Textures {
    fn forget(&mut self, scene: u64) {
        let serial = backend::vk_backend_recording_serial();
        self.slots.retain(|_, s| {
            if scene <= s.last + 600 {
                return true;
            }
            self.free.push((s.slot, serial));
            false
        });
    }
    fn slot(&mut self, ctx: &Context, p: &Programs, scene: u64, id: u32) -> Option<u32> {
        if id == 0 {
            return None;
        }
        let image = vk_gl::image(id).filter(|i| i.layers == 1 && i.samples == 1)?;
        if let Some(slot) = self.slots.get_mut(&id)
            && slot.image == image
        {
            slot.last = scene;
            return Some(slot.slot);
        }
        if let Some(old) = self.slots.remove(&id) {
            self.free
                .push((old.slot, backend::vk_backend_recording_serial()));
        }
        // UPDATE_UNUSED_WHILE_PENDING allows unused descriptors to be
        // populated. Reuse of a previously bound index still needs its fence.
        let done = backend::vk_backend_completed_serial();
        let slot = if let Some(i) = self.free.iter().position(|x| x.1 <= done) {
            self.free.swap_remove(i).0
        } else if self.next < TEXTURES {
            self.next += 1;
            self.next - 1
        } else {
            if !self.warned {
                report!(8, "Ray tracing: all {TEXTURES} texture slots in use");
                self.warned = true
            }
            return None;
        };
        let info = [vk::DescriptorImageInfo {
            sampler: p.sampler,
            image_view: image.view,
            image_layout: image.layout,
        }];
        let write = vk::WriteDescriptorSet::default()
            .dst_set(p.textures)
            .dst_array_element(slot)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&info);
        unsafe { ctx.device.update_descriptor_sets(&[write], &[]) };
        self.slots.insert(
            id,
            Texture {
                slot,
                image,
                last: scene,
            },
        );
        Some(slot)
    }
}
#[derive(Default)]
struct List {
    materials: Vec<Material>,
    instances: Vec<Instance>,
    // Each instanced draw can have thousands of transforms but references
    // just one BLAS. Store one end index and handle for the entire run.
    runs: Vec<(usize, Address)>,
    skipped: usize,
    textures: Textures,
}
impl List {
    fn clear(&mut self) {
        self.materials.clear();
        self.instances.clear();
        self.runs.clear();
        self.skipped = 0;
    }
    fn material(
        &mut self,
        ctx: &Context,
        p: &Programs,
        scene: u64,
        s: &Surface,
    ) -> Option<Material> {
        let texture = self.textures.slot(ctx, p, scene, s.texture).unwrap_or(NONE);
        if s.alpha_tested && texture == NONE {
            self.skipped += 1;
            return None;
        }
        let tint_mask = self
            .textures
            .slot(ctx, p, scene, s.tint_mask)
            .unwrap_or(NONE);
        let flags = (s.alpha_tested as u32)
            | ((s.emitter as u32) << 1)
            | ((s.waterfall as u32) << 2)
            | ((s.grass as u32) << 3);
        Some(Material {
            indices: 0,
            uv: 0,
            texture,
            scroll: s.scroll,
            flags,
            tint_mask,
            tint: s.tint,
            emission: if s.emitter { s.emission } else { 0.0 },
        })
    }

    fn add(
        &mut self,
        mut mat: Material,
        source: Streams,
        address: Address,
        transforms: &[[f32; 16]],
        mask: u8,
        double_sided: bool,
    ) {
        let idx = self.materials.len();
        if idx >= 1 << 24 || transforms.is_empty() {
            return;
        }
        mat.indices = source.indices;
        mat.uv = source.uv;
        self.materials.push(mat);
        let alpha = mat.flags & 1 != 0;
        let mut flags = if alpha {
            Flags::FORCE_NO_OPAQUE
        } else {
            Flags::FORCE_OPAQUE
        };
        if alpha || double_sided {
            flags |= Flags::TRIANGLE_FACING_CULL_DISABLE
        }
        let custom_and_mask = idx as u32 | u32::from(mask) << 24;
        self.instances.extend(transforms.iter().map(|t| Instance {
            transform: [
                t[0], t[4], t[8], t[12], t[1], t[5], t[9], t[13], t[2], t[6], t[10], t[14],
            ],
            custom_and_mask,
            flags: flags.as_raw() << 24,
            address: 0,
        }));
        self.runs.push((self.instances.len(), address));
    }

    fn ready(&mut self) -> &[Instance] {
        let mut start = 0;
        let mut written = 0;
        for &(end, ref source) in &self.runs {
            let addr = source.get();
            if addr != 0 {
                if written != start {
                    self.instances.copy_within(start..end, written)
                }
                let len = end - start;
                for instance in &mut self.instances[written..written + len] {
                    instance.address = addr
                }
                written += len;
            }
            start = end;
        }
        &self.instances[..written]
    }
}
pub(super) struct Scene {
    meshes: Meshes,
    dynamic: Dynamic,
    list: List,
    number: u64,
    logged: (usize, usize),
}
#[derive(Default)]
pub(super) struct Frame {
    pub serial: u64,
    tlas: Option<Tlas>,
    workspace: Workspace,
    materials: Growing,
    lights: Growing,
}

#[derive(Copy, Clone, Default)]
pub(crate) struct DrawScene {
    pub tlas: vk::AccelerationStructureKHR,
    pub materials: vk::Buffer,
    pub textures: vk::DescriptorSet,
}
pub(super) struct World {
    pub scene: DrawScene,
    pub lights: vk::Buffer,
    pub count: u32,
}

impl Scene {
    pub fn new(ctx: &Context) -> Self {
        Self {
            meshes: Meshes::new(ctx),
            dynamic: Dynamic::default(),
            list: List::default(),
            number: 0,
            logged: (0, 0),
        }
    }
    pub fn len(&self) -> i32 {
        self.list.instances.len() as i32
    }
    pub fn begin(&mut self) {
        self.number += 1;
        self.list.clear();
        self.dynamic.begin(self.number);
        if self.number.is_multiple_of(120) {
            self.meshes.forget(self.number);
            self.list.textures.forget(self.number);
        }
    }

    pub fn meshes(
        &mut self,
        ctx: &Context,
        p: &Programs,
        m: &Model<'_>,
        s: Surface,
        transforms: &[[f32; 16]],
        detail: bool,
    ) -> Option<()> {
        let mat = self.list.material(ctx, p, self.number, &s)?;
        let mesh = self.meshes.get(ctx, m, self.number)?;
        let mask = if detail && s.grass {
            16
        } else if s.alpha_tested {
            2
        } else if s.emitter {
            4
        } else {
            1
        };
        self.list.add(
            mat,
            mesh.source.streams,
            mesh.blas.address.clone(),
            transforms,
            mask,
            s.double_sided,
        );
        Some(())
    }
    pub fn plant(
        &mut self,
        ctx: &Context,
        p: &Programs,
        owner: usize,
        m: &Model<'_>,
        mut s: Surface,
        pose: &PlantPose,
        deform: bool,
    ) -> Option<()> {
        s.double_sided = true;
        s.scroll = pose.scroll;
        if !deform || p.plant.is_none() {
            return self.meshes(ctx, p, m, s, std::slice::from_ref(&pose.transform), false);
        }
        let mat = self.list.material(ctx, p, self.number, &s)?;
        let src = self.meshes.get(ctx, m, self.number)?;
        let address = self
            .dynamic
            .plant(ctx, owner, m.id, src, pose, self.number)?;
        self.list.add(
            mat,
            src.source.streams,
            address,
            &[IDENTITY],
            if s.alpha_tested { 2 } else { 1 },
            true,
        );
        Some(())
    }
    pub fn actor(
        &mut self,
        ctx: &Context,
        p: &Programs,
        owner: usize,
        m: &Model<'_>,
        bones: &[[f32; 16]],
        texture: u32,
    ) -> Option<()> {
        p.skin?;
        let (address, streams) = self.dynamic.actor(ctx, owner, m, bones, self.number)?;
        let mat = self.list.material(
            ctx,
            p,
            self.number,
            &Surface {
                texture,
                tint: [1.; 3],
                ..Surface::default()
            },
        )?;
        self.list.add(mat, streams, address, &[IDENTITY], 9, true);
        Some(())
    }

    pub fn build(
        &mut self,
        c: &Commands<'_>,
        p: &Programs,
        frame: &mut Frame,
        lights: &[[f32; 8]],
    ) -> Option<World> {
        self.meshes.prepare(c, self.number);
        self.dynamic.refit(c, p, &self.meshes, &mut frame.workspace);
        c.built(BUILD);
        let tlas = Tlas::update(&mut frame.tlas, c, self.list.ready())?;
        let materials = frame.materials.upload(c, &self.list.materials, 64)?;
        let lights_buffer = frame.lights.upload(c, lights, 64)?;
        c.built(SHADERS);
        let now = (self.list.instances.len(), self.meshes.items.len());
        if now != self.logged {
            self.logged = now;
            let alpha = self
                .list
                .materials
                .iter()
                .filter(|m| m.flags & 1 != 0)
                .count();
            report!(
                4,
                "Ray tracing: {} instances ({alpha} alpha-tested, {} waiting for their texture), {} meshes, {} skinned, {} plants moving",
                now.0,
                self.list.skipped,
                now.1,
                self.dynamic.actor_count(),
                self.dynamic.plant_count()
            );
        }
        Some(World {
            scene: DrawScene {
                tlas,
                materials,
                textures: p.textures,
            },
            lights: lights_buffer,
            count: lights.len() as u32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_deferred_mesh_does_not_hide_later_instance_runs() {
        let mut list = List::default();
        let streams = Streams {
            vertices: 0,
            indices: 1,
            uv: 2,
            aux: 0,
            weights: 0,
        };
        for (id, n) in [(12, 1), (0, 1000), (70, 5)] {
            let addr = Address::test_address(id);
            let mat = Material {
                indices: 0,
                uv: 0,
                texture: NONE,
                scroll: 0.,
                tint_mask: NONE,
                flags: 1,
                tint: [1.; 3],
                emission: 0.,
            };
            let mut t = IDENTITY;
            t[12] = id as f32;
            list.add(mat, streams, addr, &vec![t; n], 2, true);
        }
        let live = list.ready();
        assert_eq!(live.len(), 6);
        assert_eq!(live[0].address, 12);
        assert_eq!(live[5].address, 70);
        assert_eq!(live[5].transform[3], 70.);
        assert_eq!(live[5].custom_and_mask, 2 << 24 | 2);
    }
}
