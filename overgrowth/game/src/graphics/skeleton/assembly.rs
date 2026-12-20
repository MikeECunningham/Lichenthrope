// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Assemble the file's compound collision shapes and connect adjacent bones.
//! Each child is owned by the skeleton. The body owns the parent compound.
use super::*;
use crate::movement::{Quaternion, Vec3};
use crate::physics::{body as bullet, bulletworld};
use crate::rig::{self, Body, Kind, Shape, ShapeSource};
use std::ffi::CStr;

type Matrix = [f32; 16];

pub(super) unsafe fn chain(s: Ptr, name: &CStr) -> rig::Chain {
    unsafe { find_chain(s, name.to_bytes()).unwrap_or(rig::Chain { tip: -1, length: 0 }) }
}

struct Build<'a> {
    owner: Ptr,
    world: Ptr,
    bones: view::Elements<24>,
    physical: view::Elements<112>,
    points: &'a [Vec3],
}

pub(super) unsafe fn create(s: Ptr, scale: f32, fzx: Ptr) {
    unsafe {
        let data =
            ffi::skeleton_asset_get_data(ffi::asset_ref_get(s.add(SKELETON_SKELETON_ASSET_REF)));
        let file = ffi::asset_ref_valid(fzx)
            .then(|| view::elements::<72>(ffi::asset_ref_star(fzx).add(FZX_ASSET_OBJECTS)));
        let parents = view::elements::<4>(s.add(SKELETON_PARENTS)).read_slice::<i32>();
        let symmetry =
            view::elements::<4>(data.add(SKELETON_FILE_DATA_SYMMETRY)).read_slice::<i32>();
        let mut build = Build {
            owner: s,
            world: s.add(SKELETON_BULLET_WORLD).cast::<Ptr>().read(),
            bones: view::elements(s.add(SKELETON_BONES)),
            physical: view::elements(s.add(SKELETON_PHYSICS_BONES)),
            points: view::elements::<12>(s.add(SKELETON_POINTS)).read_slice::<Vec3>(),
        };
        let count = parents
            .len()
            .min(build.bones.len().min(build.physical.len()) as usize);
        let asset = rig::Asset {
            parents: &parents[..count],
            symmetry,
            center: data
                .add(SKELETON_FILE_DATA_OLD_MODEL_CENTER)
                .cast::<Vec3>()
                .read(),
            scale,
            custom: file.is_some(),
        };
        let sources = file.into_iter().flat_map(|objects| {
            (0..objects.len()).map(move |i| {
                let o = objects.get(i);
                let name = view::tree::lookup::bytes(o.add(FZX_OBJECT_LABEL));
                // The original object reader supplied a C string.
                let label = name.split(|&v| v == 0).next().unwrap_or_default();
                (
                    label,
                    ShapeSource {
                        scale: o.add(FZX_OBJECT_SCALE).cast::<Vec3>().read(),
                        location: o.add(FZX_OBJECT_LOCATION).cast::<Vec3>().read(),
                        rotation: o.add(FZX_OBJECT_ROTATION).cast::<Quaternion>().read(),
                    },
                )
            })
        });
        ffi::vector_clear(s.add(SKELETON_PHYSICS_JOINTS));
        rig::assemble(asset, sources, |name| chain(s, name), &mut build);
    }
}

unsafe fn compound(s: Ptr, world: Ptr, mass: f32, children: &[Shape]) -> Ptr {
    unsafe {
        let compound = bullet::new_compound();
        let owner = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = owner.create(|dst| ffi::init_shared_ptr(dst, compound));
        for part in children {
            let Vec3(x, y, z) = part.scale;
            let mut child = match part.kind {
                Kind::Box => bullet::box_part([x, y, z]),
                Kind::Capsule => bullet::capsule_part(y, part.radius),
                Kind::Sphere => bullet::ellipsoid_part(part.radius, [x, y, z]),
            };
            ffi::vector_push_back(s.add(SKELETON_CHILD_SHAPES), (&raw mut child).cast());
            let Vec3(x, y, z) = part.location;
            let Vec3(a, b, c) = part.rotation.axis;
            bullet::attach_part(compound, child, [x, y, z], [a, b, c, part.rotation.w]);
        }
        ffi::bullet_world_create_rigid_body(world, shape, mass)
    }
}

