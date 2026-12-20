//! Graphics/skeleton from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: skeleton.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/skeleton.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view};

const PAIR_SECOND: usize = 32;
const PAIR_FIRST: usize = 0;
const SIMPLE_IK_BONE_BONE_ID: usize = 0;
const SIMPLE_IK_BONE_CHAIN_LENGTH: usize = 4;
const SKELETON_BONES: usize = 184;
const SELECTED_JOINT_BONES: usize = 0;
const BONE_POINTS: usize = 0;
const SKELETON_PARENTS: usize = 88;
const SKELETON_POINTS: usize = 160;
const SKELETON_BULLET_WORLD: usize = 0;
const SKELETON_PHYSICS_JOINTS: usize = 136;
const PHYSICS_JOINT_TYPE: usize = 0;
const PHYSICS_JOINT_ANCHOR: usize = 100;
const PHYSICS_JOINT_BT_JOINT: usize = 8;
const PHYSICS_JOINT_FIXED_JOINT: usize = 16;
const PHYSICS_JOINT_BT_BONE: usize = 32;
const PHYSICS_JOINT_STOP_ANGLE: usize = 48;
const PHYSICS_JOINT_INITIAL_AXIS: usize = 76;
const SKELETON_SIMPLE_IK_BONES: usize = 272;
const SKELETON_SKELETON_ASSET_REF: usize = 344;
const SKELETON_FILE_DATA_SYMMETRY: usize = 296;
const FZX_ASSET_OBJECTS: usize = 56;
const SKELETON_FILE_DATA_OLD_MODEL_CENTER: usize = 320;
const FZX_OBJECT_SCALE: usize = 44;
const FZX_OBJECT_LOCATION: usize = 32;
const FZX_OBJECT_ROTATION: usize = 56;
const FZX_OBJECT_LABEL: usize = 0;
const SKELETON_CHILD_SHAPES: usize = 56;
const SKELETON_PHYSICS_BONES: usize = 112;
const PHYSICS_BONE_BULLET_OBJECT: usize = 8;
const PHYSICS_BONE_PHYSICS_MASS: usize = 104;
const BULLET_OBJECT_COLOR: usize = 216;
const BULLET_OBJECT_COM_OFFSET: usize = 188;
const PHYSICS_BONE_BONE: usize = 0;
const PHYSICS_BONE_INITIAL_POSITION: usize = 28;
const PHYSICS_BONE_INITIAL_ROTATION: usize = 40;
const SKELETON_NULL_CONSTRAINTS: usize = 208;
const BULLET_OBJECT_COLLISION_GROUP: usize = 200;
const BULLET_OBJECT_COLLISION_FLAGS: usize = 202;
const SKELETON_FIXED_OBJ: usize = 304;
const SKELETON_HAS_VERTS_ASSIGNED: usize = 232;
const PHYSICS_JOINT_FIXED_JOINT_ENABLED: usize = 24;
const PHYSICS_JOINT_INITIAL_ANGLE: usize = 72;
const SKELETON_PHYS_ID: usize = 8;
const SKELETON_FILE_DATA_HIER_PARENTS: usize = 48;
const SKELETON_FILE_DATA_MODEL_BONE_IDS: usize = 272;
const SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS: usize = 248;
const SKELETON_FILE_DATA_JOINTS: usize = 192;
const JOINT_DATA_TYPE: usize = 0;
const JOINT_DATA_BONE_ID: usize = 4;
const BONE_MASS: usize = 8;
const SKELETON_FILE_DATA_RIGGING_STAGE: usize = 332;
const SKELETON_FILE_DATA_POINTS: usize = 0;
const SKELETON_FILE_DATA_BONE_ENDS: usize = 24;
const SKELETON_FILE_DATA_BONE_MASS: usize = 120;
const SKELETON_FILE_DATA_BONE_COM: usize = 144;
const BONE_CENTER_OF_MASS: usize = 12;
const SKELETON_FILE_DATA_SIMPLE_IK_BONES: usize = 216;
const SKELETON_COL_BULLET_WORLD: usize = 80;
const JOINT_DATA_AXIS: usize = 36;
const JOINT_DATA_STOP_ANGLE: usize = 12;
const PHYSICS_JOINT_INITIAL_AXIS2: usize = 88;
const PHYSICS_BONE_COL_BULLET_OBJECT: usize = 16;
const MODEL_FACES: usize = 200;
const MODEL_VERTICES: usize = 8;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const SPHERE_COLLISION_ADJUSTED_POSITION: usize = 16;
const SWEPT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION: usize = 52;
const SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO: usize = 40;
const RAY_CONTACT_INFO_OBJECT: usize = 0;
const RAY_CONTACT_INFO_POINT: usize = 8;
const HINGE_JOINT: u32 = 1u32;
const BW_NO_DYNAMIC_COLLISIONS: u32 = 2u32;
const BW_NO_STATIC_COLLISIONS: u32 = 1u32;
const BALL_JOINT: u32 = 3u32;
const ROTATION_JOINT: u32 = 0u32;
const FIXED_JOINT: u32 = 2u32;
const CONTROL_JOINTS: i32 = 1i32;
const HINGE_JOINT_2: u32 = 0u32;
const AMOTOR_JOINT: u32 = 1u32;
const WARNING: u32 = 8u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const MDL_SIMPLE: u32 = 2u32;
const INFO: u32 = 4u32;

// LabelFromBone
pub(crate) unsafe fn label_from_bone(
    output: Ptr,
    bone: i32,
    simple_ik_bones: Ptr,
    parents: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = simple_ik_bones;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::sherwood_v3_table_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::sherwood_v3_table_end(dst, range1);
            });
            while ffi::ska_detailv3_different(begin1, end1) {
                {
                    let simple_ik_bone: Ptr = ffi::templated_iterator_star(begin1);
                    {
                        let ik_bone: Ptr = simple_ik_bone.add(PAIR_SECOND);
                        let label: Ptr = view::characters(simple_ik_bone.add(PAIR_FIRST)).first;
                        let mut curr_bone: i32 = *ik_bone.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>();
                        {
                            let mut i: i32 = 0i32;
                            'cycle_2: while i < *ik_bone
                                .add(SIMPLE_IK_BONE_CHAIN_LENGTH)
                                .cast::<i32>()
                            {
                                {
                                    if curr_bone == bone {
                                        let buf_size: i32 = 256i32;
                                        let temp_2_storage =
                                            std::pin::pin!(Storage::<256>::new(None));
                                        let temp_2 = temp_2_storage.zeroed();
                                        ffi::snprintf(
                                            temp_2,
                                            buf_size as u64,
                                            c_text(c"%s%d"),
                                            label,
                                            i,
                                        );
                                        ffi::init_basic_string(output, temp_2);
                                        return output;
                                    }
                                    curr_bone = *(view::elements::<4>(parents)
                                        .get(curr_bone as u64))
                                    .cast::<i32>();
                                    if curr_bone == 1i32.wrapping_neg() {
                                        break 'cycle_2;
                                    }
                                }
                                i = i.wrapping_add(1i32);
                            }
                        }
                    }
                }
                ffi::templated_iterator_next(begin1);
            }
        }
        ffi::init_basic_string(output, c_text(c"unknown_bone"));
        output
    }
}

