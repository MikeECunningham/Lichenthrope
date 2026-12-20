//! Physical pose exchange at an ownership boundary. The display transform
//! includes inflation. The transform for carried objects must not.
use super::*;
use crate::movement::{BoneTransform, Vec3};
use crate::network_rig;
use crate::objects::riggedobject::network_matrix;
use crate::snapshot::{self, Morph, frame};

type Matrix = [f32; 16];

pub(super) unsafe fn capture(this: Ptr, out: Ptr, with_morphs: bool) {
    unsafe {
        let rig = movement_object_rigged_object(this);
        let mut root = frame::root(out);
        root.id = ffi::online_get_original_id(ffi::online_instance(), ffi::object_get_id(this));
        root.skeleton = rig
            .add(RIGGED_OBJECT_NETWORK_SKELETON_ID)
            .cast::<u32>()
            .read();
        root.position = this.add(MOVEMENT_OBJECT_POSITION).cast::<Vec3>().read();
        root.velocity = this.add(MOVEMENT_OBJECT_VELOCITY).cast::<Vec3>().read();
        movement_object_get_facing(this).store((&raw mut root.facing).cast());
        frame::apply(out, root);
        let physical =
            view::elements::<112>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES));
        let bones = frame::resize(out, physical.len() as usize);
        for (i, bone) in bones.iter_mut().enumerate() {
            let p = physical.get(i as u64);
            let body = p.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            let transform = if body.is_null() {
                None
            } else {
                Some(&*body.add(BULLET_OBJECT_TRANSFORM).cast::<Matrix>())
            };
            network_rig::capture(
                transform,
                p.add(PHYSICS_BONE_DISPLAY_SCALE).cast::<f32>().read(),
                bone,
            );
        }

        // Capture may enter AngelScript. Reacquire the rig afterwards.
        vitals::capture(this, out.add(FRAME_VITALS));
        let rig = movement_object_rigged_object(this);
        let morphs = view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS));
        let n = if with_morphs {
            morphs.len().min(snapshot::MAX_MORPHS as u64)
        } else {
            0
        };
        out.add(FRAME_HAS_MORPHS).write(u8::from(n != 0));
        let target = out.add(frame::MORPHS_AT);
        frame::MORPHS.resize(target, n);
        let records = view::elements::<12>(target);
        for i in 0..n {
            let m = morphs.get(i);
            records.get(i).cast::<Morph>().write(Morph {
                index: i as u8,
                display: m.add(MORPH_TARGET_DISP_WEIGHT).cast::<f32>().read(),
                modifier: m.add(MORPH_TARGET_MOD_WEIGHT).cast::<f32>().read(),
            });
        }
    }
}

unsafe fn pose_rig(this: Ptr, bones: &[snapshot::Bone], physics: bool) {
    unsafe {
        let rig = movement_object_rigged_object(this);
        let physical =
            view::elements::<112>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES));
        if bones.len() != physical.len() as usize {
            return;
        }
        let controlled = this.add(MOVEMENT_OBJECT_CONTROLLED).read() != 0;
        let matrices = rig.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES);
        ffi::vector_resize_2(matrices, physical.len());
        let skin = view::elements::<64>(matrices);
        let attachments = view::elements::<28>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS));
        for (i, bone) in bones.iter().enumerate() {
            let i = i as u64;
            let local = physical.get(i);
            let body = local.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            let com = if body.is_null() {
                None
            } else {
                Some(&*body.add(BULLET_OBJECT_COM_OFFSET).cast::<Vec3>())
            };
            let mut world = [0.0; 16];
            let scale = network_rig::proxy_bone(
                bone,
                controlled,
                local.add(PHYSICS_BONE_DISPLAY_SCALE).cast::<f32>().read(),
                com,
                &mut world,
            );
            let display =
                network_matrix(rig, local, &bone.rotation, &bone.translation, scale, false);
            skin.get(i).cast::<Matrix>().write(display);
            if i < attachments.len() {
                let unscaled =
                    network_matrix(rig, local, &bone.rotation, &bone.translation, 1.0, true);
                attachments
                    .get(i)
                    .cast::<BoneTransform>()
                    .write(BoneTransform::from_matrix(&unscaled));
            }
            if physics && !body.is_null() {
                ffi::bullet_object_set_transform(body, world.as_mut_ptr().cast());
                ffi::bullet_object_update_transform(body);
            }
        }
        if physics {
            ffi::rigged_object_update_collision_objects(rig);
            ffi::rigged_object_network_update_attached_items(rig);
        }
    }
}

pub(super) unsafe fn apply(this: Ptr, pose: Ptr) {
    unsafe { apply_view(this, &frame::borrow(pose)) }
}

pub(super) unsafe fn display(this: Ptr, now: f64) {
    unsafe {
        let buffer = this
            .add(MOVEMENT_OBJECT_NET_BUFFER)
            .cast::<snapshot::buffer::Buffer>();
        let mut scratch = [snapshot::Bone::default(); snapshot::MAX_BONES];
        if let Some(bones) = (*buffer).display(now, &mut scratch) {
            pose_rig(this, bones, false);
        }
    }
}

pub(super) unsafe fn apply_view(this: Ptr, view: &snapshot::View) {
    unsafe {
        this.add(MOVEMENT_OBJECT_POSITION)
            .cast::<Vec3>()
            .write(view.root.position);
        this.add(MOVEMENT_OBJECT_VELOCITY)
            .cast::<Vec3>()
            .write(view.root.velocity);
        let forward = this.add(MOVEMENT_OBJECT_FACING).cast::<Vec3>();
        let mut facing = forward.read();
        let rotate = network_rig::proxy_facing(&view.root.facing, &mut facing);
        forward.write(facing);
        if rotate {
            movement_object_set_rotation_from_facing(this, facing.into());
        }
        pose_rig(this, view.bones, true);
        let sphere = this.add(MOVEMENT_OBJECT_CHAR_SPHERE).cast::<Ptr>().read();
        ffi::bullet_object_set_position(sphere, this.add(MOVEMENT_OBJECT_POSITION));
        let body = sphere.add(BULLET_OBJECT_BODY).cast::<Ptr>().read();
        ffi::bt_collision_object_set_interpolation_world_transform(
            body,
            ffi::bt_collision_object_get_world_transform(body),
        );
        ffi::bullet_object_update_transform(sphere);
    }
}
