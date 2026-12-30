// Altered Rust translation of Bullet 2.89 inline accessors.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Typed operations behind the game object's opaque handles. Keep this
//! interface next to the solver's layout declarations. A reference returned
//! as a pointer must stay in the original storage, including when it is the
//! destination of the next call. Do not create a mutable reference to the
//! whole body while an argument may be one of its fields.
use super::{
    bullet_abi::Raw,
    bullet_array::method,
    bullet_memory::allocate,
    collision::cross,
    dynamics::{
        Basis, Quaternion, Transform, Vector, add,
        bodies::{INITIAL, Info, Meta, Rigid, State, object, rigid},
        inverse, orientation, rotation, rows,
    },
    manifold::api::Wrapper,
};
use std::{array::from_fn, ptr};

type Ptr = *mut u8;

macro_rules! address {
    ($owner:ty; $($name:ident = $field:ident),+ $(,)?) => {$(
        #[doc = concat!("Borrow `", stringify!($field), "` in place.\n\n# Safety\nPass a live ",
            stringify!($owner), ". The result may not outlive the owner or a storage change.")]
        #[inline]
        pub unsafe fn $name(p: Ptr) -> Ptr {
            unsafe { (&raw mut (*p.cast::<$owner>()).$field).cast() }
        }
    )+};
}

macro_rules! read {
    ($owner:ty; $($name:ident = $field:ident -> $ty:ty),+ $(,)?) => {$(
        #[doc = concat!("# Safety\nPass a live ", stringify!($owner), " with an initialized ",
            stringify!($field), ". Returned pointers are borrowed.")]
        #[inline]
        pub unsafe fn $name(p: Ptr) -> $ty {
            unsafe { (*p.cast::<$owner>()).$field as $ty }
        }
    )+};
}

/// # Safety
/// Supply uninitialized, aligned storage for a complete collision object.
pub unsafe fn init_collision_object(dst: Ptr) {
    unsafe { object::init(dst.cast()) }
}

/// # Safety
/// Pass an exclusively accessible, initialized collision object.
pub unsafe fn set_activation(body: Ptr, state: i32) {
    unsafe { object::state(&mut *body.cast(), state) }
}

/// # Safety
/// Pass an exclusively accessible, initialized collision object.
pub unsafe fn force_activation(body: Ptr, state: i32) {
    unsafe { object::force(&mut *body.cast(), state) }
}

/// # Safety
/// Pass an exclusively accessible, initialized rigid body.
pub unsafe fn set_damping(body: Ptr, linear: f32, angular: f32) {
    unsafe { rigid::damping(&mut *body.cast(), linear, angular) }
}

/// # Safety
/// Supply a live rigid body and a readable gravity vector.
pub unsafe fn set_body_gravity(body: Ptr, acceleration: Ptr) {
    unsafe { rigid::set_gravity(body.cast(), acceleration.cast()) }
}

/// # Safety
/// Supply a live rigid body and a readable inertia vector.
pub unsafe fn set_mass(body: Ptr, mass: f32, inertia: Ptr) {
    unsafe { rigid::mass(body.cast(), mass, inertia.cast()) }
}

address!(State; world = world);
address!(Rigid; linear = linear, angular = angular, tensor = tensor,
    angular_factor = ang_factor, local_inertia = inv_local);
address!(Transform; origin = origin, basis = basis);
read!(State; flags = flags -> i32, activation = activation -> i32,
    friction = friction -> f32, restitution = restitution -> f32,
    proxy = proxy -> Ptr, user = user -> Ptr, shape = shape -> Ptr);
read!(Rigid; inverse_mass = inv_mass -> f32, motion_state = motion -> Ptr);
read!(Wrapper; wrapped_world = world -> Ptr, wrapped_body = body -> Ptr, wrapped_shape = shape -> Ptr);

