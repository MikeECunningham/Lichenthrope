// Altered Rust translation of Bullet 2.89 game-side calls.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! These slots correspond to the Rust bt_class! definitions. In particular,
//! a discrete world can be the multi-threaded subclass. Do not statically
//! dispatch stepSimulation or replace a per-instance task scheduler.
use super::super::{
    collision_world::{World, query},
    shapes::api::shape_type,
};
use super::{Ptr, method};

macro_rules! interface {
    ($class:literal; $($slot:literal => $name:ident ($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)+) => {$(
        #[doc = concat!("# Safety\nProvide a live ", $class,
            " and valid arguments for this operation. Pointers passed for output must be writable. ",
            "All returned pointers are borrowed from the simulation.")]
        #[inline]
        #[allow(clippy::too_many_arguments)]
        pub unsafe fn $name(p: Ptr, $($arg: $ty),*) $(-> $ret)? {
            unsafe {
                let f = method::<unsafe extern "C" fn(Ptr, $($ty),*) $(-> $ret)?>(p.cast(), $slot);
                f(p, $($arg),*)
            }
        }
    )+};
}

interface! { "btCollisionShape";
    6 => set_scaling(scale: Ptr);
    7 => scaling() -> Ptr;
    8 => inertia(mass: f32, out: Ptr);
    11 => set_margin(margin: f32);
    12 => margin() -> f32;
}
interface! { "btPolyhedralConvexShape";
    25 => vertex_count() -> i32;
    28 => vertex(index: i32, out: Ptr);
}
interface! { "btBroadphaseInterface";
    12 => reset_pool(dispatcher: Ptr);
}
interface! { "btConstraintSolver";
    5 => reset_solver();
}
interface! { "btStridingMeshInterface";
    4 => lock_vertices(vertices: Ptr, n: Ptr, ty: Ptr, stride: Ptr, indices: Ptr,
                       width: Ptr, count: Ptr, kind: Ptr, part: i32);
    6 => unlock_vertices(part: i32);
    7 => part_count() -> i32;
}
interface! { "btTypedConstraint";
    7 => set_param(param: i32, value: f32, axis: i32);
}
interface! { "btCollisionWorld";
    2 => update_bounds();
    8 => ray(start: Ptr, end: Ptr, callback: Ptr);
}
interface! { "btDynamicsWorld";
    14 => step(elapsed: f32, max_substeps: i32, fixed_step: f32) -> i32;
    15 => add_joint(joint: Ptr, disable_collision: bool);
    16 => remove_joint(joint: Ptr);
    19 => set_gravity(gravity: Ptr);
    23 => add_body(body: Ptr, group: i32, mask: i32);
    24 => remove_body(body: Ptr);
    26 => solver() -> Ptr;
    27 => joint_count() -> i32;
    28 => joint(index: i32) -> Ptr;
}

/// Test a pair of points without requiring callers to allocate btVector3
/// objects or initialize their spare SIMD lanes.
///
/// # Safety
/// The world must be live and frozen throughout the call. Supply a writable
/// ray result callback. Its methods may run synchronously during traversal.
#[inline]
pub unsafe fn ray_between(world: Ptr, start: [f32; 3], end: [f32; 3], callback: Ptr) {
    use super::Vector;
    let from = Vector::new(start);
    let to = Vector::new(end);
    unsafe {
        let test = method::<unsafe extern "C" fn(Ptr, &Vector, &Vector, Ptr)>(world.cast(), 8);
        test(world, &from, &to, callback);
    }
}

pub use query::{contact_filter, convex_filter, ray_filter};

/// # Safety
/// The dispatcher belongs to this world and is not yet processing contacts.
pub unsafe fn install_gimpact(dispatcher: Ptr) {
    unsafe { crate::physics::gimpact::algorithms::install(dispatcher.cast()) }
}

/// # Safety
/// Pass a live collision world and a body registered in it.
pub unsafe fn update_body_bounds(world: Ptr, body: Ptr) {
    unsafe { crate::physics::collision_world::update_aabb(world.cast(), body.cast()) }
}

/// # Safety
/// Supply a live world, body and exclusive contact callback for the whole query.
pub unsafe fn contacts_with(world: Ptr, body: Ptr, callback: Ptr) {
    unsafe { query::contact_test(world.cast(), body.cast(), callback.cast()) }
}

