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
use super::{
    body::setup::{self, Mat4, Vector},
    input,
};
use crate::{NULL, Ptr, body::Poses, math::matrix, view};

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
const FATAL: u32 = 32u32;

const _: () = {
    assert!(size_of::<Poses>() == BULLET_OBJECT_TRANSFORM_HISTORY);
    assert!(std::mem::offset_of!(Poses, current) == BULLET_OBJECT_TRANSFORM);
    assert!(std::mem::offset_of!(Poses, previous) == BULLET_OBJECT_OLD_TRANSFORM);
};

// These helpers take a live BulletObject with its rigid body installed.
// Copy out the values synchronously. The solver may update its storage
// again as soon as the caller returns.
#[inline]
unsafe fn rigid(this: Ptr) -> Ptr {
    unsafe { this.add(BULLET_OBJECT_BODY).cast::<Ptr>().read() }
}
#[inline]
unsafe fn world_matrix(this: Ptr) -> Mat4 {
    unsafe { setup::to_matrix(&*ffi::bt_collision_object_get_world_transform(rigid(this)).cast()) }
}

#[inline]
unsafe fn offset(this: Ptr) -> [f32; 3] {
    unsafe { this.add(BULLET_OBJECT_COM_OFFSET).cast::<[f32; 3]>().read() }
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
        let xyz = if gravity {
            ffi::physics_instance()
                .add(PHYSICS_GRAVITY)
                .cast::<[f32; 3]>()
                .read()
        } else {
            [0.; 3]
        };
        ffi::bt_rigid_body_set_gravity(rigid(this), input(&mut Vector::new(xyz)));
    }
}

// BulletObject::SetDamping
pub(crate) unsafe extern "C" fn bullet_object_set_damping(this: Ptr, damping: f32) {
    unsafe {
        ffi::bt_rigid_body_set_damping(rigid(this), damping, damping);
    }
}

// BulletObject::SetDamping
pub(crate) unsafe extern "C" fn bullet_object_set_damping_2(
    this: Ptr,
    lin_damping: f32,
    ang_damping: f32,
) {
    unsafe {
        ffi::bt_rigid_body_set_damping(rigid(this), lin_damping, ang_damping);
    }
}

// BulletObject::SetAngularVelocity
pub(crate) unsafe extern "C" fn bullet_object_set_angular_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        let mut velocity = Vector::new(vel.cast::<[f32; 3]>().read());
        ffi::bt_rigid_body_set_angular_velocity(rigid(this), input(&mut velocity));
    }
}

// BulletObject::SetLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_set_linear_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        let mut velocity = Vector::new(vel.cast::<[f32; 3]>().read());
        ffi::bt_rigid_body_set_linear_velocity(rigid(this), input(&mut velocity));
    }
}

// BulletObject::GetMass
pub(crate) unsafe extern "C" fn bullet_object_get_mass(this: Ptr) -> f32 {
    unsafe { 1.0f32 / ffi::bt_rigid_body_get_inv_mass(rigid(this)) }
}

// BulletObject::GetLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_get_linear_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let v = ffi::bt_rigid_body_get_linear_velocity(rigid(this));
        view::Components::load(v)
    }
}

// BulletObject::GetRotation
pub(crate) unsafe extern "C" fn bullet_object_get_rotation(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut rotation = world_matrix(this);
        ffi::mat4_get_rotation_part(output, input(&mut rotation));
        output
    }
}

// BulletObject::GetTransform
pub(crate) unsafe extern "C" fn bullet_object_get_transform(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        output.cast::<Mat4>().write(world_matrix(this));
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
        let mut local = Vector::new(bullet_object_world_to_object(this, point).0);
        let mut force = Vector::new(impulse.cast::<[f32; 3]>().read());
        let body = rigid(this);
        ffi::bt_rigid_body_apply_force(body, input(&mut force), input(&mut local));
        ffi::bt_collision_object_activate(body);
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
        ffi::bt_collision_object_activate(rigid(this));
    }
}

