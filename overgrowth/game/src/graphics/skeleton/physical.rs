// Derived from Graphics/skeleton.cpp. Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
//! Adapt the scene-owned skeleton to the ordered rig operations. The two
//! vectors keep their length for these calls. Pruning may rewrite endpoints
//! or remove a body without invalidating its slot.
use super::*;
use crate::movement::{BoneTransform, Vec3, affine::translated};
use crate::rig::{self, BoneInfo, Connection, Link, RigView};
use crate::view::vector::bits;

struct Skeleton {
    owner: Ptr,
    bones: view::Elements<112>,
    joints: view::Elements<112>,
}

unsafe fn skeleton(s: Ptr) -> Skeleton {
    unsafe {
        Skeleton {
            owner: s,
            bones: view::elements(s.add(SKELETON_PHYSICS_BONES)),
            joints: view::elements(s.add(SKELETON_PHYSICS_JOINTS)),
        }
    }
}

impl Skeleton {
    fn world(&self) -> Ptr {
        unsafe { self.owner.add(SKELETON_BULLET_WORLD).cast::<Ptr>().read() }
    }
    fn handle(&self, i: usize) -> Ptr {
        unsafe {
            self.bones
                .get(i as u64)
                .add(PHYSICS_BONE_BULLET_OBJECT)
                .cast::<Ptr>()
                .read()
        }
    }
    fn physical(&self) -> impl Iterator<Item = Ptr> {
        (0..self.bones())
            .map(|i| self.handle(i))
            .filter(|b| !b.is_null())
    }
}

impl RigView for Skeleton {
    fn bones(&self) -> usize {
        self.bones.len() as usize
    }
    fn joints(&self) -> usize {
        self.joints.len() as usize
    }
    fn bone(&self, i: usize) -> BoneInfo {
        unsafe {
            let object = self.handle(i);
            let parents = view::elements::<4>(self.owner.add(SKELETON_PARENTS)).read_slice::<i32>();
            let bit = |offset| {
                let bits = self.owner.add(offset);
                (i as u64) < bits::size(bits) && bits::value(bits, i as u64)
            };
            let mask = |offset| {
                if object.is_null() {
                    0
                } else {
                    object.add(offset).cast::<i16>().read()
                }
            };
            BoneInfo {
                object,
                parent: parents.get(i).copied().unwrap_or(-1),
                fixed: bit(SKELETON_FIXED_OBJ),
                visible: bit(SKELETON_HAS_VERTS_ASSIGNED),
                group: mask(BULLET_OBJECT_COLLISION_GROUP),
                flags: mask(BULLET_OBJECT_COLLISION_FLAGS),
            }
        }
    }
    fn joint(&self, i: usize) -> Connection {
        unsafe {
            let j = self.joints.get(i as u64);
            Connection {
                bones: j.add(PHYSICS_JOINT_BT_BONE).cast::<[Ptr; 2]>().read(),
                main: j.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>().read(),
                fixed: j.add(PHYSICS_JOINT_FIXED_JOINT).cast::<Ptr>().read(),
                fixed_enabled: j.add(PHYSICS_JOINT_FIXED_JOINT_ENABLED).read() != 0,
                rotational: j.add(PHYSICS_JOINT_TYPE).cast::<u32>().read() == ROTATION_JOINT,
            }
        }
    }
}

impl rig::Prune for Skeleton {
    fn delete(&self, joint: usize) {
        unsafe { skeleton_delete_joint(self.owner, self.joints.get(joint as u64)) }
    }
    fn shift(&self, joint: usize, a: usize, b: usize) {
        unsafe {
            skeleton_shift_joint(
                self.owner,
                self.joints.get(joint as u64),
                a as i32,
                b as i32,
            )
        }
    }
    fn color(&self, parent: Ptr, child: Ptr) {
        unsafe {
            parent
                .add(BULLET_OBJECT_COLOR)
                .cast::<Vec3>()
                .write(Vec3(1., 0., 0.));
            child
                .add(BULLET_OBJECT_COLOR)
                .cast::<Vec3>()
                .write(Vec3(0.5, 0.5, 0.5));
        }
    }
    fn remove(&self, i: usize, destroy: bool) {
        unsafe {
            let slot = self.bones.get(i as u64).add(PHYSICS_BONE_BULLET_OBJECT);
            if destroy {
                ffi::bullet_world_remove_object(self.world(), slot);
            } else {
                ffi::bullet_world_unlink_object_permanent(self.world(), self.handle(i));
            }
        }
    }
    fn reparent(&self, i: usize, parent: i32) {
        unsafe {
            let parents = view::elements::<4>(self.owner.add(SKELETON_PARENTS));
            if i < parents.len() as usize {
                parents.get(i as u64).cast::<i32>().write(parent);
            }
        }
    }
}

pub(super) unsafe fn prune(owner: Ptr) {
    unsafe { rig::prune(&skeleton(owner)) }
}
pub(super) unsafe fn gravity(owner: Ptr, enable: bool) {
    unsafe {
        for b in skeleton(owner).physical() {
            ffi::bullet_object_set_gravity(b, enable);
        }
    }
}

