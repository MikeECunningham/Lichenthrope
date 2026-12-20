//! Physics/bulletobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: bulletobject.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#[path = "bindings/bulletobject.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, copy_bytes, view};

const MAT4_ENTRIES: usize = 0;
const BULLET_OBJECT_SHAPE: usize = 160;
const BULLET_OBJECT_BODY: usize = 152;
const PHYSICS_GRAVITY: usize = 0;
const BULLET_OBJECT_VISIBLE: usize = 184;
const BULLET_OBJECT_TRANSFORM: usize = 0;
const BULLET_OBJECT_OLD_TRANSFORM: usize = 64;
const BULLET_OBJECT_TRANSFORM_HISTORY: usize = 128;
const BULLET_OBJECT_SHAPE_DISPOSAL_DATA: usize = 176;
const BULLET_OBJECT_COM_OFFSET: usize = 188;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const BULLET_OBJECT_COLOR: usize = 216;
const BULLET_OBJECT_KEEP_HISTORY: usize = 229;
const SHAPE_DISPOSAL_DATA_FACES: usize = 0;
const SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY: usize = 24;
const SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP: usize = 32;
const VEC3_ENTRIES: usize = 0;
const VEC4_ENTRIES: usize = 0;
const TIMER_TIMESTEP: usize = 8;
const QUATERNION_ENTRIES: usize = 0;
const FATAL: u32 = 32u32;

// SafeGetOpenGLMatrix
pub(crate) unsafe extern "C" fn safe_get_open_gl_matrix(output: Ptr, t: Ptr) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<64>::new(None));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::lich_game_to_gl(t, out_value.add(MAT4_ENTRIES));
        ffi::init_mat4_2(output, out_value);
        output
    }
}

// ValidateTransform
pub(crate) unsafe extern "C" fn validate_transform(_bt_transform: Ptr) {
    {}
}

// BulletObject::SetMargin
pub(crate) unsafe extern "C" fn bullet_object_set_margin(this: Ptr, margin: f32) {
    unsafe {
        ffi::bt_collision_shape_set_margin(
            ffi::shared_ptr_access_get(this.add(BULLET_OBJECT_SHAPE)),
            margin,
        );
    }
}

// BulletObject::GetMargin
pub(crate) unsafe extern "C" fn bullet_object_get_margin(this: Ptr) -> f32 {
    unsafe {
        ffi::bt_collision_shape_get_margin(ffi::shared_ptr_access_get(
            this.add(BULLET_OBJECT_SHAPE),
        ))
    }
}

// BulletObject::SetGravity
pub(crate) unsafe extern "C" fn bullet_object_set_gravity(this: Ptr, gravity: bool) {
    unsafe {
        if !gravity {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bt_rigid_body_set_gravity(
                    *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                    tmp_4.create(|dst| {
                        ffi::init_bt_vector3(
                            dst,
                            tmp.put(0.0f32),
                            tmp_2.put(0.0f32),
                            tmp_3.put(0.0f32),
                        );
                    }),
                );
            }
        } else {
            let grav: Ptr = ffi::physics_instance().add(PHYSICS_GRAVITY);
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bt_rigid_body_set_gravity(
                    *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                    tmp_5.create(|dst| {
                        ffi::init_bt_vector3(
                            dst,
                            grav.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                            grav.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                            grav.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                        );
                    }),
                );
            }
        }
    }
}

// BulletObject::SetDamping
pub(crate) unsafe extern "C" fn bullet_object_set_damping(this: Ptr, damping: f32) {
    unsafe {
        ffi::bt_rigid_body_set_damping(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            damping,
            damping,
        );
    }
}

// BulletObject::SetDamping
pub(crate) unsafe extern "C" fn bullet_object_set_damping_2(
    this: Ptr,
    lin_damping: f32,
    ang_damping: f32,
) {
    unsafe {
        ffi::bt_rigid_body_set_damping(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            lin_damping,
            ang_damping,
        );
    }
}

// BulletObject::SetAngularVelocity
pub(crate) unsafe extern "C" fn bullet_object_set_angular_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_rigid_body_set_angular_velocity(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        vel.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        vel.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        vel.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
    }
}

// BulletObject::SetLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_set_linear_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_rigid_body_set_linear_velocity(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        vel.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        vel.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        vel.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
    }
}

// BulletObject::GetMass
pub(crate) unsafe extern "C" fn bullet_object_get_mass(this: Ptr) -> f32 {
    unsafe { 1.0f32 / ffi::bt_rigid_body_get_inv_mass(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>()) }
}