// Skeleton::CreateHinge
pub(crate) unsafe extern "C" fn skeleton_create_hinge(
    this: Ptr,
    selected_joint: Ptr,
    force_axis: Ptr,
    initial_angle_ptr: Ptr,
) {
    unsafe {
        let Some(shared_point) = layout::anchor(this, selected_joint) else {
            return;
        };
        let selected_bullet_bones_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let selected_bullet_bones = selected_bullet_bones_storage.create(|dst| {
            ffi::init_vector(dst, 2i32 as u64);
        });
        ffi::skeleton_get_physics_objects_from_selected_joint(
            this,
            selected_bullet_bones,
            selected_joint,
        );
        ffi::skeleton_delete_joint_on_bones(this, selected_bullet_bones);
        let anchor_storage = std::pin::pin!(Storage::<12>::new(None));
        let anchor = anchor_storage.create(|dst| {
            copy_bytes(
                view::elements::<12>(this.add(SKELETON_POINTS)).get(shared_point),
                dst,
                12,
            );
        });
        let axis_storage = std::pin::pin!(Storage::<12>::new(None));
        let axis = axis_storage.create(|dst| {
            copy_bytes(force_axis, dst, 12);
        });
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(axis).0
                == view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .0
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_4.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(tmp_2.create(|dst| {
                                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                            }))
                            .sub(view::Components::<3>::load(anchor))
                            .store(dst);
                        }),
                    );
                }))
                .store(axis);
            }
        }
        let bt_joint: Ptr = ffi::bullet_world_add_hinge_joint(
            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            anchor,
            axis,
            0.0f32,
            (std::f64::consts::PI as f32) * 0.5f32,
            initial_angle_ptr,
        );
        let fixed_joint: Ptr = ffi::bullet_world_add_fixed_joint(
            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            anchor,
        );
        ffi::vector_resize(
            this.add(SKELETON_PHYSICS_JOINTS),
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).len())
                .wrapping_add(1i32 as u64),
        );
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_TYPE))
        .cast::<u32>() = HINGE_JOINT;
        view::Components::<3>::load(anchor).store(
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
                .add(PHYSICS_JOINT_ANCHOR),
        );
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_JOINT))
        .cast::<Ptr>() = bt_joint;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_FIXED_JOINT))
        .cast::<Ptr>() = fixed_joint;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>();
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .wrapping_add(8))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>();
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .cast::<f32>() = 0.0f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(4))
        .cast::<f32>() = (std::f64::consts::PI as f32) * 0.5f32;
        let rotation1_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation1 = rotation1_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            );
        });
        let rotation2_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation2 = rotation2_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            );
        });
        view::Components::<3>::load(axis).store(
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
                .add(PHYSICS_JOINT_INITIAL_AXIS),
        );
    }
}

mod assembly;
pub(crate) unsafe fn find_chain(s: Ptr, label: &[u8]) -> Option<crate::rig::Chain> {
    unsafe {
        let entry = view::flat::bone_pair(s.add(SKELETON_SIMPLE_IK_BONES), label)?;
        let info = entry.add(PAIR_SECOND);
        Some(crate::rig::Chain {
            tip: info.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>().read(),
            length: info.add(SIMPLE_IK_BONE_CHAIN_LENGTH).cast::<i32>().read(),
        })
    }
}

// Skeleton::CreatePhysicsSkeleton
pub(crate) unsafe extern "C" fn skeleton_create_physics_skeleton(
    this: Ptr,
    scale: f32,
    fzx_ref: Ptr,
) {
    unsafe { assembly::create(this, scale, fzx_ref) }
}

mod physical;

// Skeleton::SetGravity
pub(crate) unsafe extern "C" fn skeleton_set_gravity(this: Ptr, enable: bool) {
    unsafe { physical::gravity(this, enable) }
}

// Skeleton::LinkToBulletWorld
pub(crate) unsafe extern "C" fn skeleton_link_to_bullet_world(this: Ptr) {
    unsafe { physical::link(this, true) }
}

// Skeleton::UnlinkFromBulletWorld
pub(crate) unsafe extern "C" fn skeleton_unlink_from_bullet_world(this: Ptr) {
    unsafe { physical::link(this, false) }
}

// Skeleton::SetGFStrength
pub(crate) unsafe extern "C" fn skeleton_set_gf_strength(this: Ptr, joint: Ptr, strength: f32) {
    unsafe { physical::strength(this, joint, strength) }
}

// Skeleton::GetCenterOfMass
pub(crate) unsafe extern "C" fn skeleton_get_center_of_mass(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { physical::center(this).into() }
}

// Skeleton::AddNullConstraints
pub(crate) unsafe extern "C" fn skeleton_add_null_constraints(this: Ptr) {
    unsafe {
        physical::nulls(this);
    }
}
unsafe fn add_null(w: Ptr, s: Ptr, i: u64, j: u64) {
    unsafe {
        {
            let a: Ptr = view::elements::<112>(s.add(SKELETON_PHYSICS_BONES)).get(i);
            let b: Ptr = view::elements::<112>(s.add(SKELETON_PHYSICS_BONES)).get(j);
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back_2(
                    s.add(SKELETON_NULL_CONSTRAINTS),
                    tmp.put(ffi::bullet_world_add_null_constraint(
                        w,
                        *a.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                        *b.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                    )),
                );
            }
        }
    }
}

// Skeleton::ApplyJointRange
pub(crate) unsafe extern "C" fn skeleton_apply_joint_range(j: Ptr) {
    unsafe {
        let c = j.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>().read();
        if c.is_null() {
            return;
        }
        let stop = j.add(PHYSICS_JOINT_STOP_ANGLE);
        match j.add(PHYSICS_JOINT_TYPE).cast::<u32>().read() {
            HINGE_JOINT => {
                let angle = j.add(PHYSICS_JOINT_INITIAL_ANGLE).cast::<f32>().read();
                let (lo, hi) = crate::rig::hinge_limits(angle, stop.cast::<[f32; 2]>().read());
                ffi::bt_hinge_constraint_set_limit(c, lo, hi);
            }
            ROTATION_JOINT => {
                let (lo, hi) = crate::rig::rotation_limits(stop.cast::<[[f32; 2]; 3]>().read());
                #[repr(C, align(16))]
                struct Limit([f32; 4]);
                let mut lower = Limit([lo.0, lo.1, lo.2, 0.0]);
                let mut upper = Limit([hi.0, hi.1, hi.2, 0.0]);
                ffi::bt_generic6_dof_constraint_set_angular_lower_limit(c, (&raw mut lower).cast());
                ffi::bt_generic6_dof_constraint_set_angular_upper_limit(c, (&raw mut upper).cast());
            }
            _ => (),
        }
    }
}

// Skeleton::ReduceROM
pub(crate) unsafe extern "C" fn skeleton_reduce_rom(this: Ptr, amount: f32) {
    unsafe { physical::reduce(this, amount) }
}

// Skeleton::RefreshFixedJoints
pub(crate) unsafe extern "C" fn skeleton_refresh_fixed_joints(this: Ptr, mats: Ptr) {
    unsafe { physical::refresh(this, mats) }
}

// Skeleton::UpdateTwistBones
pub(crate) unsafe extern "C" fn skeleton_update_twist_bones(this: Ptr, update: bool) {
    unsafe { physical::twist(this, update) }
}

mod layout;

