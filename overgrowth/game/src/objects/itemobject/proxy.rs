// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Interpolate a loose item as a one-bone snapshot. The moment a character
//! takes it, drop the buffer, including the velocity estimate from the floor.
use super::*;
use crate::movement::rotation::matrix_from_quaternion;
use crate::snapshot::{self, Bone, Root, View, buffer::Buffer};

unsafe fn loose(item: Ptr) -> bool {
    unsafe {
        if item_object_is_held(item) || item_object_stuck_in_whom(item) != -1 {
            ffi::buffer_clear(item.add(ITEM_OBJECT_NETWORK_ITEM_BUFFER));
            item.add(ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME)
                .cast::<bool>()
                .write(false);
            return false;
        }
        true
    }
}

unsafe fn now() -> f64 {
    unsafe { f64::from(ffi::timer_get_wall_time(ffi::global_game_timer())) * 1000. }
}

pub(super) unsafe fn receive(item: Ptr, time: f32, transform: &Matrix) {
    unsafe {
        if !loose(item) {
            return;
        }
        let previous = item.add(ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME).cast::<bool>();
        let last_ms = item.add(ITEM_OBJECT_NETWORK_ITEM_LAST_SRC).cast::<u32>();
        let last_position = item
            .add(ITEM_OBJECT_NETWORK_ITEM_LAST_POSITION)
            .cast::<Vec3>();
        let prior = previous
            .read()
            .then(|| (last_ms.read(), last_position.read()));
        let Some(motion::Sample {
            stamp,
            position,
            velocity,
            rotation,
        }) = motion::snapshot(time, transform, prior)
        else {
            return;
        };
        let bones = [Bone {
            translation: position,
            rotation,
            ..Bone::default()
        }];
        let pose = View {
            root: Root {
                src_ms: stamp,
                position,
                velocity,
                ..Root::default()
            },
            bones: &bones,
            morphs: &[],
        };
        if !snapshot::finite(&pose) {
            return;
        }
        let buffer = item.add(ITEM_OBJECT_NETWORK_ITEM_BUFFER).cast::<Buffer>();
        (*buffer).push(&pose, now());
        last_ms.write(stamp);
        last_position.write(position);
        previous.write(true);
    }
}

pub(super) unsafe fn update(item: Ptr) {
    unsafe {
        if !loose(item) {
            return;
        }
        let buffer = item.add(ITEM_OBJECT_NETWORK_ITEM_BUFFER).cast::<Buffer>();
        let mut scratch = [Bone::default(); 1];
        let Some(pose) = (*buffer).sample(now(), &mut scratch) else {
            return;
        };
        let Some(bone) = pose.bones.first() else {
            return;
        };
        let rotation = matrix_from_quaternion(bone.rotation);
        let target = item.add(ITEM_OBJECT_TRANSFORM).cast::<Matrix>();
        let mut transform = target.read();
        // SetRotationPart and SetTranslationPart preserve the bottom row.
        for i in [0, 4, 8] {
            transform[i..i + 3].copy_from_slice(&rotation[i..i + 3]);
        }
        let Vec3(x, y, z) = pose.root.position;
        transform[12..15].copy_from_slice(&[x, y, z]);
        target.write(transform);
        // Pickups and collisions query the physics body. Keep it at the
        // sampled location, undoing the display offset applied by Draw.
        let body = item.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>().read();
        if !body.is_null() {
            let mut world = [0.; 16];
            motion::transform(
                &transform,
                &*item.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET).cast(),
                true,
                &mut world,
            );
            item.add(ITEM_OBJECT_USING_PHYSICS)
                .cast::<bool>()
                .write(false);
            ffi::bullet_object_set_transform_2(body, world.as_mut_ptr().cast());
            let mut zero = Vec3::ZERO;
            ffi::bullet_object_set_linear_velocity(body, (&raw mut zero).cast());
            ffi::bullet_object_set_angular_velocity(body, (&raw mut zero).cast());
            ffi::bullet_object_sleep(body);
            ffi::bullet_object_update_transform(body);
        }
    }
}
