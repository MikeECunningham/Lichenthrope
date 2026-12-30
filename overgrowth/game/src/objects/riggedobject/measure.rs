//! Borrow one pose at a time. No physics body or vector reference survives
//! a script hook or scene update.
//! Derived from Objects/riggedobject.cpp, Wolfire Games LLC, Apache-2.0.
use super::*;
use crate::movement::{Quaternion, Vec3};
use crate::physics::bulletobject as body;
use crate::physics::bulletworld::BULLET_OBJECT_LINKED;
use crate::ragdoll;
use crate::view::vector::bits;
pub(crate) mod checkpoint;

unsafe fn bones(rig: Ptr) -> view::Elements<112> {
    unsafe { view::elements(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES)) }
}

unsafe fn handle(bone: Ptr) -> Ptr {
    unsafe { bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read() }
}

unsafe fn physical(rig: Ptr) -> impl Iterator<Item = (u64, Ptr, Ptr)> {
    unsafe {
        let source = bones(rig);
        (0..source.len()).filter_map(move |i| {
            let bone = source.get(i);
            let b = handle(bone);
            (!b.is_null()).then_some((i, bone, b))
        })
    }
}

unsafe fn position(b: Ptr) -> Vec3 {
    unsafe { body::bullet_object_get_position(b).into() }
}

/// Move the previous animation sample with a parked character. Otherwise the
/// first pose after deployment turns the spawn distance into ragdoll velocity.
/// The caller owns this inactive character until the enable callback runs.
pub(crate) unsafe fn place_staged_pose(rig: Ptr, offset: Vec3) {
    unsafe {
        if rig.is_null() || rig.add(RIGGED_OBJECT_ANIMATED).read() == 0 {
            return;
        }
        for (_, _, b) in physical(rig) {
            let mut origin = position(b) + offset;
            body::bullet_object_set_position(b, (&raw mut origin).cast());
            body::bullet_object_fix_discontinuity(b);
        }
    }
}

pub(super) unsafe fn average_position(rig: Ptr) -> Vec3 {
    // Display positions include detached bodies.
    unsafe { ragdoll::position(physical(rig).map(|(_, _, b)| position(b))) }
}

pub(super) unsafe fn average_velocity<const ANGULAR: bool>(rig: Ptr) -> Vec3 {
    unsafe {
        let samples = physical(rig).filter_map(|(_, _, b)| {
            if b.add(BULLET_OBJECT_LINKED).read() == 0 {
                return None;
            }
            let v = if ANGULAR {
                body::bullet_object_get_angular_velocity(b)
            } else {
                body::bullet_object_get_linear_velocity(b)
            };
            Some((v.into(), body::bullet_object_get_mass(b)))
        });
        ragdoll::weighted_mean(samples, false)
    }
}

pub(super) unsafe fn average_rotation(rig: Ptr) -> Quaternion {
    unsafe {
        ragdoll::rotation(physical(rig).map(|(_, bone, b)| {
            let mut rotation = [0.0f32; 16];
            let mut inverse = [0.0f32; 16];
            let mut relative = [0.0f32; 16];
            body::bullet_object_get_rotation(rotation.as_mut_ptr().cast(), b);
            ffi::invert(
                inverse.as_mut_ptr().cast(),
                bone.add(PHYSICS_BONE_INITIAL_ROTATION),
            );
            ffi::mat4_star(
                relative.as_mut_ptr().cast(),
                rotation.as_mut_ptr().cast(),
                inverse.as_mut_ptr().cast(),
            );
            (relative, body::bullet_object_get_mass(b))
        }))
    }
}

pub(super) unsafe fn center(rig: Ptr) -> view::Components<3> {
    unsafe {
        let frame = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES))
            .read_slice::<BoneTransform>();
        let skeleton = view::elements::<24>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES));
        let count = bones(rig).len().min(skeleton.len());
        let samples = frame.iter().take(count as usize).enumerate().map(|(i, t)| {
            let mass = skeleton.get(i as u64).add(BONE_MASS).cast::<f32>().read();
            (t.origin, mass)
        });
        let Vec3(x, y, z) = ragdoll::weighted_mean(samples, true);
        view::Components([x, y, z])
    }
}

pub(super) unsafe fn force(rig: Ptr, force: Ptr, point: Ptr, line: Ptr) {
    unsafe {
        let fixed = rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ);
        let len = bits::size(fixed);
        let samples = physical(rig).filter_map(|(i, _, b)| {
            if i >= len || bits::value(fixed, i) {
                return None;
            }
            Some((b, position(b), body::bullet_object_get_mass(b)))
        });
        ragdoll::distribute(
            samples,
            force.cast::<Vec3>().read(),
            point.cast::<Vec3>().read(),
            line.cast::<Vec3>().as_ref().copied(),
            |b, mut f| {
                let mut p = position(b);
                body::bullet_object_apply_force_at_world_point(
                    b,
                    (&raw mut p).cast(),
                    (&raw mut f).cast(),
                );
            },
        );
    }
}

pub(super) unsafe fn joints(rig: Ptr, strength: f32) {
    unsafe {
        let skeleton = rig.add(RIGGED_OBJECT_SKELETON);
        let bodies = bones(rig);
        let joints = view::elements::<112>(skeleton.add(SKELETON_PHYSICS_JOINTS));
        let frame = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        let weights = view::elements::<4>(
            rig.add(RIGGED_OBJECT_POSE_OUTPUT)
                .add(ANIM_OUTPUT_PHYSICS_WEIGHTS),
        )
        .read_slice::<f32>();
        let set = |joint, amount| ffi::skeleton_set_gf_strength(skeleton, joint, amount);
        ragdoll::joints(
            (0..bodies.len()).map(|i| handle(bodies.get(i))),
            (0..joints.len()).map(|i| joints.get(i)),
            |&joint| joint.add(PHYSICS_JOINT_BT_BONE).cast::<[Ptr; 2]>().read(),
            frame.len() as usize,
            weights,
            strength,
            set,
        );
    }
}
