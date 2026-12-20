//! Props bound to a rig use the same weighted links on screen and in the
//! world. The fixed pass reads Bullet's current pose without camera time,
//! visibility culling, breathing offsets or the display interpolation clock.
use super::*;
use crate::main::scenegraph::placements;
use crate::movement::Vec3;
use crate::rig::draw::{self, Mount};
use std::cell::Cell;
thread_local! {
    static SCRATCH: Cell<Vec<BoneTransform>> = const { Cell::new(Vec::new()) };
}

pub(crate) unsafe fn follow(rig: Ptr) {
    unsafe {
        if rig.is_null()
            || view::elements::<312>(rig.add(RIGGED_OBJECT_CHILDREN)).is_empty()
            || *rig.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>()
        {
            return;
        }
        if let Some(pose) = fixed_pose(rig) {
            apply(rig, Some(&pose));
            SCRATCH.set(pose);
        }
    }
}

unsafe fn fixed_pose(rig: Ptr) -> Option<Vec<BoneTransform>> {
    unsafe {
        let scale = *rig.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>();
        let bones =
            view::elements::<112>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES));
        if bones.is_empty() || scale == 0.0 {
            return None;
        }
        let mut pose = SCRATCH.take();
        pose.resize(bones.len() as usize, BoneTransform::IDENTITY);
        for (i, target) in pose.iter_mut().enumerate() {
            let bone = bones.get(i as u64);
            let body = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            if body.is_null() {
                *target = BoneTransform::IDENTITY;
                continue;
            }
            let transform = body.add(BULLET_OBJECT_TRANSFORM);
            let mut rotation = [0f32; 16];
            let mut offset = Vec3::ZERO;
            ffi::mat4_get_rotation_part(rotation.as_mut_ptr().cast(), transform);
            ffi::mat4_get_translation_part(transform).store((&raw mut offset).cast());
            let bound = display::bind(bone, scale, &rotation, offset);
            *target = BoneTransform::from_matrix(&bound);
        }
        Some(pose)
    }
}

unsafe fn links(attached: Ptr) -> [Mount; 4] {
    unsafe {
        // Empty attachment slots only initialize the weight. Never
        // pass uninitialized bone IDs or matrices into the reducer.
        std::array::from_fn(|i| {
            let slot = attached.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS + i * 72);
            let weight = slot.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>().read();
            if weight == 0 {
                return Mount::default();
            }
            Mount {
                bone: slot.add(BONE_CONNECT_BONE_ID).cast::<i32>().read(),
                weight,
                relative: slot.add(BONE_CONNECT_RELATIVE).cast::<[f32; 16]>().read(),
            }
        })
    }
}

/// The very first transform matters. SetRotation retains tiny changes, so
/// even a single display-derived starting rotation can survive subsequent
/// fixed updates until the wearer starts moving.
pub(crate) unsafe fn fit_mount(rig: Ptr, attached: Ptr) -> Option<[f32; 16]> {
    unsafe {
        let pose = fixed_pose(rig)?;
        let links = links(attached);
        let valid = links
            .iter()
            .all(|m| m.weight == 0 || (m.bone as usize) < pose.len());
        let placement = valid.then(|| draw::mount(&pose, &links));
        SCRATCH.set(pose);
        placement
    }
}

pub(super) unsafe fn apply(rig: Ptr, fixed: Option<&[BoneTransform]>) {
    unsafe {
        let display = fixed.is_none();
        let children = || view::elements::<312>(rig.add(RIGGED_OBJECT_CHILDREN));
        for i in 0..children().len() {
            let children = children();
            if i >= children.len() {
                break;
            }
            let attached = children.get(i);
            let object = attached
                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                .cast::<Ptr>()
                .read();
            if object.is_null() {
                continue;
            }
            if display {
                let scene = rig.add(OBJECT_SCENEGRAPH).cast::<Ptr>().read();
                if ffi::is_being_moved(
                    scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
                    object,
                ) && ffi::object_selected(object) != 0
                {
                    continue;
                }
            }
            let links = links(attached);
            let poses = fixed.unwrap_or_else(|| {
                view::elements::<28>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS))
                    .read_slice::<BoneTransform>()
            });
            let mut total = draw::mount(poses, &links);
            let matrix = total.as_mut_ptr().cast();
            let mut t = [0f32; 3];
            let mut r = [0f32; 4];
            let mut rot = [0f32; 16];
            let pos = t.as_mut_ptr().cast();
            let quat = r.as_mut_ptr().cast();
            ffi::mat4_get_translation_part(matrix).store(pos);
            ffi::mat4_get_rotation_part(rot.as_mut_ptr().cast(), matrix);
            ffi::quaternion_from_mat4(quat, rot.as_mut_ptr().cast());
            if display && placements::fixed_mounts() {
                placements::preview(object, pos, quat);
            } else {
                ffi::object_set_translation(object, pos);
                ffi::object_set_rotation(object, quat);
            }
        }
    }
}