// BulletObject::Sleep
pub(crate) unsafe extern "C" fn bullet_object_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_set_activation_state(rigid(this), 2i32);
    }
}

// BulletObject::NoSleep
pub(crate) unsafe extern "C" fn bullet_object_no_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_set_activation_state(rigid(this), 4i32);
    }
}

// BulletObject::CanSleep
pub(crate) unsafe extern "C" fn bullet_object_can_sleep(this: Ptr) {
    unsafe {
        ffi::bt_collision_object_force_activation_state(rigid(this), 1i32);
        ffi::bt_collision_object_activate_2(rigid(this), true);
    }
}

// BulletObject::Dispose
pub(crate) unsafe extern "C" fn bullet_object_dispose(this: Ptr) {
    unsafe {
        if !(ffi::bt_rigid_body_get_motion_state(rigid(this))).is_null() {
            ffi::delete_bt_motion_state(ffi::bt_rigid_body_get_motion_state(rigid(this)));
        }
        ffi::delete_bt_rigid_body(rigid(this));
        *this.add(BULLET_OBJECT_BODY).cast::<Ptr>() = NULL;
        ffi::shared_ptr_reset(this.add(BULLET_OBJECT_SHAPE));
    }
}

// BulletObject::SetShape
pub(crate) unsafe extern "C" fn bullet_object_set_shape(this: Ptr, shape: Ptr) {
    unsafe {
        ffi::shared_ptr_assign(this.add(BULLET_OBJECT_SHAPE), shape);
        ffi::bt_collision_object_set_collision_shape(
            rigid(this),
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
pub(crate) unsafe extern "C" fn destroy_bullet_object_bullet_object(this: Ptr) {
    unsafe {
        if !(rigid(this) == NULL) {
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
        let v = ffi::bt_rigid_body_get_angular_velocity(rigid(this));
        view::Components::load(v)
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

#[inline]
unsafe fn body_origin(obj: Ptr, position: Ptr) -> Vector {
    unsafe {
        let mut v = [0.; 3];
        ffi::lich_body_origin(&world_matrix(obj), &*position.cast(), &offset(obj), &mut v);
        Vector::new(v)
    }
}

// BulletObject::SetPosition
pub(crate) unsafe extern "C" fn bullet_object_set_position(this: Ptr, position: Ptr) {
    unsafe {
        let body = rigid(this);
        let mut transform = ffi::bt_collision_object_get_world_transform(body)
            .cast::<setup::Transform>()
            .read();
        ffi::bt_transform_set_origin(
            input(&mut transform),
            input(&mut body_origin(this, position)),
        );
        ffi::bt_collision_object_set_world_transform(body, input(&mut transform));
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
        // As in the original, center-of-mass compensation uses the prior orientation.
        let origin = body_origin(this, position);
        let mut transform = setup::from_matrix(&*rotation.cast(), Some(&origin));
        let mut scale = Vector::new(scale.cast::<[f32; 3]>().read());
        ffi::bt_collision_shape_set_local_scaling(
            ffi::shared_ptr_access_get(this.add(BULLET_OBJECT_SHAPE)),
            input(&mut scale),
        );
        ffi::bt_collision_object_set_world_transform(rigid(this), input(&mut transform));
    }
}

// BulletObject::GetPosition
pub(crate) unsafe extern "C" fn bullet_object_get_position(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let mut point = [0.; 3];
        ffi::lich_body_position(&world_matrix(this), &offset(this), &mut point);
        view::Components(point)
    }
}

// BulletObject::ApplyTransform
pub(crate) unsafe extern "C" fn bullet_object_apply_transform(this: Ptr, transform: Ptr) {
    unsafe {
        let mut next = [0.; 16];
        ffi::lich_body_apply(&*transform.cast(), &world_matrix(this), &mut next);
        ffi::bullet_object_set_transform(this, input(&mut next));
    }
}

// BulletObject::WorldToObject
pub(crate) unsafe extern "C" fn bullet_object_world_to_object(
    this: Ptr,
    world_point: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        // WorldToObject also synchronizes the current pose, without shifting history.
        let matrix = world_matrix(this);
        this.add(BULLET_OBJECT_TRANSFORM)
            .cast::<Mat4>()
            .write(matrix);
        let inverse = matrix::transposed(&matrix::inverse_transpose(&matrix));
        let mut point = [0.; 3];
        ffi::lich_body_point(&inverse, &*world_point.cast(), &mut point);
        view::Components(point)
    }
}

// BulletObject::SetPositionAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_position_and_vel(
    this: Ptr,
    position: Ptr,
    frames: i32,
) {
    unsafe {
        let mut velocity = [0.; 3];
        ffi::lich_body_target_velocity(
            &bullet_object_get_position(this).0,
            &*position.cast(),
            crate::internal::timer::GAME.timestep.get(),
            frames,
            &mut velocity,
        );
        bullet_object_set_linear_velocity(this, input(&mut velocity));
    }
}

unsafe fn set_body_rotation_target(obj: Ptr, target: &setup::Transform, frames: i32) {
    unsafe {
        let current = ffi::bt_collision_object_get_world_transform(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
        // Angular difference uses only the bases. No translation update is needed.
        let (axis, angle) = setup::angular_difference(&*current.cast(), target);
        let mut velocity = [0.0; 3];
        ffi::lich_body_angular_velocity(
            &axis,
            angle,
            crate::internal::timer::GAME.timestep.get(),
            frames,
            &mut velocity,
        );
        ffi::bullet_object_set_angular_velocity(obj, input(&mut velocity));
    }
}

// BulletObject::SetRotationAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_and_vel(
    this: Ptr,
    rotation: Ptr,
    frames: i32,
) {
    unsafe {
        let target = setup::from_matrix(&*rotation.cast(), None);
        set_body_rotation_target(this, &target, frames);
    }
}

// BulletObject::SetRotationAndVel
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_and_vel_2(
    this: Ptr,
    rotation: Ptr,
    frames: i32,
) {
    unsafe {
        let target = setup::from_quaternion(&*rotation.cast(), &setup::Vector::new([0.0; 3]));
        set_body_rotation_target(this, &target, frames);
    }
}

// BulletObject::AddLinearVelocity
pub(crate) unsafe extern "C" fn bullet_object_add_linear_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        let mut result = [0.; 3];
        ffi::lich_body_add_velocity(
            &bullet_object_get_linear_velocity(this).0,
            &*vel.cast(),
            &mut result,
        );
        bullet_object_set_linear_velocity(this, input(&mut result));
    }
}

// BodyDisplayMatrix
#[inline]
unsafe fn display_matrix(this: Ptr) -> Mat4 {
    unsafe {
        let mut matrix = world_matrix(this);
        let scale = ffi::bt_collision_shape_get_local_scaling(ffi::shared_ptr_access_get(
            this.add(BULLET_OBJECT_SHAPE),
        ));
        ffi::lich_body_display(&mut matrix, &offset(this), &*scale.cast());
        matrix
    }
}

// BulletObject::GetDisplayTransform
pub(crate) unsafe extern "C" fn bullet_object_get_display_transform(
    this: Ptr,
    display_transform: Ptr,
) {
    unsafe {
        display_transform
            .cast::<setup::Transform>()
            .write(setup::from_matrix(&display_matrix(this), None));
    }
}

// BulletObject::FixDiscontinuity
pub(crate) unsafe extern "C" fn bullet_object_fix_discontinuity(this: Ptr) {
    unsafe {
        let matrix = display_matrix(this);
        (*this.cast::<Poses>()).reset(matrix);
    }
}

// BulletObject::UpdateTransform
pub(crate) unsafe extern "C" fn bullet_object_update_transform(this: Ptr) {
    unsafe {
        let matrix = display_matrix(this);
        let history = if this.add(BULLET_OBJECT_KEEP_HISTORY).cast::<bool>().read() {
            let storage = this.add(BULLET_OBJECT_TRANSFORM_HISTORY);
            if view::elements::<64>(storage).is_empty() {
                ffi::vector_resize(storage, 1);
            }
            view::elements::<64>(storage).write_slice::<Mat4>()
        } else {
            &mut []
        };
        (*this.cast::<Poses>()).record(matrix, history);
    }
}

// BulletObject::GetInterpWeightPosition
pub(crate) unsafe extern "C" fn bullet_object_get_interp_weight_position(
    this: Ptr,
    weight: f32,
) -> crate::view::Components<3> {
    unsafe {
        let poses = &*this.cast::<Poses>();
        let mut point = [0.; 3];
        ffi::lich_body_interp_position(&poses.previous, &poses.current, weight, &mut point);
        view::Components(point)
    }
}

// BulletObject::GetInterpWeightRotation
pub(crate) unsafe extern "C" fn bullet_object_get_interp_weight_rotation(
    output: Ptr,
    this: Ptr,
    weight: f32,
) -> Ptr {
    unsafe {
        let poses = &*this.cast::<Poses>();
        let mut result = [0.; 16];
        ffi::lich_body_interp_rotation(&poses.previous, &poses.current, weight, &mut result);
        output.cast::<Mat4>().write(result);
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
            crate::internal::timer::GAME.interp(num, progress),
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
            crate::internal::timer::GAME.interp(num, progress),
        );
        output
    }
}