// BulletObject::GetLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_get_linear_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let vec_storage = std::pin::pin!(Storage::<16>::new(None));
        let vec = vec_storage.create(|dst| {
            copy_bytes(
                ffi::bt_rigid_body_get_linear_velocity(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>()),
                dst,
                16,
            );
        });
        view::Components::<3>([
            *ffi::bt_vector3_as_float(vec).cast::<f32>(),
            *ffi::bt_vector3_as_float(vec).wrapping_add(4).cast::<f32>(),
            *ffi::bt_vector3_as_float(vec).wrapping_add(8).cast::<f32>(),
        ])
    }
}

// BulletObject::GetRotation
pub(crate) unsafe extern "C" fn bullet_object_get_rotation(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let rotation_storage = std::pin::pin!(Storage::<64>::new(None));
        let rotation = rotation_storage.create(|dst| {
            ffi::safe_get_open_gl_matrix(
                dst,
                ffi::bt_collision_object_get_world_transform(
                    *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                ),
            );
        });
        ffi::mat4_get_rotation_part(output, rotation);
        output
    }
}

// BulletObject::GetTransform
pub(crate) unsafe extern "C" fn bullet_object_get_transform(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::safe_get_open_gl_matrix(
            output,
            ffi::bt_collision_object_get_world_transform(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
        );
        output
    }
}

// BulletObject::ApplyForceAtWorldPoint
pub(crate) unsafe extern "C" fn bullet_object_apply_force_at_world_point(
    this: Ptr,
    point: Ptr,
    impulse: Ptr,
) {
    unsafe {
        let local_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let local_point = local_point_storage.create(|dst| {
            ffi::bullet_object_world_to_object(this, point).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_rigid_body_apply_force(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        impulse.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        impulse.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        impulse.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        local_point.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        local_point.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        local_point.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        ffi::bt_collision_object_activate(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>());
    }
}

// BulletObject::SetVisibility
pub(crate) unsafe extern "C" fn bullet_object_set_visibility(this: Ptr, visible: bool) {
    unsafe {
        *this.add(BULLET_OBJECT_VISIBLE).cast::<bool>() = visible;
    }
}

// BulletObject::IsVisible
pub(crate) unsafe extern "C" fn bullet_object_is_visible(this: Ptr) -> bool {
    unsafe { *this.add(BULLET_OBJECT_VISIBLE).cast::<bool>() }
}

// BulletObject::Activate
pub(crate) unsafe extern "C" fn bullet_object_activate(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_activate(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>());
    }
}

// BulletObject::Sleep
pub(crate) unsafe extern "C" fn bullet_object_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_set_activation_state(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            2i32,
        );
    }
}

// BulletObject::NoSleep
pub(crate) unsafe extern "C" fn bullet_object_no_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_set_activation_state(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            4i32,
        );
    }
}

// BulletObject::CanSleep
pub(crate) unsafe extern "C" fn bullet_object_can_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_force_activation_state(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            1i32,
        );
        ffi::bt_collision_object_activate_2(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>(), true);
    }
}

// BulletObject::Dispose
pub(crate) unsafe extern "C" fn bullet_object_dispose(this: Ptr) {
    unsafe {
        if !(ffi::bt_rigid_body_get_motion_state(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>()))
            .is_null()
        {
            ffi::delete_bt_motion_state(ffi::bt_rigid_body_get_motion_state(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ));
        }
        ffi::delete_bt_rigid_body(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>());
        *this.add(BULLET_OBJECT_BODY).cast::<Ptr>() = NULL;
        ffi::shared_ptr_reset(this.add(BULLET_OBJECT_SHAPE));
    }
}

// BulletObject::SetShape
pub(crate) unsafe extern "C" fn bullet_object_set_shape(this: Ptr, shape: Ptr) {
    unsafe {
        ffi::shared_ptr_assign(this.add(BULLET_OBJECT_SHAPE), shape);
        ffi::bt_collision_object_set_collision_shape(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ffi::shared_ptr_get(this.add(BULLET_OBJECT_SHAPE)),
        );
    }
}

