// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Connect a pose update to the rig's physical bodies. Construct this view
//! after script hooks and finish using it before the next script runs.
use super::*;
use crate::movement::{Quaternion, Vec3};
use crate::physics::bulletobject as body;
use crate::ragdoll::transition::Driver;

struct Live {
    rig: Ptr,
    bones: view::Elements<112>,
    joints: view::Elements<112>,
}

unsafe fn rig_view(rig: Ptr) -> Live {
    unsafe {
        let skeleton = rig.add(RIGGED_OBJECT_SKELETON);
        Live {
            rig,
            bones: view::elements(skeleton.add(SKELETON_PHYSICS_BONES)),
            joints: view::elements(skeleton.add(SKELETON_PHYSICS_JOINTS)),
        }
    }
}

impl Live {
    fn attached(&self, mut visit: impl FnMut(Ptr, Ptr)) {
        unsafe {
            let list = self
                .rig
                .add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            view::list::visit(list, |item| visit(item.add(ATTACHED_ITEM_ITEM), item));
        }
    }
}
fn input<T>(value: &T) -> Ptr {
    std::ptr::from_ref(value).cast_mut().cast()
}

impl Driver for Live {
    type Body = Ptr;
    fn bones(&self) -> usize {
        self.bones.len() as usize
    }
    fn joints(&self) -> usize {
        self.joints.len() as usize
    }
    fn body(&self, index: usize) -> Option<Ptr> {
        if index >= self.bones() {
            return None;
        }
        let object = unsafe {
            *self
                .bones
                .get(index as u64)
                .add(PHYSICS_BONE_BULLET_OBJECT)
                .cast::<Ptr>()
        };
        (!object.is_null()).then_some(object)
    }
    fn velocity(&self, b: Ptr, t: &BoneTransform, elapsed: i32) {
        unsafe {
            body::bullet_object_set_rotation_and_vel_2(b, input(&t.rotation), elapsed);
            body::bullet_object_set_position_and_vel(b, input(&t.origin), elapsed);
        }
    }
    fn rotate(&self, b: Ptr, q: &Quaternion) {
        unsafe { body::bullet_object_set_rotation_2(b, input(q)) }
    }
    fn position(&self, b: Ptr, p: &Vec3) {
        unsafe { body::bullet_object_set_position(b, input(p)) }
    }
    fn discontinuity(&self, b: Ptr) {
        unsafe { body::bullet_object_fix_discontinuity(b) }
    }
    fn advance(&self, b: Ptr) {
        unsafe { body::bullet_object_update_transform(b) }
    }
    fn activate(&self, b: Ptr) {
        unsafe { ffi::bullet_object_activate(b) }
    }
    fn history(&self, b: Ptr, period: i32, elapsed: i32) {
        unsafe {
            let transform = b.add(BULLET_OBJECT_OLD_TRANSFORM);
            let mut position = Vec3::ZERO;
            ffi::bullet_object_get_interp_position_x(b, period, elapsed)
                .store((&raw mut position).cast());
            ffi::mat4_set_translation_part(transform, input(&position));
            let mut rotation = [0.0f32; 16];
            ffi::bullet_object_get_interp_rotation_x(
                rotation.as_mut_ptr().cast(),
                b,
                period,
                elapsed,
            );
            ffi::mat4_set_rotation_part(transform, input(&rotation));
        }
    }
    fn damp(&self, b: Ptr, amount: f32) {
        unsafe { ffi::bullet_object_set_damping(b, amount) }
    }
    fn sleep(&self, b: Ptr) {
        unsafe { ffi::bullet_object_sleep(b) }
    }
    fn sleep_items(&self) {
        self.attached(|item, _| unsafe {
            ffi::item_object_sleep_physics(ffi::item_object_script_reader_get(item));
        });
    }
    fn constrain_items(&self, add: bool) {
        self.attached(|item, entry| unsafe {
            if !add {
                ffi::item_object_script_reader_remove_constraint(item);
                return;
            }
            // A removed attachment can still carry its previous bone id.
            // Never follow it beyond the current skeleton.
            let id = *entry.add(ATTACHED_ITEM_BONE_ID).cast::<i32>();
            if let Some(body) = self.body(id as usize) {
                ffi::item_object_script_reader_activate_physics(item);
                ffi::item_object_script_reader_add_constraint(item, body);
            }
        });
    }
    fn link(&self, enabled: bool) {
        unsafe {
            let s = self.rig.add(RIGGED_OBJECT_SKELETON);
            if enabled {
                ffi::skeleton_link_to_bullet_world(s)
            } else {
                ffi::skeleton_unlink_from_bullet_world(s)
            }
        }
    }
    fn relax(&self, joint: usize) {
        if joint < self.joints() {
            unsafe {
                ffi::skeleton_set_gf_strength(
                    self.rig.add(RIGGED_OBJECT_SKELETON),
                    self.joints.get(joint as u64),
                    0.,
                );
            }
        }
    }
    fn reset(&self) {
        unsafe { ffi::animation_client_reset(self.rig.add(RIGGED_OBJECT_ANIM_CLIENT)) }
    }
    fn set_animated(&self, value: bool) {
        unsafe {
            *self.rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>() = value;
            if !value {
                *self
                    .rig
                    .add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME)
                    .cast::<bool>() = true
            }
        }
    }
    fn twist(&self) {
        unsafe { ffi::skeleton_update_twist_bones(self.rig.add(RIGGED_OBJECT_SKELETON), true) }
    }
    fn draw(&self) -> i32 {
        crate::random::pose_rand()
    }
}

pub(super) unsafe fn activate(rig: Ptr, refresh: bool) {
    unsafe {
        let animated = *rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>();
        let (period, elapsed) = if refresh {
            (0, 0)
        } else {
            (
                ffi::rigged_object_get_time_between_last_two_anim_updates(rig),
                ffi::rigged_object_get_time_since_last_anim_update(rig),
            )
        };
        transition::activate(&rig_view(rig), animated, refresh, period, elapsed);
    }
}

pub(super) unsafe fn damp(rig: Ptr, amount: f32) {
    unsafe { transition::damping(&rig_view(rig), amount) }
}
pub(super) unsafe fn recover(rig: Ptr) {
    unsafe {
        let until = rig
            .add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>();
        *until = transition::recover(
            &rig_view(rig),
            *rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>(),
            *rig.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>(),
            *until,
        );
    }
}

pub(super) unsafe fn drive(rig: Ptr) {
    unsafe {
        let frame = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        transition::drive(
            &rig_view(rig),
            frame.read_slice(),
            *rig.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>(),
            *ffi::global_animation_config()
                .add(ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION)
                .cast::<bool>(),
        );
    }
}