impl rig::Assembly for Build<'_> {
    fn bone(&self, i: usize) -> Body {
        unsafe {
            let points = self
                .bones
                .get(i as u64)
                .add(BONE_POINTS)
                .cast::<[i32; 2]>()
                .read();
            Body {
                points,
                start: self.points[points[0] as usize],
                end: self.points[points[1] as usize],
            }
        }
    }
    fn capsule(&self, body: Body) -> Matrix {
        unsafe {
            let mut frame = [0.0f32; 16];
            bulletworld::bullet_world_get_capsule_transform(
                frame.as_mut_ptr().cast(),
                body.start.into(),
                body.end.into(),
            );
            frame
        }
    }
    fn create(
        &mut self,
        i: usize,
        body: Body,
        custom: bool,
        mut pose: Matrix,
        children: &[Shape],
    ) -> Matrix {
        unsafe {
            let bone = self.physical.get(i as u64);
            let slot = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>();
            let mass = bone.add(PHYSICS_BONE_PHYSICS_MASS).cast::<f32>().read();
            let b = if children.is_empty() {
                let flags = if custom {
                    (BW_NO_DYNAMIC_COLLISIONS | BW_NO_STATIC_COLLISIONS) as u8
                } else {
                    0
                };
                let Body { start, end, .. } = body;
                bulletworld::bullet_world_create_capsule(
                    self.world,
                    start.into(),
                    end.into(),
                    0.05,
                    mass,
                    flags,
                    NULL,
                )
            } else {
                compound(self.owner, self.world, mass, children)
            };
            slot.write(b);
            if !children.is_empty() {
                ffi::bullet_object_set_transform(b, pose.as_mut_ptr().cast());
            }
            if custom {
                ffi::bullet_object_set_visibility(b, true);
            }
            ffi::bullet_object_set_gravity(b, false);
            b.add(BULLET_OBJECT_COLOR)
                .cast::<Vec3>()
                .write(Vec3(0.8, 0.8, 0.8));
            let mut transform = [0.0f32; 16];
            ffi::bullet_object_get_transform(transform.as_mut_ptr().cast(), b);
            transform
        }
    }
    fn finish(&mut self, i: usize, offset: Vec3) {
        unsafe {
            let bone = self.physical.get(i as u64);
            let b = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            b.add(BULLET_OBJECT_COM_OFFSET).cast::<Vec3>().write(offset);
            bone.add(PHYSICS_BONE_BONE).cast::<i32>().write(i as i32);
            ffi::bullet_object_get_position(b).store(bone.add(PHYSICS_BONE_INITIAL_POSITION));
            ffi::bullet_object_get_rotation(bone.add(PHYSICS_BONE_INITIAL_ROTATION), b);
        }
    }
    fn connect(&mut self, a: usize, b: usize, point: i32) {
        unsafe {
            let [left, right] = [a, b].map(|i| {
                self.physical
                    .get(i as u64)
                    .add(PHYSICS_BONE_BULLET_OBJECT)
                    .cast::<Ptr>()
                    .read()
            });
            let mut anchor = self.points[point as usize];
            let joint =
                ffi::bullet_world_add_ball_joint(self.world, left, right, (&raw mut anchor).cast());
            let dst = self.owner.add(SKELETON_PHYSICS_JOINTS);
            ffi::vector_emplace_back(dst);
            let link = view::elements::<112>(dst).back();
            link.add(PHYSICS_JOINT_TYPE).cast::<u32>().write(BALL_JOINT);
            link.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>().write(joint);
            link.add(PHYSICS_JOINT_BT_BONE)
                .cast::<[Ptr; 2]>()
                .write([left, right]);
        }
    }
}