// BulletObject::BulletObject
pub(crate) unsafe fn initialize_bullet_object_bullet_object(this: Ptr) {
    unsafe {
        ffi::init_mat4(this.add(BULLET_OBJECT_TRANSFORM));
        ffi::init_mat4(this.add(BULLET_OBJECT_OLD_TRANSFORM));
        ffi::init_vector(this.add(BULLET_OBJECT_TRANSFORM_HISTORY));
        *this.add(BULLET_OBJECT_BODY).cast::<Ptr>() = NULL;
        ffi::init_shared_ptr(this.add(BULLET_OBJECT_SHAPE));
        ffi::init_unique_ptr(this.add(BULLET_OBJECT_SHAPE_DISPOSAL_DATA));
        (view::Components::<3>::splat(0.0f32)).store(this.add(BULLET_OBJECT_COM_OFFSET));
        *this.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>() = NULL;
        (view::Components::<3>::splat(1.0f32)).store(this.add(BULLET_OBJECT_COLOR));
        *this.add(BULLET_OBJECT_KEEP_HISTORY).cast::<bool>() = false;
    }
}

// BulletObject::~BulletObject
#[unsafe(export_name = "_ZN12BulletObjectD1Ev")]
pub(crate) unsafe extern "C" fn destroy_bullet_object_bullet_object(this: Ptr) {
    unsafe {
        if !(*this.add(BULLET_OBJECT_BODY).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"body.cpp", 236)
                    .bytes(b"Failed assert \x22body == NULL\x22")
                    .newline();
            }
        }
        // Shared shapes can survive the body. Drop the optional mesh buffers
        // first, then this owner's reference and its transform history.
        crate::view::allocations::shape::destroy(this.add(BULLET_OBJECT_SHAPE_DISPOSAL_DATA));
        crate::view::shared::destroy(this.add(BULLET_OBJECT_SHAPE));
        crate::view::records::MATRIX.free(this.add(BULLET_OBJECT_TRANSFORM_HISTORY));
    }
}

// BulletObject::GetAngularVelocity
pub(crate) unsafe extern "C" fn bullet_object_get_angular_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let vec_storage = std::pin::pin!(Storage::<16>::new(None));
        let vec = vec_storage.create(|dst| {
            copy_bytes(
                ffi::bt_rigid_body_get_angular_velocity(
                    *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                ),
                dst,
                16,
            );
        });
        view::Components::<3>([
            *ffi::bt_vector3_as_float(vec).cast::<f32>(),
            *ffi::bt_vector3_as_float(vec).wrapping_add(4).cast::<f32>(),
            *ffi::bt_vector3_as_float(vec).wrapping_add(8).cast::<f32>(),
        ])
    }
}

// BulletObject::Collided
pub(crate) unsafe extern "C" fn bullet_object_collided(
    this: Ptr,
    pos: Ptr,
    impulse: f32,
    collide_info: Ptr,
) {
    unsafe {
        if !(*this.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null() {
            ffi::object_collided(
                *this.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                pos,
                impulse,
                collide_info,
                this,
            );
        }
    }
}

// ShapeDisposalData::ShapeDisposalData
pub(crate) unsafe fn initialize_shape_disposal_data_shape_disposal_data(this: Ptr) {
    unsafe {
        ffi::init_vector_2(this.add(SHAPE_DISPOSAL_DATA_FACES));
        *this.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>() = NULL;
        *this
            .add(SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP)
            .cast::<Ptr>() = NULL;
    }
}

// ShapeDisposalData::~ShapeDisposalData
#[unsafe(export_name = "_ZN17ShapeDisposalDataD1Ev")]
pub(crate) unsafe extern "C" fn destroy_shape_disposal_data_shape_disposal_data(this: Ptr) {
    unsafe {
        ffi::delete_bt_triangle_index_vertex_array(
            *this.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>(),
        );
        ffi::delete_bt_triangle_info_map(
            *this
                .add(SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP)
                .cast::<Ptr>(),
        );
        crate::view::records::WORD.free(this.add(SHAPE_DISPOSAL_DATA_FACES));
    }
}

// BodyOrigin
pub(crate) unsafe extern "C" fn body_origin(output: Ptr, obj: Ptr, position: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_body_origin(
                (tmp.create(|dst| {
                    ffi::bullet_object_get_transform(dst, obj);
                }))
                .add(MAT4_ENTRIES),
                position,
                obj.add(BULLET_OBJECT_COM_OFFSET).add(VEC3_ENTRIES),
                result_2.add(VEC3_ENTRIES),
            );
        }
        ffi::init_bt_vector3(
            output,
            result_2.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            result_2.wrapping_offset((1i32 as isize).wrapping_mul(4)),
            result_2.wrapping_offset((2i32 as isize).wrapping_mul(4)),
        );
        output
    }
}