#[inline]
unsafe fn changed(p: Ptr) {
    // The btCollisionObject base ends inside the complete object's tail
    // padding. This address is valid even when p isn't a rigid body.
    unsafe {
        let revision = &mut (*p.cast::<State>().add(1).cast::<Meta>()).revision;
        *revision = revision.wrapping_add(1);
    }
}

macro_rules! state_setters {
    ($($name:ident($field:ident: $ty:ty) $(, $revision:ident)?;)+) => {$(
        /// # Safety
        /// Pass an exclusively accessible collision object or derived body.
        #[inline]
        pub unsafe fn $name(p: Ptr, value: $ty) {
            unsafe {
                $($revision(p);)?
                (*p.cast::<State>()).$field = value;
            }
        }
    )+};
}
state_setters! {
    set_friction(friction: f32), changed;
    set_restitution(restitution: f32), changed;
    set_flags(flags: i32);
    set_radius(radius: f32);
    set_motion_limit(motion_limit: f32);
}

macro_rules! copy_member {
    ($owner:ty; $($name:ident($field:ident: $ty:ty)),+ $(,)?) => {$(
        #[doc = concat!("# Safety\nPass a writable ", stringify!($owner), " and a readable ",
            stringify!($ty), ". Self-assignment is allowed.")]
        #[inline]
        pub unsafe fn $name(p: Ptr, value: Ptr) {
            unsafe {
                changed(p);
                ptr::copy(value.cast::<$ty>(), &raw mut (*p.cast::<$owner>()).$field, 1);
            }
        }
    )+};
}
copy_member!(State; set_world(world: Transform), set_previous(previous: Transform));
copy_member!(Rigid; set_linear(linear: Vector), set_angular(angular: Vector));

/// # Safety
/// Pass a live collision object and its new borrowed shape. Preserve the
/// virtual callback for bodies that need to update other shape state.
pub unsafe fn set_shape(p: Ptr, shape: Ptr) {
    unsafe { method::<unsafe extern "C" fn(Raw, Raw)>(p.cast(), 2)(p.cast(), shape.cast()) }
}

/// # Safety
/// Pass a live and exclusively accessible collision object.
pub unsafe fn wake(p: Ptr, force: bool) {
    unsafe { (*p.cast::<State>()).wake(force) }
}

/// # Safety
/// Same requirements as `wake`. Static and kinematic objects can stay asleep.
pub unsafe fn activate(p: Ptr) {
    unsafe { wake(p, false) }
}

/// # Safety
/// Pass a writable rigid body.
pub unsafe fn sleeping_thresholds(p: Ptr, linear: f32, angular: f32) {
    unsafe {
        let body = p.cast::<Rigid>();
        (*body).sleep_l = linear;
        (*body).sleep_a = angular;
    }
}

unsafe fn accumulate(total: *mut Vector, amount: [f32; 3], factor: *const Vector) {
    unsafe {
        let weighted = from_fn(|i| amount[i] * (*factor).xyz[i]);
        (*total).xyz = add((*total).xyz, weighted);
    }
}

/// # Safety
/// Pass a writable rigid body and a readable torque vector.
pub unsafe fn torque(p: Ptr, value: Ptr) {
    unsafe {
        let body = p.cast::<Rigid>();
        accumulate(
            &raw mut (*body).torque,
            (*value.cast::<Vector>()).xyz,
            &raw const (*body).ang_factor,
        )
    }
}

/// # Safety
/// Pass a writable rigid body, force and relative position. Both vector
/// pointers must remain readable after the central force changes.
pub unsafe fn force(p: Ptr, value: Ptr, relative: Ptr) {
    unsafe {
        let body = p.cast::<Rigid>();
        let vector = value.cast::<Vector>();
        accumulate(
            &raw mut (*body).force,
            (*vector).xyz,
            &raw const (*body).factor,
        );
        let weighted = from_fn(|i| (*vector).xyz[i] * (*body).factor.xyz[i]);
        let moment = cross((*relative.cast::<Vector>()).xyz, weighted);
        accumulate(
            &raw mut (*body).torque,
            moment,
            &raw const (*body).ang_factor,
        );
    }
}

