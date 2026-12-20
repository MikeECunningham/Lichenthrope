// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Only geometry that was extracted for this view is skinned or deformed.
// Both paths write positions, then share a barrier and a single refit batch.
use super::{
    PlantPose,
    acceleration::{self, Address, Blas, Mesh, Meshes},
    device::{BUILD, Buffer, COMPUTE, Commands, Context, Growing},
    model::{self, Geometry, Model, Shape, Streams},
    pipelines::Programs,
    vk,
};
use std::collections::{HashMap, hash_map::Entry};
use vk::AccessFlags2 as Access;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::NoUninit)]
pub(super) struct SkinPush {
    positions: u64,
    ids: u64,
    weights: u64,
    morphs: u64,
    bones: u64,
    output: u64,
    vertices: u32,
    has_morphs: u32,
}
#[repr(C)]
#[derive(Copy, Clone, bytemuck::NoUninit)]
pub(super) struct PlantPush {
    scale: [f32; 4],
    rotation: [f32; 4],
    translation: [f32; 4],
    positions: u64,
    aux: u64,
    output: u64,
    vertices: u32,
    waterfall: u32,
}
struct Animated {
    blas: Blas,
    positions: Buffer,
    last: u64,
}
impl Animated {
    fn new(ctx: &Context, owner: usize, shape: &Shape, indices: u64) -> Option<Self> {
        let positions = ctx.buffer(u64::from(shape.count) * 12, model::usage(), false)?;
        let blas = Blas::new(ctx, shape, positions.address, indices, Some(owner))?;
        Some(Self {
            positions,
            blas,
            last: 0,
        })
    }
}
type Key = (usize, usize);
struct Character {
    target: Animated,
    input: Geometry,
}
struct Plant {
    target: Animated,
    source: usize,
    input: u64,
}
struct Skin {
    key: Key,
    bones: u64,
    morphs: Option<u64>,
}