pub(super) unsafe fn center(owner: Ptr) -> Vec3 {
    unsafe {
        crate::ragdoll::weighted_mean(
            skeleton(owner).physical().map(|b| {
                let mut pos = Vec3::ZERO;
                ffi::bullet_object_get_position(b).store((&raw mut pos).cast());
                (pos, ffi::bullet_object_get_mass(b))
            }),
            false,
        )
    }
}

pub(super) unsafe fn link(owner: Ptr, on: bool) {
    unsafe {
        let s = skeleton(owner);
        let w = s.world();
        let nulls = view::elements::<8>(owner.add(SKELETON_NULL_CONSTRAINTS)).read_slice::<Ptr>();
        rig::link(&s, nulls, on, |part| match (part, on) {
            (Link::Body(b), true) => {
                ffi::bullet_world_link_object(w, b);
            }
            (Link::Body(b), false) => {
                ffi::bullet_world_unlink_object(w, b);
            }
            (Link::Constraint(c), true) => {
                ffi::bullet_world_link_constraint(w, c);
            }
            (Link::Constraint(c), false) => {
                ffi::bullet_world_unlink_constraint(w, c);
            }
        });
    }
}

pub(super) unsafe fn strength(owner: Ptr, j: Ptr, target: f32) {
    unsafe {
        let fixed = j.add(PHYSICS_JOINT_FIXED_JOINT).cast::<Ptr>().read();
        if fixed.is_null() {
            return;
        }
        let w = owner.add(SKELETON_BULLET_WORLD).cast::<Ptr>().read();
        let enabled = j.add(PHYSICS_JOINT_FIXED_JOINT_ENABLED).cast::<bool>();
        rig::strength(
            &mut *enabled,
            target,
            |on| {
                if on {
                    ffi::bullet_world_link_constraint(w, fixed);
                } else {
                    ffi::bullet_world_unlink_constraint(w, fixed);
                }
            },
            |amount| ffi::bullet_world_set_joint_strength(w, fixed, amount),
        );
    }
}

pub(super) unsafe fn nulls(owner: Ptr) {
    unsafe {
        let s = skeleton(owner);
        let w = s.world();
        rig::nulls(
            &s,
            |a, b| ffi::bullet_world_check_collision(w, a, b),
            |i, j| add_null(w, owner, i as u64, j as u64),
        );
    }
}

pub(super) unsafe fn reduce(owner: Ptr, amount: f32) {
    unsafe {
        let s = skeleton(owner);
        let tail = assembly::chain(owner, c"tail");
        rig::reduce(&s, tail, |i| {
            let joint = s.joints.get(i as u64);
            let angles = joint.add(PHYSICS_JOINT_STOP_ANGLE).cast::<[f32; 6]>();
            rig::reduce_angles(&mut *angles, amount);
            skeleton_apply_joint_range(joint);
        });
    }
}

pub(super) unsafe fn refresh(owner: Ptr, mats: Ptr) {
    unsafe {
        let poses = view::elements::<28>(mats).read_slice::<BoneTransform>();
        rig::refresh(
            &skeleton(owner),
            poses,
            |mut body| {
                let offset = body.add(BULLET_OBJECT_COM_OFFSET).cast::<Vec3>().read();
                let id = ffi::map_at(owner.add(SKELETON_PHYS_ID), (&raw mut body).cast())
                    .cast::<i32>()
                    .read();
                (id as usize, offset)
            },
            |joint, mut a, mut b| {
                crate::physics::bulletworld::bullet_world_update_fixed_joint(
                    joint,
                    a.as_mut_ptr().cast(),
                    b.as_mut_ptr().cast(),
                );
            },
        );
    }
}

pub(super) unsafe fn twist(owner: Ptr, update: bool) {
    unsafe {
        let s = skeleton(owner);
        rig::twist(
            &s,
            |i| {
                let bone = s.bones.get(i as u64);
                translated(
                    bone.add(PHYSICS_BONE_INITIAL_ROTATION)
                        .cast::<[f32; 16]>()
                        .read(),
                    bone.add(PHYSICS_BONE_INITIAL_POSITION)
                        .cast::<Vec3>()
                        .read(),
                )
            },
            |b| {
                let mut world = [0.0f32; 16];
                let mut rotation = [0.0f32; 16];
                let mut position = Vec3::ZERO;
                ffi::bullet_object_get_transform(world.as_mut_ptr().cast(), b);
                ffi::bullet_object_get_rotation(rotation.as_mut_ptr().cast(), b);
                ffi::bullet_object_get_position(b).store((&raw mut position).cast());
                (world, translated(rotation, position))
            },
            |b, mut rotation, mut position| {
                ffi::bullet_object_set_rotation(b, rotation.as_mut_ptr().cast());
                ffi::bullet_object_set_position(b, (&raw mut position).cast());
                if update {
                    ffi::bullet_object_update_transform(b);
                }
            },
        );
    }
}