/// # Safety
/// The destination is uninitialized construction-info storage. The source
/// inertia must be initialized and the handles valid for the body's lifetime.
pub unsafe fn construction_info(dst: Ptr, mass: f32, motion: Ptr, shape: Ptr, inertia: Ptr) {
    unsafe {
        let info = Info::new(mass, motion.cast(), shape.cast(), &*inertia.cast());
        dst.cast::<Info>().write(info)
    }
}

// Objects without a class allocator are released by ::operator delete,
// including when created in Rust and disposed through a native vtable.
pub(crate) fn ordinary<T>() -> *mut T {
    const { assert!(align_of::<T>() <= 16 && size_of::<T>() > 0) }
    super::bullet_abi::allocate_record(size_of::<T>()).cast()
}

/// All game-created physics objects with BT_DECLARE_ALIGNED_ALLOCATOR
/// use the registered Bullet allocator, including custom hooks.
pub(crate) fn aligned<T>() -> *mut T {
    const { assert!(align_of::<T>() <= 16 && size_of::<T>() > 0) }
    let p = unsafe { allocate(size_of::<T>(), 16) };
    if p.is_null() {
        std::alloc::handle_alloc_error(std::alloc::Layout::new::<T>());
    }
    p.cast()
}

/// # Safety
/// Pass a live construction record. The caller owns the resulting rigid body.
pub unsafe fn new_body(info: Ptr) -> Ptr {
    unsafe {
        let p = aligned::<Rigid>().cast::<u8>();
        rigid::init(p.cast(), &*info.cast());
        p
    }
}

/// # Safety
/// Pass null or the unique owner of an unlinked, heap-allocated object
/// with a virtual destructor in the first pair of vtable slots.
pub unsafe fn delete(p: Ptr) {
    if !p.is_null() {
        unsafe { method::<unsafe extern "C" fn(Raw)>(p.cast(), 1)(p.cast()) }
    }
}

/// # Safety
/// Pass an exclusively accessible collision object. The user pointer is
/// borrowed, and Bullet takes no ownership of the pointed-to value.
pub unsafe fn set_user(p: Ptr, user: Ptr) {
    unsafe { (*p.cast::<State>()).user = user.cast() }
}

/// The scalar default vector, quaternion and transform constructors leave
/// storage untouched. A later setter must initialize the value before use.
pub fn uninitialized(_dst: Ptr) {}

/// # Safety
/// Provide vector storage and three readable scalar addresses. Input
/// addresses can alias the destination components.
pub unsafe fn vector(dst: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    unsafe {
        let xyz = [x, y, z].map(|p| p.cast::<f32>().read());
        dst.cast::<Vector>().write(Vector::new(xyz));
    }
}

/// # Safety
/// Provide quaternion storage and four readable scalar addresses.
pub unsafe fn quaternion(dst: Ptr, x: Ptr, y: Ptr, z: Ptr, w: Ptr) {
    unsafe {
        let q = [x, y, z, w].map(|p| p.cast::<f32>().read());
        dst.cast::<Quaternion>().write(q)
    }
}

#[inline]
unsafe fn from_quaternion(q: Ptr) -> Basis {
    rotation(unsafe { q.cast::<Quaternion>().read() }).map(Vector::new)
}

/// # Safety
/// Pass transform storage, a quaternion and an origin vector.
pub unsafe fn transform(dst: Ptr, q: Ptr, origin: Ptr) {
    unsafe {
        let t = Transform {
            basis: from_quaternion(q),
            origin: origin.cast::<Vector>().read(),
        };
        dst.cast::<Transform>().write(t)
    }
}

/// # Safety
/// Both addresses must refer to transform storage. The source is initialized.
pub unsafe fn copy_transform(dst: Ptr, src: Ptr) {
    unsafe { ptr::copy(src.cast::<Transform>(), dst.cast(), 1) }
}