#[derive(Default)]
pub(super) struct Dynamic {
    actors: HashMap<Key, Character>,
    plants: HashMap<usize, Plant>,
    skins: Vec<Skin>,
    deforms: Vec<(usize, PlantPush)>,
    upload: Vec<u8>,
}
#[derive(Default)]
pub(super) struct Workspace {
    scratch: Growing,
    upload: Growing,
}
fn append<T: bytemuck::NoUninit>(dest: &mut Vec<u8>, src: &[T]) -> u64 {
    let offset = dest.len().next_multiple_of(16);
    dest.resize(offset, 0);
    dest.extend_from_slice(bytemuck::cast_slice(src));
    offset as u64
}
impl Dynamic {
    pub fn actor_count(&self) -> usize {
        self.actors.len()
    }
    pub fn plant_count(&self) -> usize {
        self.plants.len()
    }
    pub fn begin(&mut self, scene: u64) {
        self.skins.clear();
        self.deforms.clear();
        self.upload.clear();
        if scene.is_multiple_of(120) {
            self.actors.retain(|_, v| scene <= v.target.last + 600);
            self.plants.retain(|_, v| scene <= v.target.last + 120);
        }
    }
    pub fn actor(
        &mut self,
        ctx: &Context,
        owner: usize,
        m: &Model<'_>,
        bones: &[[f32; 16]],
        scene: u64,
    ) -> Option<(Address, Streams)> {
        let key = (owner, m.id);
        let actor = match self.actors.entry(key) {
            Entry::Occupied(e) if e.get().input.shape.matches(m) => e.into_mut(),
            e => {
                let input = Geometry::allocate(ctx, m, true)?;
                let target = Animated::new(ctx, owner, &input.shape, input.streams.indices)?;
                e.insert_entry(Character { target, input }).into_mut()
            }
        };
        // Rendering a submesh twice must not schedule simultaneous in-place
        // updates of the same acceleration structure.
        if actor.target.last != scene {
            actor.target.last = scene;
            let bones = append(&mut self.upload, bones);
            let morphs = m.morphs().map(|data| append(&mut self.upload, data));
            self.skins.push(Skin { key, bones, morphs });
        }
        Some((actor.target.blas.address.clone(), actor.input.streams))
    }
    pub fn plant(
        &mut self,
        ctx: &Context,
        owner: usize,
        model: usize,
        src: &Mesh,
        pose: &PlantPose,
        scene: u64,
    ) -> Option<Address> {
        let input = src.source.streams;
        let plant = match self.plants.entry(owner) {
            Entry::Occupied(e) if e.get().source == model && e.get().input == input.vertices => {
                e.into_mut()
            }
            e => {
                let target = Animated::new(ctx, owner, &src.source.shape, input.indices)?;
                e.insert_entry(Plant {
                    target,
                    source: model,
                    input: input.vertices,
                })
                .into_mut()
            }
        };
        if plant.target.last != scene {
            plant.target.last = scene;
            let [sx, sy, sz] = pose.scale;
            let [x, y, z] = pose.translation;
            let push = PlantPush {
                scale: [sx, sy, sz, pose.time],
                rotation: pose.rotation,
                translation: [x, y, z, pose.shake],
                positions: input.vertices,
                aux: input.aux,
                output: plant.target.positions.address,
                vertices: src.source.shape.count,
                waterfall: pose.waterfall as u32,
            };
            self.deforms.push((owner, push));
        }
        Some(plant.target.blas.address.clone())
    }
    pub fn refit(
        &mut self,
        c: &Commands<'_>,
        p: &Programs,
        source: &Meshes,
        workspace: &mut Workspace,
    ) {
        self.deforms.retain(|(id, job)| {
            let plant = &self.plants[id];
            job.positions == plant.input
                && source.items.get(&plant.source).is_some_and(|m| {
                    m.source.streams.vertices == plant.input
                        && m.source.uploaded()
                        && m.blas.address.get() != 0
                })
        });
        if self.skins.is_empty() && self.deforms.is_empty() {
            return;
        }
        let pose = if self.skins.is_empty() {
            None
        } else {
            workspace
                .upload
                .ensure(c, self.upload.len() as u64, 1 << 20, true)
                .map(|b| {
                    b.put(0, &self.upload);
                    b.address
                })
        };
        let mut uploaded = false;
        if pose.is_some() {
            for s in &self.skins {
                uploaded |= self.actors.get_mut(&s.key).unwrap().input.upload(c);
            }
        }
        if uploaded {
            c.uploaded()
        }
        let mut work = Vec::with_capacity(self.skins.len() + self.deforms.len());
        if let (Some(pass), Some(base)) = (p.skin, pose) {
            c.bind(pass.pipelines[0]);
            for s in &self.skins {
                let actor = &self.actors[&s.key];
                let g = actor.input.streams;
                let push = SkinPush {
                    positions: g.vertices,
                    ids: g.aux,
                    weights: g.weights,
                    bones: base + s.bones,
                    morphs: s.morphs.map_or(g.vertices, |v| base + v),
                    output: actor.target.positions.address,
                    vertices: actor.input.shape.count,
                    has_morphs: s.morphs.is_some() as u32,
                };
                c.dispatch(pass.layout, &push, [push.vertices.div_ceil(64), 1]);
                work.push(&actor.target.blas);
            }
        }
        if let Some(pass) = p.plant.filter(|_| !self.deforms.is_empty()) {
            c.bind(pass.pipelines[0]);
            for (id, push) in &self.deforms {
                c.dispatch(pass.layout, push, [push.vertices.div_ceil(64), 1]);
                work.push(&self.plants[id].target.blas);
            }
        }
        if work.is_empty() {
            return;
        }
        c.barrier(
            COMPUTE,
            Access::SHADER_STORAGE_WRITE,
            BUILD,
            Access::SHADER_READ,
        );
        let bytes = work.iter().map(|b| b.bytes()).sum::<u64>() + c.align;
        if let Some(scratch) = workspace.scratch.ensure(c, bytes, 0, false) {
            acceleration::build(c, scratch, work);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn three_component_morphs_cannot_misalign_the_next_pose() {
        let mut data = Vec::new();
        assert_eq!(super::append(&mut data, &[[1.0_f32; 16]; 3]), 0);
        assert_eq!(super::append(&mut data, &[[2.0_f32; 3]; 3]), 192);
        assert_eq!(super::append(&mut data, &[[3.0_f32; 16]; 2]), 240);
        assert_eq!(&data[228..240], &[0; 12]);
    }
}