// BulletObject::SetPosition
pub(crate) unsafe extern "C" fn bullet_object_set_position(this: Ptr, position: Ptr) {
    unsafe {
        let world_storage = std::pin::pin!(Storage::<64>::new(None));
        let world = world_storage.create(|dst| {
            ffi::init_bt_transform_2(
                dst,
                ffi::bt_collision_object_get_world_transform(
                    *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                ),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_transform_set_origin(
                world,
                tmp.create(|dst| {
                    ffi::body_origin(dst, this, position.add(VEC3_ENTRIES));
                }),
            );
        }
        ffi::validate_transform(world);
        ffi::bt_collision_object_set_world_transform(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            world,
        );
    }
}

// BulletObject::SetTransform
pub(crate) unsafe extern "C" fn bullet_object_set_transform(
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
    scale: Ptr,
) {
    unsafe {
        let world_storage = std::pin::pin!(Storage::<64>::new(None));
        let world = world_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_gl(rotation.add(MAT4_ENTRIES), NULL, world);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_transform_set_origin(
                world,
                tmp.create(|dst| {
                    ffi::body_origin(dst, this, position.add(VEC4_ENTRIES));
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_collision_shape_set_local_scaling(
                ffi::shared_ptr_access_get(this.add(BULLET_OBJECT_SHAPE)),
                tmp_2.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        scale.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        scale.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        scale.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        ffi::validate_transform(world);
        ffi::bt_collision_object_set_world_transform(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            world,
        );
    }
}

// BulletObject::GetPosition
pub(crate) unsafe extern "C" fn bullet_object_get_position(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_body_position(
                (tmp.create(|dst| {
                    ffi::bullet_object_get_transform(dst, this);
                }))
                .add(MAT4_ENTRIES),
                this.add(BULLET_OBJECT_COM_OFFSET).add(VEC3_ENTRIES),
                result_2.add(VEC3_ENTRIES),
            );
        }
        crate::view::Components::<3>::load(result_2)
    }
}

// BulletObject::ApplyTransform
pub(crate) unsafe extern "C" fn bullet_object_apply_transform(this: Ptr, transform: Ptr) {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<64>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_body_apply(
                transform.add(MAT4_ENTRIES),
                (tmp.create(|dst| {
                    ffi::bullet_object_get_transform(dst, this);
                }))
                .add(MAT4_ENTRIES),
                result_2.add(MAT4_ENTRIES),
            );
        }
        ffi::bullet_object_set_transform(this, result_2);
    }
}

// BulletObject::WorldToObject
pub(crate) unsafe extern "C" fn bullet_object_world_to_object(
    this: Ptr,
    world_point: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(BULLET_OBJECT_TRANSFORM),
                tmp.create(|dst| {
                    ffi::bullet_object_get_transform(dst, this);
                }),
            );
        }
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_body_point(
                (tmp_2.create(|dst| {
                    ffi::invert(dst, this.add(BULLET_OBJECT_TRANSFORM));
                }))
                .add(MAT4_ENTRIES),
                world_point.add(VEC3_ENTRIES),
                result_2.add(VEC3_ENTRIES),
            );
        }
        crate::view::Components::<3>::load(result_2)
    }
}

// BulletObject::SetPositionAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_position_and_vel(
    this: Ptr,
    position: Ptr,
    frames: i32,
) {
    unsafe {
        let velocity_storage = std::pin::pin!(Storage::<12>::new(None));
        let velocity = velocity_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::lich_body_target_velocity(
                (tmp.create(|dst| {
                    ffi::bullet_object_get_position(this).store(dst);
                }))
                .add(VEC3_ENTRIES),
                position.add(VEC3_ENTRIES),
                *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                frames,
                velocity.add(VEC3_ENTRIES),
            );
        }
        ffi::bullet_object_set_linear_velocity(this, velocity);
    }
}