/// # Safety
/// Both bodies and the exclusive callback must remain live during the query.
pub unsafe fn pair_contacts(world: Ptr, a: Ptr, b: Ptr, callback: Ptr) {
    unsafe { query::contact_pair(world.cast(), a.cast(), b.cast(), callback.cast()) }
}

/// # Safety
/// Pass live transforms and an associated body, shape and exclusive ray callback.
pub unsafe fn cast_one(start: Ptr, end: Ptr, body: Ptr, shape: Ptr, world: Ptr, callback: Ptr) {
    unsafe {
        query::ray_single(&*start.cast(), &*end.cast(), body.cast(), shape.cast(),
            &*world.cast(), callback.cast())
    }
}

read!(World; broadphase = broadphase -> Ptr, dispatcher = dispatcher -> Ptr);

/// # Safety
/// Pass a live collision shape of any type.
pub unsafe fn kind(p: Ptr) -> i32 {
    unsafe { shape_type(p.cast()) }
}

/// # Safety
/// Pass a writable world that is not currently stepping.
pub unsafe fn update_all(p: Ptr, value: bool) {
    unsafe { (*p.cast::<World>()).force = value }
}

/// # Safety
/// Pass a live dynamics world and a constraint for bodies in that world.
pub unsafe fn add_colliding_joint(p: Ptr, joint: Ptr) {
    unsafe { add_joint(p, joint, false) }
}

/// # Safety
/// Pass a live world, convex shape, start and end transforms, and a
/// compatible callback whose storage outlives the synchronous cast.
pub unsafe fn sweep(p: Ptr, shape: Ptr, start: Ptr, end: Ptr, callback: Ptr) {
    unsafe {
        query::sweep(
            p.cast(),
            shape.cast(),
            &*start.cast(),
            &*end.cast(),
            callback.cast(),
            0.,
        )
    }
}

use super::{aligned, ordinary};
pub use crate::physics::dispatcher::configuration::{new_config, new_query_config};
use crate::physics::{
    bullet_world::api as discrete, dbvt::broadphase as tree, dispatcher::api as contacts,
    impulse::api as impulse,
};

/// The caller owns the broadphase and its default overlapping pair cache.
pub fn new_broadphase() -> Ptr {
    let p = ordinary::<tree::World>();
    unsafe { tree::init(p, std::ptr::null_mut()) }
    p.cast()
}

/// # Safety
/// The configuration must remain live until this dispatcher is deleted.
pub unsafe fn new_dispatcher(config: Ptr) -> Ptr {
    let p = ordinary::<contacts::Dispatcher>();
    unsafe { contacts::init(p, config.cast()) }
    p.cast()
}

/// # Safety
/// Keep the configuration and task scheduler live throughout this
/// dispatcher's lifetime and pass a positive grain size.
pub unsafe fn parallel_dispatcher(config: Ptr, grain: i32) -> Ptr {
    let p = ordinary::<contacts::Multi>();
    unsafe { contacts::multi::init(p, config.cast(), grain) }
    p.cast()
}

/// The solver has a class-specific allocator in the SDK.
pub fn new_solver() -> Ptr {
    let p = aligned::<impulse::Solver>();
    unsafe { impulse::init(p) }
    p.cast()
}

pub fn solver_pool(threads: i32) -> Ptr {
    assert!(threads > 0);
    let p = ordinary::<discrete::mt::pool::Pool>();
    unsafe { discrete::mt::pool::init(p, threads) }
    p.cast()
}

/// # Safety
/// The supplied dispatcher, broadphase, solver and configuration must all
/// remain live until the caller removes the bodies and deletes this world.
pub unsafe fn new_world(dispatcher: Ptr, tree: Ptr, solver: Ptr, config: Ptr) -> Ptr {
    let p = aligned::<discrete::Discrete>();
    unsafe {
        discrete::init(
            p,
            dispatcher.cast(),
            tree.cast(),
            solver.cast(),
            config.cast(),
        )
    }
    p.cast()
}

/// # Safety
/// Same ownership as `new_world`. Supply a solver pool and an optional
/// additional solver, and keep the scheduler live during parallel steps.
pub unsafe fn parallel_world(
    dispatcher: Ptr,
    tree: Ptr,
    pool: Ptr,
    additional: Ptr,
    config: Ptr,
) -> Ptr {
    let p = aligned::<discrete::mt::Threaded>();
    unsafe {
        discrete::mt::init(
            p.cast(),
            dispatcher.cast(),
            tree.cast(),
            pool.cast(),
            additional.cast(),
            config.cast(),
        )
    }
    p.cast()
}
