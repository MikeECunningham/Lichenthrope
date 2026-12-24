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
#[derive(Clone, Copy)]
struct Binding {
    custom_and_mask: u32,
    flags: u32,
}

#[derive(Default)]
struct List {
    materials: Vec<Material>,
    instances: Vec<Instance>,
    // One address per material. Many instances can share it, even
    // when other models are interleaved in the ray scene.
    sources: Vec<Address>,
    rigid: HashMap<usize, (Surface, bool, Binding)>,
    skipped: usize,
    textures: Textures,
}
impl List {
    fn clear(&mut self) {
        self.materials.clear();
        self.instances.clear();
        self.sources.clear();
        self.rigid.clear();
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
    ) -> Option<Binding> {
        let idx = self.materials.len();
        if idx >= 1 << 24 || transforms.is_empty() {
            return None;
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
        self.sources.push(address);
        let binding = Binding {
            custom_and_mask: idx as u32 | u32::from(mask) << 24,
            flags: flags.as_raw() << 24,
        };
        self.append(binding, transforms);
        Some(binding)
    }

    fn append(&mut self, binding: Binding, transforms: &[[f32; 16]]) {
        self.instances.extend(transforms.iter().map(|t| Instance {
            transform: [
                t[0], t[4], t[8], t[12], t[1], t[5], t[9], t[13], t[2], t[6], t[10], t[14],
            ],
            custom_and_mask: binding.custom_and_mask,
            flags: binding.flags,
            address: 0,
        }));
    }

    fn repeat(
        &mut self,
        model: usize,
        surface: Surface,
        transforms: &[[f32; 16]],
        detail: bool,
    ) -> bool {
        let Some(&(prev, prev_detail, binding)) = self.rigid.get(&model) else {
            return false;
        };
        if surface != prev || detail != prev_detail {
            return false;
        }
        self.append(binding, transforms);
        true
    }

    fn ready(&mut self) -> &[Instance] {
        // Resolve after queued builds and compaction. Keep the original
        // instance order, including when a mesh is still waiting to build.
        self.instances.retain_mut(|instance| {
            let material = instance.custom_and_mask & 0x00ff_ffff;
            instance.address = self.sources[material as usize].get();
            instance.address != 0
        });
        &self.instances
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

    pub fn repeat(
        &mut self,
        model: usize,
        surface: Surface,
        transforms: &[[f32; 16]],
        detail: bool,
    ) -> bool {
        self.list.repeat(model, surface, transforms, detail)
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
        let Some(mat) = self.list.material(ctx, p, self.number, &s) else {
            // material() counted the first instance of the missing texture.
            self.list.skipped += transforms.len().saturating_sub(1);
            return None;
        };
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
        let binding = self.list.add(
            mat,
            mesh.source.streams,
            mesh.blas.address.clone(),
            transforms,
            mask,
            s.double_sided,
        )?;
        self.list.rigid.insert(m.id, (s, detail, binding));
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
        )?;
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
        self.list.add(mat, streams, address, &[IDENTITY], 9, true)?;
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
                "Ray tracing: {} instances, {} materials ({alpha} alpha-tested), {} waiting for their texture, {} meshes, {} skinned, {} plants moving",
                now.0,
                self.list.materials.len(),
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
    fn interleaved_rigid_instances_keep_material_flags_pose_and_order() {
        let mut list = List::default();
        let surface = Surface::default();
        let binding = Binding {
            custom_and_mask: 1 << 24,
            flags: 5,
        };
        list.rigid.insert(6, (surface, false, binding));
        list.sources.push(Address::test_address(31));
        list.sources.push(Address::test_address(0));
        list.sources.push(Address::test_address(45));
        list.append(binding, &[IDENTITY]);
        list.append(
            Binding {
                custom_and_mask: 1,
                flags: 4,
            },
            &[IDENTITY; 2],
        );
        list.append(
            Binding {
                custom_and_mask: 2,
                flags: 6,
            },
            &[IDENTITY],
        );
        let mut pose = IDENTITY;
        pose[13] = 8.;
        assert!(!list.repeat(
            6,
            Surface {
                tint: [0.25; 3],
                ..surface
            },
            &[pose],
            false
        ));
        assert!(!list.repeat(
            6,
            Surface {
                tint_mask: 5,
                ..surface
            },
            &[pose],
            false
        ));
        assert!(!list.repeat(
            6,
            Surface {
                double_sided: true,
                ..surface
            },
            &[pose],
            false
        ));
        assert!(!list.repeat(6, surface, &[pose], true));
        assert!(!list.repeat(7, surface, &[pose], false));
        assert!(list.repeat(6, surface, &[pose], false));
        let live = list.ready();
        assert_eq!(
            live.iter().map(|v| v.address).collect::<Vec<_>>(),
            [31, 45, 31]
        );
        assert_eq!(live[2].flags, 5);
        assert_eq!(live[2].custom_and_mask, 1 << 24);
        assert_eq!(live[2].transform[7], 8.);
        list.clear();
        assert!(!list.repeat(6, surface, &[pose], false));
    }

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
            list.add(mat, streams, addr, &vec![t; n], 2, true).unwrap();
        }
        let live = list.ready();
        assert_eq!(live.len(), 6);
        assert_eq!(live[0].address, 12);
        assert_eq!(live[5].address, 70);
        assert_eq!(live[5].transform[3], 70.);
        assert_eq!(live[5].custom_and_mask, 2 << 24 | 2);
    }
}