// Skeleton::Read
pub(crate) unsafe extern "C" fn skeleton_read(
    this: Ptr,
    path: Ptr,
    scale: f32,
    mass_scale: f32,
    fzx_ref: Ptr,
) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(SKELETON_SKELETON_ASSET_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                }),
            );
        }
        let data: Ptr =
            ffi::skeleton_asset_get_data(ffi::asset_ref_get(this.add(SKELETON_SKELETON_ASSET_REF)));
        let rigging_stage: i32 = *data.add(SKELETON_FILE_DATA_RIGGING_STAGE).cast::<i32>();
        // Load points
        let num_points: i32 =
            view::elements::<12>(data.add(SKELETON_FILE_DATA_POINTS)).len() as i32;
        {
            let mut i: i32 = 0i32;
            while i < num_points {
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::vector_push_back_3(
                            this.add(SKELETON_POINTS),
                            tmp_2.create(|dst| {
                                ffi::star(
                                    dst,
                                    view::elements::<12>(data.add(SKELETON_FILE_DATA_POINTS))
                                        .get(i as u64),
                                    scale,
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Load bones that connect points
        let num_bones: i32 = (view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_ENDS)).len())
            .wrapping_div(2i32 as u64) as i32;
        ffi::vector_resize_3(this.add(SKELETON_BONES), num_bones as u64);
        {
            let mut i_2: i32 = 0i32;
            while i_2 < num_bones {
                {
                    *((view::elements::<24>(this.add(SKELETON_BONES)).get(i_2 as u64))
                        .add(BONE_POINTS))
                    .cast::<i32>() = *(view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_ENDS))
                        .get(i_2.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                    .cast::<i32>();
                    *(((view::elements::<24>(this.add(SKELETON_BONES)).get(i_2 as u64))
                        .add(BONE_POINTS))
                    .wrapping_add(4))
                    .cast::<i32>() = *(view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_ENDS))
                        .get(i_2.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                    .cast::<i32>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Load mass of each bone
        if !(view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_MASS)).is_empty()) {
            {
                let mut i_3: i32 = 0i32;
                while i_3 < num_bones {
                    {
                        *((view::elements::<24>(this.add(SKELETON_BONES)).get(i_3 as u64))
                            .add(BONE_MASS))
                        .cast::<f32>() =
                            ((*(view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_MASS))
                                .get(i_3 as u64))
                            .cast::<f32>()
                                * mass_scale)
                                * mass_scale)
                                * mass_scale;
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
        }
        // Load center of mass for each bone
        if !(view::elements::<12>(data.add(SKELETON_FILE_DATA_BONE_COM)).is_empty()) {
            {
                let mut i_4: i32 = 0i32;
                while i_4 < num_bones {
                    {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::star(
                                    dst,
                                    view::elements::<12>(data.add(SKELETON_FILE_DATA_BONE_COM))
                                        .get(i_4 as u64),
                                    scale,
                                );
                            }))
                            .store(
                                (view::elements::<24>(this.add(SKELETON_BONES)).get(i_4 as u64))
                                    .add(BONE_CENTER_OF_MASS),
                            );
                        }
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
        }
        ffi::flat_hash_map_assign(
            this.add(SKELETON_SIMPLE_IK_BONES),
            data.add(SKELETON_FILE_DATA_SIMPLE_IK_BONES),
        );
        if rigging_stage == CONTROL_JOINTS {
            ffi::skeleton_physics_dispose(this);
            ffi::unique_ptr_reset(this.add(SKELETON_COL_BULLET_WORLD), ffi::new_bullet_world());
            ffi::bullet_world_init(ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)));
            ffi::vector_resize_4(
                this.add(SKELETON_PHYSICS_BONES),
                view::elements::<24>(this.add(SKELETON_BONES)).len(),
            );
            layout::load(this, data);
            ffi::skeleton_create_physics_skeleton(this, scale, fzx_ref);
            // Add joints
            let num_joints: i32 =
                view::elements::<48>(data.add(SKELETON_FILE_DATA_JOINTS)).len() as i32;
            {
                let mut i_5: i32 = 0i32;
                while i_5 < num_joints {
                    {
                        let joint: Ptr = view::elements::<48>(data.add(SKELETON_FILE_DATA_JOINTS))
                            .get(i_5 as u64);
                        let selected_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_selected_joint)));
                        let selected = selected_storage.create(|dst| {
                            ffi::init_selected_joint(dst);
                        });
                        if *joint.add(JOINT_DATA_BONE_ID).cast::<i32>()
                            != *joint.add(JOINT_DATA_BONE_ID).wrapping_add(4).cast::<i32>()
                        {
                            ffi::vector_push_back_4(
                                selected.add(SELECTED_JOINT_BONES),
                                joint.add(JOINT_DATA_BONE_ID),
                            );
                            ffi::vector_push_back_4(
                                selected.add(SELECTED_JOINT_BONES),
                                joint.add(JOINT_DATA_BONE_ID).wrapping_add(4),
                            );
                            let mut initial_angle: f32 = 0.0f32;
                            if *joint.add(JOINT_DATA_TYPE).cast::<i32>() == (HINGE_JOINT_2 as i32) {
                                ffi::skeleton_create_hinge(
                                    this,
                                    selected,
                                    joint.add(JOINT_DATA_AXIS),
                                    (&raw mut initial_angle).cast::<u8>(),
                                );
                            } else {
                                if *joint.add(JOINT_DATA_TYPE).cast::<i32>()
                                    == (AMOTOR_JOINT as i32)
                                {
                                    ffi::skeleton_create_rotational_constraint(this, selected);
                                } else {
                                    if *joint.add(JOINT_DATA_TYPE).cast::<i32>()
                                        == (FIXED_JOINT as i32)
                                    {
                                        ffi::skeleton_create_fixed(this, selected);
                                    }
                                }
                            }
                            let physics_joint: Ptr =
                                view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back();
                            *physics_joint.add(PHYSICS_JOINT_INITIAL_ANGLE).cast::<f32>() =
                                initial_angle;
                            *physics_joint.add(PHYSICS_JOINT_STOP_ANGLE).cast::<f32>() =
                                *joint.add(JOINT_DATA_STOP_ANGLE).cast::<f32>();
                            *physics_joint
                                .add(PHYSICS_JOINT_STOP_ANGLE)
                                .wrapping_add(4)
                                .cast::<f32>() = *joint
                                .add(JOINT_DATA_STOP_ANGLE)
                                .wrapping_add(4)
                                .cast::<f32>();
                            if *joint.add(JOINT_DATA_TYPE).cast::<i32>() == (AMOTOR_JOINT as i32) {
                                *physics_joint
                                    .add(PHYSICS_JOINT_STOP_ANGLE)
                                    .wrapping_add(8)
                                    .cast::<f32>() = *joint
                                    .add(JOINT_DATA_STOP_ANGLE)
                                    .wrapping_add(8)
                                    .cast::<f32>();
                                *physics_joint
                                    .add(PHYSICS_JOINT_STOP_ANGLE)
                                    .wrapping_add(12)
                                    .cast::<f32>() = *joint
                                    .add(JOINT_DATA_STOP_ANGLE)
                                    .wrapping_add(12)
                                    .cast::<f32>();
                                *physics_joint
                                    .add(PHYSICS_JOINT_STOP_ANGLE)
                                    .wrapping_add(16)
                                    .cast::<f32>() = *joint
                                    .add(JOINT_DATA_STOP_ANGLE)
                                    .wrapping_add(16)
                                    .cast::<f32>();
                                *physics_joint
                                    .add(PHYSICS_JOINT_STOP_ANGLE)
                                    .wrapping_add(20)
                                    .cast::<f32>() = *joint
                                    .add(JOINT_DATA_STOP_ANGLE)
                                    .wrapping_add(20)
                                    .cast::<f32>();
                            }
                            if *joint.add(JOINT_DATA_TYPE).cast::<i32>() != (FIXED_JOINT as i32) {
                                ffi::skeleton_apply_joint_range(physics_joint);
                            }
                        } else {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"rig.cpp", 612)
                                    .bytes(
                                        b"Error when setting up joints in skeleton from path \x22",
                                    )
                                    .text(path)
                                    .bytes(b"\x22, trying to create a joint between bone ")
                                    .number((joint.add(JOINT_DATA_BONE_ID)).cast::<i32>().read())
                                    .bytes(b" and itself.")
                                    .newline();
                            }
                        }
                    }
                    i_5 = i_5.wrapping_add(1i32);
                }
            }
        }
        physical::prune(this);
        // Add constraints that do nothing but prevent collision detection between bones
        // that start out overlapping
        ffi::skeleton_add_null_constraints(this);
        ffi::map_clear(this.add(SKELETON_PHYS_ID));
        {
            let mut i_6: u32 = 0i32 as u32;
            while (i_6 as u64) < view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).len() {
                {
                    *(ffi::map_at(
                        this.add(SKELETON_PHYS_ID),
                        (view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(i_6 as u64))
                            .add(PHYSICS_BONE_BULLET_OBJECT),
                    ))
                    .cast::<i32>() = i_6 as i32;
                }
                i_6 = i_6.wrapping_add(1u32);
            }
        }
        rigging_stage
    }
}