// BulletObject::SetRotation
pub(crate) unsafe extern "C" fn bullet_object_set_rotation(this: Ptr, rotation: Ptr) {
    unsafe {
        let body = rigid(this);
        let origin =
            &*ffi::bt_transform_get_origin(ffi::bt_collision_object_get_world_transform(body))
                .cast();
        let mut new_transform = setup::from_matrix(&*rotation.cast(), Some(origin));
        ffi::bt_collision_object_set_world_transform(body, input(&mut new_transform));
    }
}

// BulletObject::SetRotation
pub(crate) unsafe extern "C" fn bullet_object_set_rotation_2(this: Ptr, rotation: Ptr) {
    unsafe {
        let body = rigid(this);
        let origin =
            &*ffi::bt_transform_get_origin(ffi::bt_collision_object_get_world_transform(body))
                .cast();
        let mut new_transform = setup::from_quaternion(&*rotation.cast(), origin);
        ffi::bt_collision_object_set_world_transform(body, input(&mut new_transform));
    }
}

// BulletObject::SetTransform
pub(crate) unsafe extern "C" fn bullet_object_set_transform_2(this: Ptr, transform: Ptr) {
    unsafe {
        let body = rigid(this);
        let mut new_transform = setup::from_matrix(&*transform.cast(), None);
        ffi::bt_collision_object_set_world_transform(body, input(&mut new_transform));
    }
}

// BulletObject::SetMass
pub(crate) unsafe extern "C" fn bullet_object_set_mass(this: Ptr, mass: f32) {
    unsafe {
        let body = rigid(this);
        let mut inertia =
            setup::restore_inertia(&*ffi::bt_rigid_body_get_inv_inertia_diag_local(body).cast());
        ffi::bt_rigid_body_set_mass_props(body, mass, input(&mut inertia));
        ffi::bullet_object_set_gravity(this, true);
    }
}

// BulletObject::IsActive
pub(crate) unsafe extern "C" fn bullet_object_is_active(this: Ptr) -> bool {
    unsafe {
        let body = this.add(BULLET_OBJECT_BODY).cast::<Ptr>().read();
        !body.is_null() && setup::awake(ffi::bt_collision_object_get_activation_state(body))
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