// SetBodyRotationTarget
pub(crate) unsafe extern "C" fn set_body_rotation_target(obj: Ptr, target: Ptr, frames: i32) {
    unsafe {
        let current: Ptr = ffi::bt_collision_object_get_world_transform(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
        ffi::bt_transform_set_origin(target, ffi::bt_transform_get_origin(current));
        let axis_storage = std::pin::pin!(Storage::<16>::new(None));
        let axis = axis_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let angle: f32 = ffi::lich_bt_diff_angle(current, target, axis);
        let velocity_storage = std::pin::pin!(Storage::<12>::new(None));
        let velocity = velocity_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_body_angular_velocity(
            ffi::bt_vector3_as_float(axis),
            angle,
            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
            frames,
            velocity.add(VEC3_ENTRIES),
        );
        ffi::bullet_object_set_angular_velocity(obj, velocity);
    }
}

// BulletObject::SetRotationAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_and_vel(
    this: Ptr,
    rotation: Ptr,
    frames: i32,
) {
    unsafe {
        let target_storage = std::pin::pin!(Storage::<64>::new(None));
        let target = target_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_gl(rotation.add(MAT4_ENTRIES), NULL, target);
        ffi::set_body_rotation_target(this, target, frames);
    }
}

// BulletObject::SetRotationAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_and_vel_2(
    this: Ptr,
    rotation: Ptr,
    frames: i32,
) {
    unsafe {
        let target_storage = std::pin::pin!(Storage::<64>::new(None));
        let target = target_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_quat(
            rotation.add(QUATERNION_ENTRIES),
            ffi::bt_transform_get_origin_2(ffi::bt_collision_object_get_world_transform(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            )),
            target,
        );
        ffi::set_body_rotation_target(this, target, frames);
    }
}

// BulletObject::AddLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_add_linear_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_body_add_velocity(
            ffi::bt_vector3_as_const_float(ffi::bt_rigid_body_get_linear_velocity(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            )),
            vel.add(VEC3_ENTRIES),
            result_2.add(VEC3_ENTRIES),
        );
        ffi::bullet_object_set_linear_velocity(this, result_2);
    }
}

// BodyDisplayMatrix
pub(crate) unsafe extern "C" fn body_display_matrix(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        let matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let matrix = matrix_storage.create(|dst| {
            ffi::bullet_object_get_transform(dst, obj);
        });
        let scale: Ptr = ffi::bt_collision_shape_get_local_scaling(ffi::shared_ptr_access_get(
            obj.add(BULLET_OBJECT_SHAPE),
        ));
        ffi::lich_body_display(
            matrix.add(MAT4_ENTRIES),
            obj.add(BULLET_OBJECT_COM_OFFSET).add(VEC3_ENTRIES),
            ffi::bt_vector3_as_const_float(scale),
        );
        ffi::init_mat4_2(output, matrix);
        output
    }
}

// BulletObject::GetDisplayTransform
pub(crate) unsafe extern "C" fn bullet_object_get_display_transform(
    this: Ptr,
    display_transform: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_game_from_gl(
                (tmp.create(|dst| {
                    body_display_matrix(dst, this);
                }))
                .add(MAT4_ENTRIES),
                NULL,
                display_transform,
            );
        }
    }
}

// BulletObject::FixDiscontinuity
pub(crate) unsafe extern "C" fn bullet_object_fix_discontinuity(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(BULLET_OBJECT_TRANSFORM),
                tmp.create(|dst| {
                    body_display_matrix(dst, this);
                }),
            );
        }
        ffi::mat4_assign(
            this.add(BULLET_OBJECT_OLD_TRANSFORM),
            this.add(BULLET_OBJECT_TRANSFORM),
        );
    }
}

// BulletObject::UpdateTransform
pub(crate) unsafe extern "C" fn bullet_object_update_transform(this: Ptr) {
    unsafe {
        if *this.add(BULLET_OBJECT_KEEP_HISTORY).cast::<bool>()
            && view::elements::<64>(this.add(BULLET_OBJECT_TRANSFORM_HISTORY)).is_empty()
        {
            ffi::vector_resize(this.add(BULLET_OBJECT_TRANSFORM_HISTORY), 1i32 as u64);
        }
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::lich_body_record(
                (tmp.create(|dst| {
                    body_display_matrix(dst, this);
                }))
                .add(MAT4_ENTRIES),
                this.add(BULLET_OBJECT_TRANSFORM).add(MAT4_ENTRIES),
                this.add(BULLET_OBJECT_OLD_TRANSFORM).add(MAT4_ENTRIES),
                view::elements::<64>(this.add(BULLET_OBJECT_TRANSFORM_HISTORY)).first,
                if *this.add(BULLET_OBJECT_KEEP_HISTORY).cast::<bool>() {
                    view::elements::<64>(this.add(BULLET_OBJECT_TRANSFORM_HISTORY)).len()
                } else {
                    0i32 as u64
                },
            );
        }
    }
}