// Skeleton::CreateFixed
pub(crate) unsafe extern "C" fn skeleton_create_fixed(this: Ptr, selected_joint: Ptr) {
    unsafe {
        let selected_bullet_bones_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let selected_bullet_bones = selected_bullet_bones_storage.create(|dst| {
            ffi::init_vector(dst, 2i32 as u64);
        });
        ffi::skeleton_get_physics_objects_from_selected_joint(
            this,
            selected_bullet_bones,
            selected_joint,
        );
        {};
        ffi::skeleton_delete_joint_on_bones(this, selected_bullet_bones);
        let bt_joint: Ptr = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_add_fixed_joint(
                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
                *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
                tmp_4.create(|dst| {
                    ffi::star(
                        dst,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(tmp.create(|dst| {
                                ffi::bullet_object_get_position(
                                    *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64))
                                        .cast::<Ptr>(),
                                )
                                .store(dst);
                            }))
                            .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                ffi::bullet_object_get_position(
                                    *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64))
                                        .cast::<Ptr>(),
                                )
                                .store(dst);
                            })))
                            .store(dst);
                        }),
                        0.5f32,
                    );
                }),
            )
        };
        ffi::vector_resize(
            this.add(SKELETON_PHYSICS_JOINTS),
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).len())
                .wrapping_add(1i32 as u64),
        );
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_TYPE))
        .cast::<u32>() = FIXED_JOINT;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_JOINT))
        .cast::<Ptr>() = bt_joint;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_FIXED_JOINT))
        .cast::<Ptr>() = NULL;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>();
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .wrapping_add(8))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>();
    }
}

// Skeleton::CreateRotationalConstraint
pub(crate) unsafe extern "C" fn skeleton_create_rotational_constraint(
    this: Ptr,
    selected_joint: Ptr,
) {
    unsafe {
        let Some(shared_point) = layout::anchor(this, selected_joint) else {
            return;
        };
        let selected_bullet_bones_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let selected_bullet_bones = selected_bullet_bones_storage.create(|dst| {
            ffi::init_vector(dst, 2i32 as u64);
        });
        ffi::skeleton_get_physics_objects_from_selected_joint(
            this,
            selected_bullet_bones,
            selected_joint,
        );
        ffi::skeleton_delete_joint_on_bones(this, selected_bullet_bones);
        let anchor_storage = std::pin::pin!(Storage::<12>::new(None));
        let anchor = anchor_storage.create(|dst| {
            copy_bytes(
                view::elements::<12>(this.add(SKELETON_POINTS)).get(shared_point),
                dst,
                12,
            );
        });
        let bt_joint: Ptr = ffi::bullet_world_add_angle_constraints(
            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            anchor,
            (std::f64::consts::PI as f32) * 0.25f32,
        );
        let fixed_joint: Ptr = ffi::bullet_world_add_fixed_joint(
            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            anchor,
        );
        ffi::vector_resize(
            this.add(SKELETON_PHYSICS_JOINTS),
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).len())
                .wrapping_add(1i32 as u64),
        );
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_TYPE))
        .cast::<u32>() = ROTATION_JOINT;
        view::Components::<3>::load(anchor).store(
            (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
                .add(PHYSICS_JOINT_ANCHOR),
        );
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_JOINT))
        .cast::<Ptr>() = bt_joint;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_FIXED_JOINT))
        .cast::<Ptr>() = fixed_joint;
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>();
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_BT_BONE))
        .wrapping_add(8))
        .cast::<Ptr>() =
            *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>();
        *((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .cast::<f32>() = -(std::f64::consts::PI as f32) * 0.25f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(4))
        .cast::<f32>() = (std::f64::consts::PI as f32) * 0.25f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(8))
        .cast::<f32>() = -(std::f64::consts::PI as f32) * 0.25f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(12))
        .cast::<f32>() = (std::f64::consts::PI as f32) * 0.25f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(16))
        .cast::<f32>() = -(std::f64::consts::PI as f32) * 0.25f32;
        *(((view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
            .add(PHYSICS_JOINT_STOP_ANGLE))
        .wrapping_add(20))
        .cast::<f32>() = (std::f64::consts::PI as f32) * 0.25f32;
        let rotation1_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation1 = rotation1_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64)).cast::<Ptr>(),
            );
        });
        let rotation2_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation2 = rotation2_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64)).cast::<Ptr>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::bullet_world_get_d6_axis(
                    *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                    bt_joint,
                    0i32,
                )
                .store(dst);
            }))
            .store(
                (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
                    .add(PHYSICS_JOINT_INITIAL_AXIS),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::bullet_world_get_d6_axis(
                    *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                    bt_joint,
                    2i32,
                )
                .store(dst);
            }))
            .store(
                (view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).back())
                    .add(PHYSICS_JOINT_INITIAL_AXIS2),
            );
        }
    }
}