/// # Safety
/// Pass transform storage and a column-major matrix with position at 12..15.
/// Column padding need not be initialized.
pub unsafe fn from_gl(dst: Ptr, matrix: Ptr) {
    unsafe {
        let column = |i: usize| matrix.cast::<f32>().add(i).read();
        let basis = from_fn(|i| Vector::new(from_fn(|j| column(i + 4 * j))));
        let origin = Vector::new(from_fn(|i| column(12 + i)));
        dst.cast::<Transform>().write(Transform { basis, origin })
    }
}

/// # Safety
/// Pass writable transform storage and a vector. Only the origin changes.
pub unsafe fn set_origin(p: Ptr, source: Ptr) {
    unsafe { ptr::copy(source.cast::<Vector>(), origin(p).cast(), 1) }
}

/// # Safety
/// Pass writable transform storage and a rotation quaternion.
pub unsafe fn set_rotation(p: Ptr, q: Ptr) {
    unsafe { (&raw mut (*p.cast::<Transform>()).basis).write(from_quaternion(q)) }
}

/// # Safety
/// Pass quaternion storage and a transform with initialized basis rows.
pub unsafe fn get_rotation(dst: Ptr, p: Ptr) {
    unsafe {
        let m = rows(&(*p.cast::<Transform>()).basis);
        dst.cast::<Quaternion>().write(orientation(m))
    }
}

/// # Safety
/// Pass writable transform storage.
pub unsafe fn set_identity(dst: Ptr) {
    unsafe { dst.cast::<Transform>().write(INITIAL) }
}

/// The returned transform is read-only, as for btTransform::getIdentity.
pub fn identity() -> Ptr {
    static IDENTITY: Transform = INITIAL;
    (&raw const IDENTITY).cast_mut().cast()
}

/// # Safety
/// Pass writable basis storage and a readable 3x3 matrix.
pub unsafe fn matrix_inverse(dst: Ptr, src: Ptr) {
    unsafe {
        let m = inverse(rows(&*src.cast::<Basis>()));
        dst.cast::<Basis>().write(m.map(Vector::new))
    }
}

/// # Safety
/// The matrix must remain alive and at the same address while borrowed.
pub unsafe fn row(p: Ptr, i: i32) -> Ptr {
    assert!((0..3).contains(&i));
    unsafe { p.cast::<Vector>().add(i as usize).cast() }
}

/// # Safety
/// Pass a readable 3x3 matrix and writable vector storage.
pub unsafe fn column(dst: Ptr, p: Ptr, i: i32) {
    assert!((0..3).contains(&i));
    unsafe {
        let v = (*p.cast::<Basis>()).map(|r| r.xyz[i as usize]);
        dst.cast::<Vector>().write(Vector::new(v))
    }
}

#[path = "game_contacts.rs"]
mod contacts;
pub use contacts::*;

#[path = "game_world.rs"]
mod world_api;
pub use world_api::*;

use super::joints::api::Joint;
read!(Joint; joint_a = a -> Ptr, joint_b = b -> Ptr, joint_kind = kind -> u32);
pub use super::joints::{
    api::{pivot::game::*, point_joint::game::*},
    six::public::game::*,
};

#[path = "game_shapes.rs"]
mod shapes;
pub use super::shapes::api::auxiliary::game::*;
pub use shapes::*;

pub use super::{gimpact_shape::api::game::*, mesh_bvh::striding::indexed_mesh};

#[path = "game_motion.rs"]
mod motion_state;
pub use motion_state::new_motion;

pub use super::edges::api::game::{new_info_map, generate_edge_info};
#[path = "game_soft.rs"]
mod soft;
pub use soft::{drop_soft_info, init_soft_info, init_sparse_grid};

/// Value-based body and constraint construction. Only the object methods
/// that consume these values need access to the original engine handles.
pub mod setup {
    pub use super::super::{
        contacts_joints::{*, game_bodies::*},
        dynamics::{Transform, Vector, angular_difference},
    };
}