// BulletObject::GetInterpWeightPosition
pub(crate) unsafe extern "C" fn bullet_object_get_interp_weight_position(
    this: Ptr,
    weight: f32,
) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_body_interp_position(
            this.add(BULLET_OBJECT_OLD_TRANSFORM).add(MAT4_ENTRIES),
            this.add(BULLET_OBJECT_TRANSFORM).add(MAT4_ENTRIES),
            weight,
            result_2.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(result_2)
    }
}

// BulletObject::GetInterpWeightRotation
pub(crate) unsafe extern "C" fn bullet_object_get_interp_weight_rotation(
    output: Ptr,
    this: Ptr,
    weight: f32,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<64>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::lich_body_interp_rotation(
            this.add(BULLET_OBJECT_OLD_TRANSFORM).add(MAT4_ENTRIES),
            this.add(BULLET_OBJECT_TRANSFORM).add(MAT4_ENTRIES),
            weight,
            result_2.add(MAT4_ENTRIES),
        );
        ffi::init_mat4_2(output, result_2);
        output
    }
}

// BulletObject::GetInterpPositionX
pub(crate) unsafe extern "C" fn bullet_object_get_interp_position_x(
    this: Ptr,
    num: i32,
    progress: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::bullet_object_get_interp_weight_position(
            this,
            ffi::timer_get_interp_weight_x(ffi::global_game_timer(), num, progress),
        )
    }
}

// BulletObject::GetInterpRotationX
pub(crate) unsafe extern "C" fn bullet_object_get_interp_rotation_x(
    output: Ptr,
    this: Ptr,
    num: i32,
    progress: i32,
) -> Ptr {
    unsafe {
        ffi::bullet_object_get_interp_weight_rotation(
            output,
            this,
            ffi::timer_get_interp_weight_x(ffi::global_game_timer(), num, progress),
        );
        output
    }
}

// BulletObject::SetRotation
pub(crate) unsafe extern "C" fn bullet_object_set_rotation(this: Ptr, rotation: Ptr) {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<64>::new(None));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_gl(
            rotation.add(MAT4_ENTRIES),
            ffi::bt_transform_get_origin_2(ffi::bt_collision_object_get_world_transform(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            )),
            out_value,
        );
        ffi::validate_transform(out_value);
        ffi::bt_collision_object_set_world_transform(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            out_value,
        );
    }
}

// BulletObject::SetRotation
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_2(this: Ptr, rotation: Ptr) {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<64>::new(None));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_quat(
            rotation.add(QUATERNION_ENTRIES),
            ffi::bt_transform_get_origin_2(ffi::bt_collision_object_get_world_transform(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            )),
            out_value,
        );
        ffi::validate_transform(out_value);
        ffi::bt_collision_object_set_world_transform(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            out_value,
        );
    }
}

// BulletObject::SetTransform
pub(crate) unsafe extern "C" fn bullet_object_set_transform_2(this: Ptr, transform: Ptr) {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<64>::new(None));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_game_from_gl(transform.add(MAT4_ENTRIES), NULL, out_value);
        ffi::validate_transform(out_value);
        ffi::bt_collision_object_set_world_transform(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            out_value,
        );
    }
}

// BulletObject::SetMass
pub(crate) unsafe extern "C" fn bullet_object_set_mass(this: Ptr, mass: f32) {
    unsafe {
        let inertia_storage = std::pin::pin!(Storage::<16>::new(None));
        let inertia = inertia_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        ffi::lich_game_restore_inertia(
            ffi::bt_rigid_body_get_inv_inertia_diag_local(
                *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            inertia,
        );
        ffi::bt_rigid_body_set_mass_props(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            mass,
            inertia,
        );
        ffi::bullet_object_set_gravity(this, true);
    }
}

// BulletObject::IsActive
pub(crate) unsafe extern "C" fn bullet_object_is_active(this: Ptr) -> bool {
    unsafe {
        ffi::lich_game_awake(ffi::bt_collision_object_get_activation_state(
            *this.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        )) != 0i32
    }
}

/// Resize a transform history in place before restoring its samples.
///
/// # Safety
/// The history must be a live, exclusively accessible BulletObject mat4 vector.
/// The count must have passed the checkpoint reader's bounds check.
#[inline]
pub unsafe fn resize_transform_history(history: *mut std::ffi::c_void, count: usize) {
    unsafe { ffi::vector_resize(history.cast(), count as u64) }
}