// Skeleton::DeleteJoint
pub(crate) unsafe extern "C" fn skeleton_delete_joint(this: Ptr, joint: Ptr) {
    unsafe {
        if !(*joint.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_joint(
                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                joint.add(PHYSICS_JOINT_BT_JOINT),
            );
        }
        if !(*joint.add(PHYSICS_JOINT_FIXED_JOINT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_joint(
                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                joint.add(PHYSICS_JOINT_FIXED_JOINT),
            );
        }
    }
}

// Skeleton::PhysicsDispose
pub(crate) unsafe extern "C" fn skeleton_physics_dispose(this: Ptr) {
    unsafe {
        // Remove child shapes
        {
            let range1: Ptr = this.add(SKELETON_CHILD_SHAPES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child_shape: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_bt_convex_shape(*child_shape.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_clear_2(this.add(SKELETON_CHILD_SHAPES));
        // Remove joints
        {
            let range1_2: Ptr = this.add(SKELETON_PHYSICS_JOINTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let joint: Ptr = view::cursor(begin1_2);
                    {
                        if !(*joint.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>()).is_null() {
                            ffi::bullet_world_remove_joint(
                                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                                joint.add(PHYSICS_JOINT_BT_JOINT),
                            );
                        }
                        if !(*joint.add(PHYSICS_JOINT_FIXED_JOINT).cast::<Ptr>()).is_null() {
                            ffi::bullet_world_remove_joint(
                                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                                joint.add(PHYSICS_JOINT_FIXED_JOINT),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_2, 112);
            }
        }
        ffi::vector_clear(this.add(SKELETON_PHYSICS_JOINTS));
        // Remove null constraints
        {
            let range1_3: Ptr = this.add(SKELETON_NULL_CONSTRAINTS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let null_constraint: Ptr = view::cursor(begin1_3);
                    {
                        ffi::bullet_world_remove_joint(
                            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                            null_constraint,
                        );
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        ffi::vector_clear_3(this.add(SKELETON_NULL_CONSTRAINTS));
        // Remove objects
        {
            let range1_4: Ptr = this.add(SKELETON_PHYSICS_BONES);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let physics_bone: Ptr = view::cursor(begin1_4);
                    {
                        ffi::bullet_world_remove_object(
                            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                            physics_bone.add(PHYSICS_BONE_BULLET_OBJECT),
                        );
                        ffi::bullet_world_remove_object(
                            ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
                            physics_bone.add(PHYSICS_BONE_COL_BULLET_OBJECT),
                        );
                    }
                }
                view::advance_cursor(begin1_4, 112);
            }
        }
        ffi::vector_clear_4(this.add(SKELETON_PHYSICS_BONES));
        // Remove local physics worlds
        if !(ffi::unique_ptr_get_2(this.add(SKELETON_COL_BULLET_WORLD))).is_null() {
            ffi::bullet_world_dispose(ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)));
            ffi::unique_ptr_reset(this.add(SKELETON_COL_BULLET_WORLD), NULL);
        }
    }
}

// Skeleton::Dispose
pub(crate) unsafe extern "C" fn skeleton_dispose(this: Ptr) {
    unsafe {
        ffi::vector_clear_5(this.add(SKELETON_POINTS));
        ffi::vector_clear_6(this.add(SKELETON_BONES));
        ffi::skeleton_physics_dispose(this);
    }
}

// Skeleton::SetBulletWorld
pub(crate) unsafe extern "C" fn skeleton_set_bullet_world(this: Ptr, bullet_world: Ptr) {
    unsafe {
        *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>() = bullet_world;
    }
}

// Skeleton::~Skeleton
pub(crate) unsafe extern "C" fn destroy_skeleton_skeleton(this: Ptr) {
    unsafe {
        // Dispose first removes live constraints, shapes and bodies.
        // Afterwards only the containers and the skeleton asset are owned.
        ffi::skeleton_dispose(this);
        lifetime::end(this);
    }
}

// Skeleton::GetPhysicsObjectsFromSelectedJoint
pub(crate) unsafe extern "C" fn skeleton_get_physics_objects_from_selected_joint(
    this: Ptr,
    selected_bullet_bones: Ptr,
    selected_joint: Ptr,
) {
    unsafe {
        let selection =
            view::elements::<4>(selected_joint.add(SELECTED_JOINT_BONES)).read_slice::<i32>();
        let [first, second, ..] = selection else {
            return;
        };
        let result = view::elements::<8>(selected_bullet_bones).write_slice::<Ptr>();
        let [a, b, ..] = result else { return };
        let bones = view::elements::<112>(this.add(SKELETON_PHYSICS_BONES));
        for i in 0..bones.len() {
            let bone = bones.get(i);
            let id = bone.add(PHYSICS_BONE_BONE).cast::<i32>().read();
            let body = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            if id == *first {
                *a = body
            }
            if id == *second {
                *b = body
            }
        }
    }
}

// Skeleton::DeleteJointOnBones
pub(crate) unsafe extern "C" fn skeleton_delete_joint_on_bones(
    this: Ptr,
    selected_bullet_bones: Ptr,
) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    iter,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter)
                    != view::cursor(tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<112>(this.add(SKELETON_PHYSICS_JOINTS)).last,
                        );
                    }))
            } {
                if ((*view::cursor(iter).add(PHYSICS_JOINT_BT_BONE).cast::<Ptr>()
                    == *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64))
                        .cast::<Ptr>())
                    && (*view::cursor(iter)
                        .add(PHYSICS_JOINT_BT_BONE)
                        .wrapping_add(8)
                        .cast::<Ptr>()
                        == *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64))
                            .cast::<Ptr>()))
                    || ((*view::cursor(iter)
                        .add(PHYSICS_JOINT_BT_BONE)
                        .wrapping_add(8)
                        .cast::<Ptr>()
                        == *(view::elements::<8>(selected_bullet_bones).get(0i32 as u64))
                            .cast::<Ptr>())
                        && (*view::cursor(iter).add(PHYSICS_JOINT_BT_BONE).cast::<Ptr>()
                            == *(view::elements::<8>(selected_bullet_bones).get(1i32 as u64))
                                .cast::<Ptr>()))
                {
                    ffi::skeleton_delete_joint(this, view::cursor(iter));
                    {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            iter,
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(SKELETON_PHYSICS_JOINTS),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator_2(dst, iter);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    view::advance_cursor(iter, 112);
                }
            }
        }
    }
}

// Skeleton::GetBoneMasses
pub(crate) unsafe extern "C" fn skeleton_get_bone_masses(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let bone_masses_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let bone_masses = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            bone_masses_storage.create(|dst| {
                ffi::init_vector_2(
                    dst,
                    view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).len(),
                    tmp.put(0.0f32),
                );
            })
        };
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<4>(bone_masses).len() {
                {
                    if !(*((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(i as u64))
                        .add(PHYSICS_BONE_BULLET_OBJECT))
                    .cast::<Ptr>())
                    .is_null()
                    {
                        *(view::elements::<4>(bone_masses).get(i as u64)).cast::<f32>() =
                            ffi::bullet_object_get_mass(
                                *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES))
                                    .get(i as u64))
                                .add(PHYSICS_BONE_BULLET_OBJECT))
                                .cast::<Ptr>(),
                            );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::init_vector_3(output, bone_masses);
        output
    }
}

// Skeleton::ShiftJoint
pub(crate) unsafe extern "C" fn skeleton_shift_joint(
    this: Ptr,
    joint: Ptr,
    obj_a: i32,
    obj_b: i32,
) {
    unsafe {
        if ((*joint.add(PHYSICS_JOINT_TYPE).cast::<u32>() as i32) != (HINGE_JOINT as i32))
            && ((*joint.add(PHYSICS_JOINT_TYPE).cast::<u32>() as i32) != (ROTATION_JOINT as i32))
        {
            return;
        }
        let mut bt_joint: Ptr = NULL;
        if (*joint.add(PHYSICS_JOINT_TYPE).cast::<u32>() as i32) == (HINGE_JOINT as i32) {
            bt_joint = ffi::bullet_world_add_hinge_joint(
                *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_a as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
                *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_b as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
                joint.add(PHYSICS_JOINT_ANCHOR),
                joint.add(PHYSICS_JOINT_INITIAL_AXIS),
                *joint.add(PHYSICS_JOINT_STOP_ANGLE).cast::<f32>(),
                *joint
                    .add(PHYSICS_JOINT_STOP_ANGLE)
                    .wrapping_add(4)
                    .cast::<f32>(),
                joint.add(PHYSICS_JOINT_INITIAL_ANGLE),
            );
        } else {
            if (*joint.add(PHYSICS_JOINT_TYPE).cast::<u32>() as i32) == (ROTATION_JOINT as i32) {
                bt_joint = ffi::bullet_world_add_angle_constraints(
                    *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                    *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_a as u64))
                        .add(PHYSICS_BONE_BULLET_OBJECT))
                    .cast::<Ptr>(),
                    *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_b as u64))
                        .add(PHYSICS_BONE_BULLET_OBJECT))
                    .cast::<Ptr>(),
                    joint.add(PHYSICS_JOINT_ANCHOR),
                    (std::f64::consts::PI as f32) * 0.25f32,
                );
            } else {
                // because above we returned if joint.type was not one of these two
                unreachable!("invalid fixed joint type");
            }
        }
        let fixed_joint: Ptr = ffi::bullet_world_add_fixed_joint(
            *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
            *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_a as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>(),
            *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_b as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>(),
            joint.add(PHYSICS_JOINT_ANCHOR),
        );
        ffi::skeleton_delete_joint(this, joint);
        *joint.add(PHYSICS_JOINT_BT_JOINT).cast::<Ptr>() = bt_joint;
        *joint.add(PHYSICS_JOINT_FIXED_JOINT).cast::<Ptr>() = fixed_joint;
        *joint.add(PHYSICS_JOINT_BT_BONE).cast::<Ptr>() =
            *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_a as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        *joint
            .add(PHYSICS_JOINT_BT_BONE)
            .wrapping_add(8)
            .cast::<Ptr>() = *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES))
            .get(obj_b as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        let rotation1_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation1 = rotation1_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_a as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        });
        let rotation2_storage = std::pin::pin!(Storage::<64>::new(None));
        let _rotation2 = rotation2_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(obj_b as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        });
        if (*joint.add(PHYSICS_JOINT_TYPE).cast::<u32>() as i32) == (ROTATION_JOINT as i32) {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::bullet_world_get_d6_axis(
                        *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                        bt_joint,
                        0i32,
                    )
                    .store(dst);
                }))
                .store(joint.add(PHYSICS_JOINT_INITIAL_AXIS));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_2.create(|dst| {
                    ffi::bullet_world_get_d6_axis(
                        *this.add(SKELETON_BULLET_WORLD).cast::<Ptr>(),
                        bt_joint,
                        2i32,
                    )
                    .store(dst);
                }))
                .store(joint.add(PHYSICS_JOINT_INITIAL_AXIS2));
            }
        }
    }
}

// Skeleton::AlternateHull
pub(crate) unsafe extern "C" fn skeleton_alternate_hull(
    this: Ptr,
    model_name: Ptr,
    old_center: Ptr,
    model_char_scale: f32,
) {
    unsafe {
        let alt_model_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let alt_model = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            alt_model_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    tmp.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            model_name,
                            0i32 as u64,
                            view::characters(model_name).len().wrapping_sub(4i32 as u64),
                        );
                    }),
                    c_text(c"_hulls.obj"),
                );
            })
        };
        if !(ffi::file_exists(
            view::characters(alt_model).first,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        )) {
            return;
        }
        let hull_id: i32 =
            ffi::models_load_model(ffi::models_instance(), alt_model, MDL_SIMPLE as i8);
        let hull_model: Ptr = ffi::models_get_model(ffi::models_instance(), hull_id);
        // Create map containing all the neighboring vertices for each vertex
        let vert_connections_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let vert_connections = vert_connections_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let mut index: u32 = 0i32 as u32;
        let mut tri_faces: Ptr = NULL;
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<4>(hull_model.add(MODEL_FACES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    tri_faces = view::elements::<4>(hull_model.add(MODEL_FACES)).get(index as u64);
                    {
                        let mut j: u32 = 0i32 as u32;
                        while j < (3i32 as u32) {
                            {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_5.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            ffi::map_at_2(
                                                vert_connections,
                                                tmp_3.put(
                                                    *(array_element::<4>(tri_faces, j as isize))
                                                        .cast::<u32>()
                                                        as i32,
                                                ),
                                            ),
                                            tmp_4.put(
                                                *(array_element::<4>(
                                                    tri_faces,
                                                    (j.wrapping_add(1i32 as u32))
                                                        .wrapping_rem(3i32 as u32)
                                                        as isize,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_8.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            ffi::map_at_2(
                                                vert_connections,
                                                tmp_6.put(
                                                    *(array_element::<4>(tri_faces, j as isize))
                                                        .cast::<u32>()
                                                        as i32,
                                                ),
                                            ),
                                            tmp_7.put(
                                                *(array_element::<4>(
                                                    tri_faces,
                                                    (j.wrapping_add(2i32 as u32))
                                                        .wrapping_rem(3i32 as u32)
                                                        as isize,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                            }
                            j = j.wrapping_add(1u32);
                        }
                    }
                    index = index.wrapping_add(3i32 as u32);
                }
                i = i.wrapping_add(1i32);
            }
        }
        // For each vertex, propagate group id to all connected vertices
        let groups_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let groups = groups_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        let vert_remap_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let vert_remap = vert_remap_storage.create(|dst| {
            ffi::init_vector_5(
                dst,
                (view::elements::<4>(hull_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let group_id_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let group_id = group_id_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        let verts_to_process_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let verts_to_process = verts_to_process_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        let mut the_label: i32 = 0i32;
        let mut remap_id: i32 = 0i32;
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 = (view::elements::<4>(hull_model.add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i_2 < len_2 {
                'body_3: {
                    if {
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different(
                            tmp_9.create(|dst| {
                                ffi::map_find(dst, group_id, (&raw mut i_2).cast::<u8>());
                            }),
                            tmp_10.create(|dst| {
                                ffi::map_end(dst, group_id);
                            }),
                        )
                    } {
                        break 'body_3;
                    }
                    remap_id = 0i32;
                    ffi::queue_push(verts_to_process, (&raw mut i_2).cast::<u8>());
                    while !ffi::queue_empty(verts_to_process) {
                        'body_4: {
                            let mut vert_id: i32 =
                                *ffi::queue_front(verts_to_process).cast::<i32>();
                            ffi::queue_pop(verts_to_process);
                            if {
                                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different(
                                    tmp_11.create(|dst| {
                                        ffi::map_find(
                                            dst,
                                            group_id,
                                            (&raw mut vert_id).cast::<u8>(),
                                        );
                                    }),
                                    tmp_12.create(|dst| {
                                        ffi::map_end(dst, group_id);
                                    }),
                                )
                            } {
                                break 'body_4;
                            }
                            {
                                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_14.create(|dst| {
                                    ffi::map_insert(
                                        dst,
                                        group_id,
                                        tmp_13.create(|dst| {
                                            ffi::init_pair(
                                                dst,
                                                (&raw mut vert_id).cast::<u8>(),
                                                (&raw mut the_label).cast::<u8>(),
                                            );
                                        }),
                                    );
                                });
                            }
                            ffi::vector_resize_5(groups, the_label.wrapping_add(1i32) as u64);
                            ffi::vector_push_back_4(
                                view::elements::<24>(groups).get(the_label as u64),
                                (&raw mut vert_id).cast::<u8>(),
                            );
                            *(view::elements::<4>(vert_remap).get(vert_id as u64)).cast::<i32>() =
                                remap_id;
                            remap_id = remap_id.wrapping_add(1i32);
                            let connections: Ptr =
                                ffi::map_at_3(vert_connections, (&raw mut vert_id).cast::<u8>());
                            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                            let iter = iter_storage.create(|dst| {
                                ffi::set_begin(dst, connections);
                            });
                            while {
                                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different_2(
                                    iter,
                                    tmp_15.create(|dst| {
                                        ffi::set_end(
                                            dst,
                                            ffi::map_at_3(
                                                vert_connections,
                                                (&raw mut vert_id).cast::<u8>(),
                                            ),
                                        );
                                    }),
                                )
                            } {
                                {
                                    ffi::queue_push(
                                        verts_to_process,
                                        ffi::rb_tree_const_iterator_star(iter),
                                    );
                                }
                                ffi::rb_tree_const_iterator_next(iter);
                            }
                        }
                    }
                    the_label = the_label.wrapping_add(1i32);
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Calculate the average position of each group
        let group_centers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let group_centers = group_centers_storage.create(|dst| {
            ffi::init_vector_6(dst, view::elements::<24>(groups).len());
        });
        {
            let mut i_3: u32 = 0i32 as u32;
            while (i_3 as u64) < view::elements::<24>(groups).len() {
                {
                    let group: Ptr = view::elements::<24>(groups).get(i_3 as u64);
                    let center_accum_storage = std::pin::pin!(Storage::<12>::new(None));
                    let center_accum = center_accum_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    });
                    {
                        let range2: Ptr = group;
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2).first);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2).last);
                        });
                        while view::cursor(begin2) != view::cursor(end2) {
                            {
                                let j_2: i32 = *view::cursor(begin2).cast::<i32>();
                                {
                                    let vert_index: i32 = j_2.wrapping_mul(3i32);
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                                        {
                                            let target = center_accum;
                                            view::Components::<3>::load(target)
                                                .add(view::Components::<3>::load(tmp_16.create(
                                                    |dst| {
                                                        (view::Components::<3>([
                                                            *(view::elements::<4>(
                                                                hull_model.add(MODEL_VERTICES),
                                                            )
                                                            .get(vert_index.wrapping_add(0i32)
                                                                as u64))
                                                            .cast::<f32>(),
                                                            *(view::elements::<4>(
                                                                hull_model.add(MODEL_VERTICES),
                                                            )
                                                            .get(vert_index.wrapping_add(1i32)
                                                                as u64))
                                                            .cast::<f32>(),
                                                            *(view::elements::<4>(
                                                                hull_model.add(MODEL_VERTICES),
                                                            )
                                                            .get(vert_index.wrapping_add(2i32)
                                                                as u64))
                                                            .cast::<f32>(),
                                                        ]))
                                                        .store(dst);
                                                    },
                                                )))
                                                .store(target)
                                        };
                                    }
                                }
                            }
                            view::advance_cursor(begin2, 4);
                        }
                    }
                    {
                        let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_17.create(|dst| {
                            ffi::div(dst, center_accum, view::elements::<4>(group).len() as f32);
                        }))
                        .store(view::elements::<12>(group_centers).get(i_3 as u64));
                    }
                    {
                        let target = view::elements::<12>(group_centers).get(i_3 as u64);
                        view::Components::<3>::load(target)
                            .sub(view::Components::<3>::load(old_center))
                            .store(target)
                    };
                    {
                        let target = view::elements::<12>(group_centers).get(i_3 as u64);
                        view::Components::<3>::load(target)
                            .mul(view::Components::<3>::splat(model_char_scale))
                            .store(target)
                    };
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
        let group_closest_bone_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let group_closest_bone = {
            let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
            group_closest_bone_storage.create(|dst| {
                ffi::init_vector_7(
                    dst,
                    view::elements::<24>(groups).len(),
                    tmp_18.put(1i32.wrapping_neg()),
                );
            })
        };
        let group_closest_dist_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let group_closest_dist = {
            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
            group_closest_dist_storage.create(|dst| {
                ffi::init_vector_2(dst, view::elements::<24>(groups).len(), tmp_19.put(0.0f32));
            })
        };
        {
            let mut i_4: u32 = 0i32 as u32;
            while (i_4 as u64) < view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).len() {
                'body_8: {
                    if {
                        let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::bit_reference_as_bool(tmp_20.create(|dst| {
                            ffi::vector_at_3(dst, this.add(SKELETON_FIXED_OBJ), i_4 as u64);
                        })) || !(ffi::bit_reference_as_bool(tmp_21.create(|dst| {
                            ffi::vector_at_3(
                                dst,
                                this.add(SKELETON_HAS_VERTS_ASSIGNED),
                                i_4 as u64,
                            );
                        })))
                    } {
                        break 'body_8;
                    }
                    let mut closest_group: i32 = 1i32.wrapping_neg();
                    let mut closest_dist: f32 = 0.0f32;
                    let mut dist: f32 = 0.0f32;
                    {
                        let mut j_3: u32 = 0i32 as u32;
                        while (j_3 as u64) < view::elements::<24>(groups).len() {
                            {
                                dist = view::Components::<3>::load(
                                    view::elements::<12>(group_centers).get(j_3 as u64),
                                )
                                .sub(view::Components::<3>::load(
                                    (view::elements::<112>(this.add(SKELETON_PHYSICS_BONES))
                                        .get(i_4 as u64))
                                    .add(PHYSICS_BONE_INITIAL_POSITION),
                                ))
                                .length_squared();
                                if (closest_group == 1i32.wrapping_neg()) || (dist < closest_dist) {
                                    closest_group = j_3 as i32;
                                    closest_dist = dist;
                                }
                            }
                            j_3 = j_3.wrapping_add(1u32);
                        }
                    }
                    if (*(view::elements::<4>(group_closest_bone).get(closest_group as u64))
                        .cast::<i32>()
                        == 1i32.wrapping_neg())
                        || (closest_dist
                            < *(view::elements::<4>(group_closest_dist).get(closest_group as u64))
                                .cast::<f32>())
                    {
                        *(view::elements::<4>(group_closest_dist).get(closest_group as u64))
                            .cast::<f32>() = closest_dist;
                        *(view::elements::<4>(group_closest_bone).get(closest_group as u64))
                            .cast::<i32>() = i_4 as i32;
                    }
                }
                i_4 = i_4.wrapping_add(1u32);
            }
        }
        let groups_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let groups_verts = groups_verts_storage.create(|dst| {
            ffi::init_vector_8(dst, view::elements::<24>(groups).len());
        });
        {
            let mut i_5: u32 = 0i32 as u32;
            while (i_5 as u64) < view::elements::<24>(groups).len() {
                {
                    let group_verts: Ptr = view::elements::<24>(groups_verts).get(i_5 as u64);
                    let group_2: Ptr = view::elements::<24>(groups).get(i_5 as u64);
                    ffi::vector_resize_6(group_verts, view::elements::<4>(group_2).len());
                    let mut vert_index_2: i32 = 0i32;
                    {
                        let mut j_4: u32 = 0i32 as u32;
                        while (j_4 as u64) < view::elements::<12>(group_verts).len() {
                            {
                                vert_index_2 = (*(view::elements::<4>(group_2).get(j_4 as u64))
                                    .cast::<i32>())
                                .wrapping_mul(3i32);
                                {
                                    let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_22.create(|dst| {
                                        (view::Components::<3>([
                                            *(view::elements::<4>(hull_model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(0i32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(hull_model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(1i32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(hull_model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(2i32) as u64))
                                            .cast::<f32>(),
                                        ]))
                                        .store(dst);
                                    }))
                                    .store(view::elements::<12>(group_verts).get(j_4 as u64));
                                }
                                {
                                    let target = view::elements::<12>(group_verts).get(j_4 as u64);
                                    view::Components::<3>::load(target)
                                        .sub(view::Components::<3>::load(old_center))
                                        .store(target)
                                };
                                {
                                    let target = view::elements::<12>(group_verts).get(j_4 as u64);
                                    view::Components::<3>::load(target)
                                        .mul(view::Components::<3>::splat(model_char_scale))
                                        .store(target)
                                };
                            }
                            j_4 = j_4.wrapping_add(1u32);
                        }
                    }
                }
                i_5 = i_5.wrapping_add(1u32);
            }
        }
        {
            let mut i_6: u32 = 0i32 as u32;
            while (i_6 as u64) < view::elements::<24>(groups).len() {
                {
                    if *(view::elements::<4>(group_closest_bone).get(i_6 as u64)).cast::<i32>()
                        != 1i32.wrapping_neg()
                    {
                        let faces_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                        let faces = faces_storage.create(|dst| {
                            ffi::init_vector_9(dst);
                        });
                        {
                            let mut j_5: i32 = 0i32;
                            let len_3: i32 = (view::elements::<4>(hull_model.add(MODEL_FACES))
                                .len())
                            .wrapping_div(3i32 as u64)
                                as i32;
                            while j_5 < len_3 {
                                {
                                    if {
                                        let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                                        *(ffi::map_at_4(
                                            group_id,
                                            tmp_23.put(
                                                *(view::elements::<4>(hull_model.add(MODEL_FACES))
                                                    .get(j_5.wrapping_mul(3i32) as u64))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        ))
                                        .cast::<i32>()
                                            == (i_6 as i32)
                                    } {
                                        ffi::vector_push_back_4(
                                            faces,
                                            view::elements::<4>(vert_remap).get(
                                                *(view::elements::<4>(hull_model.add(MODEL_FACES))
                                                    .get(j_5.wrapping_mul(3i32).wrapping_add(0i32)
                                                        as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                        );
                                        ffi::vector_push_back_4(
                                            faces,
                                            view::elements::<4>(vert_remap).get(
                                                *(view::elements::<4>(hull_model.add(MODEL_FACES))
                                                    .get(j_5.wrapping_mul(3i32).wrapping_add(1i32)
                                                        as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                        );
                                        ffi::vector_push_back_4(
                                            faces,
                                            view::elements::<4>(vert_remap).get(
                                                *(view::elements::<4>(hull_model.add(MODEL_FACES))
                                                    .get(j_5.wrapping_mul(3i32).wrapping_add(2i32)
                                                        as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                        );
                                    }
                                }
                                j_5 = j_5.wrapping_add(1i32);
                            }
                        }
                        let pb: Ptr = view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).get(
                            *(view::elements::<4>(group_closest_bone).get(i_6 as u64)).cast::<i32>()
                                as u64,
                        );
                        let group_verts_2: Ptr = view::elements::<24>(groups_verts).get(i_6 as u64);
                        let mat_storage = std::pin::pin!(Storage::<64>::new(None));
                        let mat = mat_storage.create(|dst| {
                            ffi::init_mat4(dst);
                        });
                        {
                            let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::mat4_set_translation_part(
                                mat,
                                tmp_24.create(|dst| {
                                    ffi::star(dst, pb.add(PHYSICS_BONE_INITIAL_POSITION), -1.0f32);
                                }),
                            );
                        }
                        {
                            let tmp_25 = std::pin::pin!(Storage::<64>::new(None));
                            let tmp_26 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                mat,
                                tmp_26.create(|dst| {
                                    ffi::mat4_star(
                                        dst,
                                        tmp_25.create(|dst| {
                                            ffi::transpose(
                                                dst,
                                                pb.add(PHYSICS_BONE_INITIAL_ROTATION),
                                            );
                                        }),
                                        mat,
                                    );
                                }),
                            );
                        }
                        {
                            let range3: Ptr = group_verts_2;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<12>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<12>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let group_vert: Ptr = view::cursor(begin3);
                                    {
                                        {
                                            let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                                            view::Components::<3>::load(tmp_27.create(|dst| {
                                                ffi::mat4_star_2(mat, group_vert).store(dst);
                                            }))
                                            .store(group_vert);
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 12);
                            }
                        }
                        *pb.add(PHYSICS_BONE_COL_BULLET_OBJECT).cast::<Ptr>() =
                            ffi::bullet_world_create_convex_object(
                                ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
                                group_verts_2,
                                faces,
                            );
                        ffi::bullet_object_set_visibility(
                            *pb.add(PHYSICS_BONE_COL_BULLET_OBJECT).cast::<Ptr>(),
                            true,
                        );
                        *((*pb.add(PHYSICS_BONE_COL_BULLET_OBJECT).cast::<Ptr>())
                            .add(BULLET_OBJECT_OWNER_OBJECT))
                        .cast::<Ptr>() = view::elements::<112>(this.add(SKELETON_PHYSICS_BONES))
                            .get(
                                *(view::elements::<4>(group_closest_bone).get(i_6 as u64))
                                    .cast::<i32>() as u64,
                            );
                    }
                }
                i_6 = i_6.wrapping_add(1u32);
            }
        }
    }
}

// Skeleton::GetSweptSphereCollisionCharacter
pub(crate) unsafe extern "C" fn skeleton_get_swept_sphere_collision_character(
    this: Ptr,
    pos: Ptr,
    pos2: Ptr,
    radius: f32,
    as_col: Ptr,
) {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_swept_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_swept_slide_callback(dst);
        });
        ffi::bullet_world_get_swept_sphere_collisions(
            ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
            pos,
            pos2,
            radius,
            cb,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::bullet_world_apply_sphere_slide(
                    ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
                    pos2,
                    radius,
                    cb.add(SWEPT_SLIDE_CALLBACK_COLLISION_INFO),
                )
                .store(dst);
            }))
            .store(as_col.add(SPHERE_COLLISION_ADJUSTED_POSITION));
        }
        if *cb
            .add(SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION)
            .cast::<f32>()
            != 1.0f32
        {
            {
                crate::logging::Line::new(INFO, b"__", b"rig.cpp", 1022)
                    .bytes(b"Hit something")
                    .newline();
            }
        }
        ffi::sphere_collision_set_from_callback(as_col, pos, pos2, cb);
    }
}

// Skeleton::UpdateCollisionWorldAABB
pub(crate) unsafe extern "C" fn skeleton_update_collision_world_aabb(this: Ptr) {
    unsafe {
        ffi::bullet_world_update_aabb(ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)));
    }
}

// Skeleton::CheckRayCollision
pub(crate) unsafe extern "C" fn skeleton_check_ray_collision(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> Ptr {
    unsafe {
        ffi::bullet_world_check_ray_collision(
            ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
            start,
            end,
            point,
            normal,
            false,
        )
    }
}

// Skeleton::CheckRayCollisionBone
pub(crate) unsafe extern "C" fn skeleton_check_ray_collision_bone(
    this: Ptr,
    start: Ptr,
    end: Ptr,
) -> i32 {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_result_callback_info
        )));
        let cb = cb_storage.create(|dst| {
            ffi::init_simple_ray_result_callback_info(dst);
        });
        ffi::bullet_world_check_ray_collision_info(
            ffi::unique_ptr_get(this.add(SKELETON_COL_BULLET_WORLD)),
            start,
            end,
            cb,
            false,
        );
        if ffi::bt_aligned_object_array_size(cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO))
            == 0i32
        {
            {
                crate::logging::Line::new(INFO, b"__", b"rig.cpp", 1039)
                    .bytes(b"Did not hit anything!")
                    .newline();
            }
            return 1i32.wrapping_neg();
        }
        let mut closest_dist: f32 = 3.402_823_5E38_f32;
        let mut closest_hit: i32 = 1i32.wrapping_neg();
        {
            let mut contact_index: i32 = 0i32;
            let len: i32 = ffi::bt_aligned_object_array_size(
                cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
            );
            while contact_index < len {
                {
                    let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                        cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
                        contact_index,
                    ))
                    .add(RAY_CONTACT_INFO_OBJECT))
                    .cast::<Ptr>();
                    {
                        let mut bone_index: u32 = 0i32 as u32;
                        while (bone_index as u64)
                            < view::elements::<112>(this.add(SKELETON_PHYSICS_BONES)).len()
                        {
                            {
                                if *((view::elements::<112>(this.add(SKELETON_PHYSICS_BONES))
                                    .get(bone_index as u64))
                                .add(PHYSICS_BONE_COL_BULLET_OBJECT))
                                .cast::<Ptr>()
                                    == bo
                                {
                                    let dist: f32 = view::Components::<3>::load(start)
                                        .sub(view::Components::<3>::load(
                                            (ffi::bt_aligned_object_array_at(
                                                cb.add(
                                                    SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO,
                                                ),
                                                contact_index,
                                            ))
                                            .add(RAY_CONTACT_INFO_POINT),
                                        ))
                                        .length_squared();
                                    if dist < closest_dist {
                                        closest_hit = bone_index as i32;
                                        closest_dist = dist;
                                    }
                                }
                            }
                            bone_index = bone_index.wrapping_add(1u32);
                        }
                    }
                }
                contact_index = contact_index.wrapping_add(1i32);
            }
        }
        if closest_hit != 1i32.wrapping_neg() {
            return closest_hit;
        }
        {
            crate::logging::Line::new(INFO, b"__", b"rig.cpp", 1060)
                .bytes(b"Hit unknown bone!")
                .newline();
        }
        1i32.wrapping_neg()
    }
}

pub(crate) mod lifetime;
