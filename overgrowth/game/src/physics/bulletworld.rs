//! Physics/bulletworld from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/bulletworld.rs"]
mod ffi;
use crate::physics::body;
use lichenthrope_physics::physics::contacts;

type Vec3 = [f32; 3];
#[repr(C)]
struct Impact {
    normal: Vec3,
    true_impact: bool,
}
const _: () = {
    assert!(size_of::<Impact>() == 16 && align_of::<Impact>() == 4);
    assert!(std::mem::offset_of!(Impact, normal) == COLLIDE_INFO_NORMAL);
    assert!(std::mem::offset_of!(Impact, true_impact) == COLLIDE_INFO_TRUE_IMPACT);
};

#[inline]
unsafe fn xyz(p: Ptr) -> Vec3 {
    unsafe { p.cast::<Vec3>().read() }
}

unsafe fn slide(pos: Ptr, radius: f32, scale: Option<&Vec3>, info: Ptr) -> view::Components<3> {
    unsafe {
        let hits = view::elements::<44>(info.add(SLIDE_COLLISION_INFO_CONTACTS))
            .read_slice::<contacts::SlideContact>();
        view::Components(contacts::slide(xyz(pos), radius, scale, hits))
    }
}

use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};

const VEC3_ENTRIES: usize = 0;
const BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B: usize = 64;
const BT_MANIFOLD_POINT_M_COMBINED_FRICTION: usize = 84;
const BT_MANIFOLD_POINT_M_COMBINED_RESTITUTION: usize = 96;
const BULLET_WORLD_COLLISION_CONFIGURATION: usize = 160;
const BULLET_WORLD_COLLISION_DISPATCHER: usize = 144;
const BULLET_WORLD_BROADPHASE_INTERFACE: usize = 136;
const BULLET_WORLD_CONSTRAINT_SOLVER: usize = 152;
const BULLET_WORLD_DYNAMICS_WORLD: usize = 128;
const BULLET_WORLD_SOFT_BODY_WORLD_INFO: usize = 0;
const BT_SOFT_BODY_WORLD_INFO_M_DISPATCHER: usize = 40;
const BT_SOFT_BODY_WORLD_INFO_M_BROADPHASE: usize = 32;
const BT_SOFT_BODY_WORLD_INFO_M_SPARSESDF: usize = 64;
const BT_SOFT_BODY_WORLD_INFO_M_GRAVITY: usize = 48;
const BULLET_WORLD_DYNAMIC_OBJECTS: usize = 168;
const BULLET_WORLD_STATIC_OBJECTS: usize = 192;
const BULLET_WORLD_HULL_SHAPE_CACHE: usize = 392;
const PAIR_SECOND: usize = 32;
const BULLET_WORLD_COLLISION_REPORT: usize = 344;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const MAT4_ENTRIES: usize = 0;
const SLIDE_COLLISION_INFO_CONTACTS: usize = 0;
const CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK: usize = 12;
const CONTACT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const SWEPT_SLIDE_CALLBACK_START_POS: usize = 56;
const SWEPT_SLIDE_CALLBACK_END_POS: usize = 72;
const CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK: usize = 16;
const SWEPT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const BULLET_OBJECT_COLOR: usize = 216;
const BULLET_OBJECT_OLD_TRANSFORM: usize = 64;
const BULLET_OBJECT_TRANSFORM: usize = 0;
const BULLET_OBJECT_COM_OFFSET: usize = 188;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const SHAPE_DISPOSAL_DATA_FACES: usize = 0;
const MODEL_FACES: usize = 200;
const MODEL_VERTICES: usize = 8;
const SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY: usize = 24;
const SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP: usize = 32;
const PAIR_SECOND_2: usize = 8;
const CACHED_SHAPE_SHAPE: usize = 0;
const CACHED_SHAPE_DISPOSAL_DATA: usize = 16;
const BULLET_OBJECT_SHAPE_DISPOSAL_DATA: usize = 176;
const BULLET_OBJECT_BODY: usize = 152;
const BULLET_WORLD_TEMP_CONSTRAINTS: usize = 216;
const BULLET_WORLD_FIXED_CONSTRAINTS: usize = 240;
const BULLET_WORLD_STATIC_ENTRIES: usize = 264;
const BULLET_WORLD_VERT_INDICES: usize = 288;
const BULLET_WORLD_VERTICES: usize = 312;
const QUEUE_VIEW_WORLD: usize = 0;
const QUEUE_VIEW_ENTRIES: usize = 8;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_3: usize = 8;
const BODY_SETTINGS_FRICTION: usize = 0;
const BODY_SETTINGS_RESTITUTION: usize = 4;
const BODY_SETTINGS_SLEEP_LINEAR: usize = 8;
const BODY_SETTINGS_SLEEP_ANGULAR: usize = 12;
const BULLET_OBJECT_VISIBLE: usize = 184;
const BODY_SETTINGS_GROUP: usize = 16;
const BULLET_OBJECT_COLLISION_GROUP: usize = 200;
const BODY_SETTINGS_MASK: usize = 18;
const BULLET_OBJECT_COLLISION_FLAGS: usize = 202;
pub(crate) const BULLET_OBJECT_LINKED: usize = 228;
const BONE_CAPSULE_POINTS: usize = 76;
const BONE_CAPSULE_RADII: usize = 108;
const BONE_CAPSULE_CENTER: usize = 64;
const BONE_CAPSULE_TRANSFORM: usize = 0;
const RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK: usize = 28;
const RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION: usize = 8;
const SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL: usize = 36;
const RAY_RESULT_CALLBACK_M_COLLISION_OBJECT: usize = 16;
const RAY_RESULT_CALLBACK_M_FLAGS: usize = 32;
const BULLET_OBJECT_SHAPE: usize = 160;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL: usize = 36;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI: usize = 48;
const BT_ROTATIONAL_LIMIT_MOTOR_M_LO_LIMIT: usize = 0;
const BT_ROTATIONAL_LIMIT_MOTOR_M_HI_LIMIT: usize = 4;
const BT_POINT2_POINT_CONSTRAINT_M_SETTING: usize = 372;
const BT_CONSTRAINT_SETTING_M_IMPULSE_CLAMP: usize = 8;
const BT_CONSTRAINT_SETTING_M_TAU: usize = 0;
const BINARY_CONTACT_CALLBACK_HIT_SOMETHING: usize = 20;
const COLLIDE_INFO_NORMAL: usize = 0;
const COLLIDE_INFO_TRUE_IMPACT: usize = 12;
const MODEL_OLD_CENTER: usize = 624;
const SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO: usize = 40;
const RAY_CONTACT_INFO_POINT: usize = 8;
const RAY_CONTACT_INFO_HIT_FRACTION: usize = 32;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS: usize = 52;
const SLIDE_JOINT_FRAME: usize = 0;
const SLIDE_JOINT_BOUNDS: usize = 64;
const SLIDE_JOINT_ERP: usize = 128;
const SLIDE_JOINT_CFM: usize = 132;
const BT_TRANSLATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR: usize = 108;
const SLIDE_JOINT_TARGET: usize = 136;
const BT_TRANSLATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY: usize = 112;
const SLIDE_JOINT_FORCE: usize = 140;
const BT_TRANSLATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE: usize = 128;
const BT_ROTATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR: usize = 44;
const BT_ROTATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY: usize = 8;
const BT_ROTATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE: usize = 12;
const TRIANGLE_SHAPE_PROXYTYPE: u32 = 1u32;
const ERROR: u32 = 16u32;
const STATIC_FILTER: i32 = 2i32;
const WARNING: u32 = 8u32;
const DELETE_ON_DRAW: u32 = 0u32;
const DD_XRAY: u32 = 1u32;
const CF_CUSTOM_MATERIAL_CALLBACK: u32 = 8u32;
const FATAL: u32 = 32u32;
const K_F_FILTER_BACKFACES: u32 = 1u32;
const D6_CONSTRAINT_TYPE: u32 = 6u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const MDL_SIMPLE: u32 = 2u32;
const MDL_CENTER: u32 = 1u32;
const BT_CONSTRAINT_STOP_ERP: u32 = 2u32;
const BT_CONSTRAINT_STOP_CFM: u32 = 4u32;
const BT_CONSTRAINT_CFM: u32 = 3u32;

// RayContactPoint
pub(crate) unsafe fn ray_contact_point(
    start: Ptr,
    end: Ptr,
    fraction: f32,
) -> crate::view::Components<3> {
    unsafe { view::Components(contacts::ray_point(xyz(start), xyz(end), fraction)) }
}

// CustomMaterialCombinerCallback
#[unsafe(export_name = "lich_physics_bulletworld_rust_custom_material_combiner_callback")]
pub(crate) unsafe extern "C" fn custom_material_combiner_callback(
    cp: Ptr,
    col_obj0_wrap: Ptr,
    _part_id0: i32,
    _index0: i32,
    col_obj1_wrap: Ptr,
    _part_id1: i32,
    _index1: i32,
) -> bool {
    unsafe {
        // Mesh collisions are one-sided. Winding determines the normal even
        // when the character approaches from underneath a triangle.
        let shape = body::wrapped_shape(col_obj1_wrap);
        if body::kind(shape) == TRIANGLE_SHAPE_PROXYTYPE as i32 {
            let basis = body::basis(body::wrapped_world(col_obj1_wrap));
            let vertices = [0, 1, 2].map(|i| xyz(body::triangle_vertex(shape, i)));
            let basis = [0, 1, 2].map(|i| xyz(body::row(basis, i)));
            let [x, y, z] = contacts::triangle(vertices, basis);
            cp.add(BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B)
                .cast::<[f32; 4]>()
                .write([x, y, z, 0.0]);
        }
        let a = body::wrapped_body(col_obj0_wrap);
        let b = body::wrapped_body(col_obj1_wrap);
        let (friction, restitution) = contacts::material(
            body::friction(a),
            body::friction(b),
            body::restitution(a),
            body::restitution(b),
        );
        cp.add(BT_MANIFOLD_POINT_M_COMBINED_FRICTION)
            .cast::<f32>()
            .write(friction);
        cp.add(BT_MANIFOLD_POINT_M_COMBINED_RESTITUTION)
            .cast::<f32>()
            .write(restitution);
        true
    }
}

// BulletWorld::Init
pub(crate) unsafe extern "C" fn bullet_world_init(this: Ptr, mut parallel: bool) {
    unsafe {
        ffi::bullet_world_dispose(this);
        // (runs on the workers when parallel: it only reads the two objects and writes the contact)
        static ONCE_INSTALLED: OnceValue<1> = OnceValue::new(None);
        let installed = ONCE_INSTALLED.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                *dst.cast::<bool>() = bullet_world_init_callback(tmp.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }))
            };
        });
        {
            *installed.cast::<bool>();
        };
        *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>() =
            ffi::new_bt_default_collision_configuration();
        // Overgrowth Online (perf B3): the level's world on all cores. The collision tests
        // pair by pair (most of the step: characters' compound shapes), the islands (each
        // with the same sequential solver as before) and the integration go to the job
        // system; the broadphase and everything that calls scripts stay on this thread
        parallel = parallel && lichenthrope_physics::physics::worker_pool_installed();
        if parallel {
            *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>() =
                ffi::new_bt_collision_dispatcher_mt(
                    *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>(),
                    16i32,
                );
            ffi::bt_g_impact_collision_algorithm_register_algorithm(
                *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>(),
            );
            *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>() =
                ffi::new_bt_dbvt_broadphase();
            let solver_pool: Ptr = ffi::new_bt_constraint_solver_pool_mt(
                ffi::bt_i_task_scheduler_get_num_threads(ffi::bt_get_task_scheduler()),
            );
            *this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>() = solver_pool;
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>() =
                ffi::new_bt_discrete_dynamics_world_mt(
                    *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>(),
                    *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>(),
                    solver_pool,
                    NULL,
                    *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>(),
                );
            ffi::bt_collision_world_set_force_update_all_aabbs(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                false,
            );
            *this
                .add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
                .add(BT_SOFT_BODY_WORLD_INFO_M_DISPATCHER)
                .cast::<Ptr>() = *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>();
            *this
                .add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
                .add(BT_SOFT_BODY_WORLD_INFO_M_BROADPHASE)
                .cast::<Ptr>() = *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>();
            ffi::bt_sparse_sdf_initialize(
                this.add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
                    .add(BT_SOFT_BODY_WORLD_INFO_M_SPARSESDF),
            );
            return;
        }
        *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>() =
            ffi::new_bt_collision_dispatcher(
                *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>(),
            );
        ffi::bt_g_impact_collision_algorithm_register_algorithm(
            *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>(),
        );
        *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>() = ffi::new_bt_dbvt_broadphase();
        *this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>() =
            ffi::new_bt_sequential_impulse_constraint_solver();
        *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>() = ffi::new_bt_discrete_dynamics_world(
            *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>(),
            *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>(),
            *this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>(),
            *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>(),
        );
        ffi::bt_collision_world_set_force_update_all_aabbs(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            false,
        );
        *this
            .add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
            .add(BT_SOFT_BODY_WORLD_INFO_M_DISPATCHER)
            .cast::<Ptr>() = *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>();
        *this
            .add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
            .add(BT_SOFT_BODY_WORLD_INFO_M_BROADPHASE)
            .cast::<Ptr>() = *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>();
        ffi::bt_sparse_sdf_initialize(
            this.add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
                .add(BT_SOFT_BODY_WORLD_INFO_M_SPARSESDF),
        );
    }
}
pub(crate) unsafe extern "C" fn bullet_world_init_callback(_environment: Ptr) -> bool {
    unsafe {
        {
            *ffi::global_g_contact_added_callback().cast::<Ptr>() =
                crate::physics::bulletworld::custom_material_combiner_callback as *const () as Ptr;
            true
        }
    }
}

// BulletWorld::SetGravity
pub(crate) unsafe extern "C" fn bullet_world_set_gravity(this: Ptr, gravity: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_discrete_dynamics_world_set_gravity(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        gravity.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        gravity.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        gravity.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        ffi::bt_vector3_set_value(
            this.add(BULLET_WORLD_SOFT_BODY_WORLD_INFO)
                .add(BT_SOFT_BODY_WORLD_INFO_M_GRAVITY),
            gravity.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            gravity.wrapping_offset((1i32 as isize).wrapping_mul(4)),
            gravity.wrapping_offset((2i32 as isize).wrapping_mul(4)),
        );
    }
}

// BulletWorld::Dispose
pub(crate) unsafe extern "C" fn bullet_world_dispose(this: Ptr) {
    unsafe {
        if !(*this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>()).is_null() {
            // Delete all constraints
            let num_constraints: i32 = ffi::bt_discrete_dynamics_world_get_num_constraints(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            );
            if num_constraints > 0i32 {
                {
                    crate::logging::Line::new(ERROR, b"__", b"contacts.cpp", 250)
                        .bytes(b"There are still ")
                        .number((num_constraints) as i32)
                        .bytes(b" joints in the dynamics_world_, should be cleaned up from where they were created. ")
                        .bytes(b"It can't be done from here, because constraints have to be cleared before their objects.")
                        .newline();
                }
            }
        }
        ffi::delete_bt_discrete_dynamics_world(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
        );
        *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>() = NULL;
        ffi::delete_bt_constraint_solver(*this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>());
        *this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>() = NULL;
        ffi::delete_bt_broadphase_interface(
            *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>(),
        );
        *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>() = NULL;
        ffi::delete_bt_collision_dispatcher(
            *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>(),
        );
        *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>() = NULL;
        ffi::delete_bt_default_collision_configuration(
            *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>(),
        );
        *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>() = NULL;
        {
            let range1: Ptr = this.add(BULLET_WORLD_DYNAMIC_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let object: Ptr = *ffi::list_iterator_star(begin1).cast::<Ptr>();
                    {
                        ffi::bullet_object_dispose(object);
                        ffi::delete_bullet_object(object);
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::list_clear(this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
        {
            let range1_2: Ptr = this.add(BULLET_WORLD_STATIC_OBJECTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::list_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::list_end(dst, range1_2);
            });
            while ffi::std_different(begin1_2, end1_2) {
                {
                    let object_2: Ptr = *ffi::list_iterator_star(begin1_2).cast::<Ptr>();
                    {
                        ffi::bullet_object_dispose(object_2);
                        ffi::delete_bullet_object(object_2);
                    }
                }
                ffi::list_iterator_next(begin1_2);
            }
        }
        ffi::list_clear(this.add(BULLET_WORLD_STATIC_OBJECTS));
        {
            let range1_3: Ptr = this.add(BULLET_WORLD_HULL_SHAPE_CACHE);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end(dst, range1_3);
            });
            while ffi::std_different_2(begin1_3, end1_3) {
                {
                    let it: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        ffi::delete_bt_convex_hull_shape(*it.add(PAIR_SECOND).cast::<Ptr>());
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
        ffi::map_clear(this.add(BULLET_WORLD_HULL_SHAPE_CACHE));
    }
}

pub(crate) mod step;

pub(crate) unsafe extern "C" fn bullet_world_update(this: Ptr, timestep: f32) {
    unsafe { step::update(this, timestep) }
}

// BulletWorld::GetConvexHullCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_convex_hull_collisions(
    this: Ptr,
    path: Ptr,
    transform: Ptr,
    cb: Ptr,
) {
    unsafe {
        ffi::bullet_world_get_shape_collisions(
            this,
            transform,
            ffi::bullet_world_get_hull_shape(this, path),
            cb,
        );
    }
}

// BulletWorld::GetSphereCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_sphere_collisions(
    this: Ptr,
    pos: Ptr,
    radius: f32,
    cb: Ptr,
) {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_bt_sphere_shape)));
        let shape = shape_storage.create(|dst| {
            ffi::init_bt_sphere_shape(dst, radius);
        });
        ffi::bullet_world_get_shape_collisions_2(this, pos, shape, cb);
    }
}

// BulletWorld::GetScaledSphereCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_scaled_sphere_collisions(
    this: Ptr,
    pos: Ptr,
    radius: f32,
    scale: Ptr,
    callback: Ptr,
) {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_bt_sphere_shape)));
        let shape = shape_storage.create(|dst| {
            ffi::init_bt_sphere_shape(dst, radius);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_convex_internal_shape_set_local_scaling(
                shape,
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        scale.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        scale.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        scale.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        ffi::bullet_world_get_shape_collisions_2(this, pos, shape, callback);
    }
}

// BulletWorld::GetCylinderCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_cylinder_collisions(
    this: Ptr,
    pos: Ptr,
    mut radius: f32,
    height: f32,
    callback: Ptr,
) {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_bt_cylinder_shape)));
        let shape = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            shape_storage.create(|dst| {
                ffi::init_bt_cylinder_shape(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::init_bt_vector3(
                            dst,
                            (&raw mut radius).cast::<u8>(),
                            tmp.put(height * 0.5f32),
                            (&raw mut radius).cast::<u8>(),
                        );
                    }),
                );
            })
        };
        ffi::bullet_world_get_shape_collisions_2(this, pos, shape, callback);
    }
}

// BulletWorld::GetShapeCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_shape_collisions(
    this: Ptr,
    pos: Ptr,
    shape: Ptr,
    callback: Ptr,
) {
    unsafe {
        let transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let transform = transform_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bt_transform_set_identity(transform);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_transform_set_origin(
                transform,
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        pos.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        pos.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        pos.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        let temp_object_storage =
            std::pin::pin!(Storage::<376>::new(Some(ffi::drop_bt_collision_object)));
        let temp_object = temp_object_storage.create(|dst| {
            ffi::init_bt_collision_object(dst);
        });
        ffi::bt_collision_object_set_collision_shape(temp_object, shape);
        ffi::validate_transform(transform);
        ffi::bt_collision_object_set_world_transform(temp_object, transform);
        ffi::bt_collision_world_contact_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            temp_object,
            callback,
        );
    }
}

// BulletWorld::GetShapeCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_shape_collisions_2(
    this: Ptr,
    transform: Ptr,
    shape: Ptr,
    callback: Ptr,
) {
    unsafe {
        let bt_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let bt_transform = bt_transform_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bt_transform_set_from_open_gl_matrix(bt_transform, transform.add(MAT4_ENTRIES));
        let temp_object_storage =
            std::pin::pin!(Storage::<376>::new(Some(ffi::drop_bt_collision_object)));
        let temp_object = temp_object_storage.create(|dst| {
            ffi::init_bt_collision_object(dst);
        });
        ffi::bt_collision_object_set_collision_shape(temp_object, shape);
        ffi::validate_transform(bt_transform);
        ffi::bt_collision_object_set_world_transform(temp_object, bt_transform);
        ffi::bt_collision_world_contact_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            temp_object,
            callback,
        );
    }
}

// BulletWorld::ApplySphereSlide
pub(crate) unsafe extern "C" fn bullet_world_apply_sphere_slide(
    _this: Ptr,
    pos: Ptr,
    radius: f32,
    info: Ptr,
) -> crate::view::Components<3> {
    unsafe { slide(pos, radius, None, info) }
}

// BulletWorld::ApplyScaledSphereSlide
pub(crate) unsafe extern "C" fn bullet_world_apply_scaled_sphere_slide(
    _this: Ptr,
    pos: Ptr,
    radius: f32,
    scale: Ptr,
    info: Ptr,
) -> crate::view::Components<3> {
    unsafe { slide(pos, radius, Some(&xyz(scale)), info) }
}

// BulletWorld::CheckSphereCollisionSlide
pub(crate) unsafe extern "C" fn bullet_world_check_sphere_collision_slide(
    this: Ptr,
    pos: Ptr,
    radius: f32,
) -> crate::view::Components<3> {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_slide_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        ffi::bullet_world_get_sphere_collisions(this, pos, radius, cb);
        ffi::bullet_world_apply_sphere_slide(
            this,
            pos,
            radius,
            cb.add(CONTACT_SLIDE_CALLBACK_COLLISION_INFO),
        )
    }
}

// BulletWorld::GetSweptSphereCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_swept_sphere_collisions(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    radius: f32,
    callback: Ptr,
) {
    unsafe {
        let sphere_shape_storage =
            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_bt_sphere_shape)));
        let sphere_shape = sphere_shape_storage.create(|dst| {
            ffi::init_bt_sphere_shape(dst, radius);
        });
        ffi::bullet_world_get_swept_shape_collisions(this, start, end, sphere_shape, callback);
    }
}

// BulletWorld::GetSweptCylinderCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_swept_cylinder_collisions(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    mut radius: f32,
    height: f32,
    callback: Ptr,
) {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_bt_cylinder_shape)));
        let shape = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            shape_storage.create(|dst| {
                ffi::init_bt_cylinder_shape(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::init_bt_vector3(
                            dst,
                            (&raw mut radius).cast::<u8>(),
                            tmp.put(height * 0.5f32),
                            (&raw mut radius).cast::<u8>(),
                        );
                    }),
                );
            })
        };
        ffi::bullet_world_get_swept_shape_collisions(this, start, end, shape, callback);
    }
}

// BulletWorld::GetSweptShapeCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_swept_shape_collisions(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    shape: Ptr,
    callback: Ptr,
) {
    unsafe {
        let start_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let start_transform = start_transform_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bt_transform_set_identity(start_transform);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_transform_set_origin(
                start_transform,
                tmp.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        let end_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let end_transform = end_transform_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bt_transform_set_identity(end_transform);
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_transform_set_origin(
                end_transform,
                tmp_2.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_vector3_assign_2(
                callback.add(SWEPT_SLIDE_CALLBACK_START_POS),
                tmp_3.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_vector3_assign_2(
                callback.add(SWEPT_SLIDE_CALLBACK_END_POS),
                tmp_4.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                    );
                }),
            );
        }
        // TODO: If distance between start and pos is really small, we should do a non-sweep collision check here.
        // there doesn' seem to be a trivial replacement, so for now, let's try and just not do the collisions check.
        // The reason why is that bullet will throw an assertion if we do.
        if contacts::valid_sweep(xyz(start), xyz(end)) {
            ffi::bt_collision_world_convex_sweep_test(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                shape,
                start_transform,
                end_transform,
                callback,
            );
        } else {
            loop {
                {
                    static mut once: bool = true;
                    if once {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"contacts.cpp", 521)
                                .bytes(b"Tried to do an invalid sweep collision check with a zero distance between start and end")
                                .newline();
                        }
                        once = false;
                    }
                }
                if !false {
                    break;
                }
            }
        }
    }
}

// BulletWorld::GetSweptBoxCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_swept_box_collisions(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    dimensions: Ptr,
    callback: Ptr,
) {
    unsafe {
        let box_shape_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_bt_box_shape)));
        let box_shape = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            box_shape_storage.create(|dst| {
                ffi::init_bt_box_shape(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::init_bt_vector3(
                            dst,
                            tmp.put(
                                *(dimensions.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 0.5f32,
                            ),
                            tmp_2.put(
                                *(dimensions.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 0.5f32,
                            ),
                            tmp_3.put(
                                *(dimensions.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 0.5f32,
                            ),
                        );
                    }),
                );
            })
        };
        ffi::bullet_world_get_swept_shape_collisions(this, start, end, box_shape, callback);
    }
}

// BulletWorld::CheckCapsuleCollisionSlide
pub(crate) unsafe extern "C" fn bullet_world_check_capsule_collision_slide(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    radius: f32,
) -> crate::view::Components<3> {
    unsafe {
        let callback_storage =
            std::pin::pin!(Storage::<88>::new(Some(ffi::drop_swept_slide_callback)));
        let callback = callback_storage.create(|dst| {
            ffi::init_swept_slide_callback(dst);
        });
        *callback
            .add(CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        ffi::bullet_world_get_swept_sphere_collisions(this, start, end, radius, callback);
        ffi::bullet_world_apply_sphere_slide(
            this,
            end,
            radius,
            callback.add(SWEPT_SLIDE_CALLBACK_COLLISION_INFO),
        )
    }
}

// DrawBulletObject
pub(crate) unsafe extern "C" fn draw_bullet_object(object: Ptr) {
    unsafe {
        if !ffi::bullet_object_is_visible(object) {
            return;
        }
        let debug_draw: Ptr = ffi::debug_draw_instance();
        let shaders: Ptr = ffi::shaders_instance();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_tint"));
                }),
                tmp_2.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(object.add(BULLET_OBJECT_COLOR)).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                    })
                    .store(dst);
                }),
            );
        }
        let old_transform: Ptr = object.add(BULLET_OBJECT_OLD_TRANSFORM);
        let new_transform: Ptr = object.add(BULLET_OBJECT_TRANSFORM);
        let interp_storage = std::pin::pin!(Storage::<64>::new(None));
        let interp = {
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            interp_storage.create(|dst| {
                ffi::mix(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::init_mat4(dst, old_transform);
                    }),
                    tmp_4.create(|dst| {
                        ffi::init_mat4(dst, new_transform);
                    }),
                    ffi::timer_get_interp_weight(ffi::global_game_timer()),
                );
            })
        };
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_add_translation(
                interp,
                tmp_5.create(|dst| {
                    ffi::mat4_get_rotatedvec3(interp, object.add(BULLET_OBJECT_COM_OFFSET))
                        .store(dst);
                }),
            );
        }
        // Add cross at center of mass
        let com_length: f32 = 0.01_f32;
        {
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_line(
                debug_draw,
                tmp_7.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_6.create(|dst| {
                            (view::Components::<3>([-com_length, (0i32 as f32), (0i32 as f32)]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_9.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_8.create(|dst| {
                            (view::Components::<3>([com_length, (0i32 as f32), (0i32 as f32)]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_11.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp_10.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                DELETE_ON_DRAW,
                tmp_12.put(DD_XRAY),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_line(
                debug_draw,
                tmp_14.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_13.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), -com_length, (0i32 as f32)]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_16.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_15.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), com_length, (0i32 as f32)]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_18.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp_17.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                DELETE_ON_DRAW,
                tmp_19.put(DD_XRAY),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_line(
                debug_draw,
                tmp_21.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_20.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), (0i32 as f32), -com_length]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_23.create(|dst| {
                    ffi::mat4_star(
                        interp,
                        tmp_22.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), (0i32 as f32), com_length]))
                                .store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_25.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp_24.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                DELETE_ON_DRAW,
                tmp_26.put(DD_XRAY),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_27.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"model_mat"));
                }),
                ffi::mat4_as_const_float(interp),
            );
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_29 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat3(
                shaders,
                tmp_28.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"model_rotation_mat"));
                }),
                ffi::mat4_as_const_float(tmp_29.create(|dst| {
                    ffi::mat4_get_rotation_part(dst, interp);
                })),
            );
        }
    }
}

// BulletWorld::Draw
pub(crate) unsafe extern "C" fn bullet_world_draw(this: Ptr, light_cube: Ptr) {
    unsafe {
        let shaders: Ptr = ffi::shaders_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
        ffi::graphics_set_gl_state(graphics, gl_state);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_program(
                shaders,
                ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"cubemapdiffuse"));
                    }),
                ),
            );
        }
        ffi::textures_bind_texture(textures, light_cube, 2i32);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_pos"));
                }),
                tmp_3.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(tmp_7.create(|dst| {
                    ffi::mat4_star_2(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::camera_get_proj_matrix(dst, cam);
                        }),
                        tmp_6.create(|dst| {
                            ffi::camera_get_view_matrix(dst, cam);
                        }),
                    );
                })),
            );
        }
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp_8.create(|dst| {
                                ffi::mat4_star_2(
                                    dst,
                                    cam.add(CAMERA_BIAS_MATRIX),
                                    array_element::<64>(
                                        graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                                        i as isize,
                                    ),
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            {
                let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    view::elements::<64>(shadow_matrix).get(3i32 as u64),
                    tmp_9.create(|dst| {
                        ffi::mat4_star_2(
                            dst,
                            cam.add(CAMERA_BIAS_MATRIX),
                            graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                        );
                    }),
                );
            }
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4_array(
                shaders,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                }),
                shadow_matrix,
            );
        }
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_list_iterator(dst);
        });
        {
            {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                ffi::list_iterator_assign(
                    iter,
                    tmp_11.create(|dst| {
                        ffi::list_begin(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                    }),
                );
            }
            while {
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_13.create(|dst| {
                        ffi::list_end(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                    }),
                )
            } {
                {
                    let object: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
                    ffi::draw_bullet_object(object);
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_12.create(|dst| {
                        ffi::list_iterator_next_2(dst, iter, 0i32);
                    });
                }
            }
        }
        {
            {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                ffi::list_iterator_assign(
                    iter,
                    tmp_14.create(|dst| {
                        ffi::list_begin(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                    }),
                );
            }
            while {
                let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_16.create(|dst| {
                        ffi::list_end(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                    }),
                )
            } {
                {
                    let object_2: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
                    ffi::draw_bullet_object(object_2);
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_15.create(|dst| {
                        ffi::list_iterator_next_2(dst, iter, 0i32);
                    });
                }
            }
        }
    }
}

// BulletWorld::CreateMeshShape
pub(crate) unsafe extern "C" fn bullet_world_create_mesh_shape(
    _this: Ptr,
    the_mesh: Ptr,
    data: Ptr,
) -> Ptr {
    unsafe {
        let _p622 = crate::graphics::frame_timers::zone(c"CreateMeshShape");
        let mesh: Ptr = the_mesh;
        let index_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        let vertex_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        let faces: Ptr = data.add(SHAPE_DISPOSAL_DATA_FACES);
        ffi::vector_resize_2(faces, view::elements::<4>(mesh.add(MODEL_FACES)).len());
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<4>(faces).len() {
                {
                    *(view::elements::<4>(faces).get(i as u64)).cast::<i32>() =
                        *(view::elements::<4>(mesh.add(MODEL_FACES)).get(i as u64)).cast::<u32>()
                            as i32;
                }
                i = i.wrapping_add(1u32);
            }
        }
        *data.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>() =
            ffi::new_bt_triangle_index_vertex_array(
                (view::elements::<4>(mesh.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64) as i32,
                view::elements::<4>(faces).get(0i32 as u64),
                index_stride,
                (view::elements::<4>(mesh.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64)
                    as i32,
                view::elements::<4>(mesh.add(MODEL_VERTICES)).get(0i32 as u64),
                vertex_stride,
            );
        let shape: Ptr = ffi::new_bt_bvh_triangle_mesh_shape(
            *data.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>(),
            true,
        );
        *data
            .add(SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP)
            .cast::<Ptr>() = ffi::new_bt_triangle_info_map();
        ffi::bt_generate_internal_edge_info(
            shape,
            *data
                .add(SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP)
                .cast::<Ptr>(),
        );
        shape
    }
}

// BulletWorld::CreateDynamicMeshShape
pub(crate) unsafe extern "C" fn bullet_world_create_dynamic_mesh_shape(
    indices: Ptr,
    vertices: Ptr,
    data: Ptr,
) -> Ptr {
    unsafe {
        let index_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        let vertex_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        *data.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>() =
            ffi::new_bt_triangle_index_vertex_array(
                (view::elements::<4>(indices).len()).wrapping_div(3i32 as u64) as i32,
                view::elements::<4>(indices).first,
                index_stride,
                (view::elements::<4>(vertices).len()).wrapping_div(3i32 as u64) as i32,
                view::elements::<4>(vertices).first,
                vertex_stride,
            );
        let shape: Ptr = ffi::new_bt_g_impact_mesh_shape(
            *data.add(SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY).cast::<Ptr>(),
        );
        ffi::bt_g_impact_shape_interface_update_bound(shape);
        shape
    }
}

// BulletWorld::CreateStaticMesh
pub(crate) unsafe extern "C" fn bullet_world_create_static_mesh(
    this: Ptr,
    the_mesh: Ptr,
    mut id: i32,
    flags: u8,
) -> Ptr {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr(dst);
        });
        let mut sdd: Ptr = NULL;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_cached_mesh_shapes(),
                (&raw mut id).cast::<u8>(),
            );
        });
        if id == 1i32.wrapping_neg() {
            sdd = ffi::new_shape_disposal_data();
            ffi::shared_ptr_reset(
                shape,
                ffi::bullet_world_create_mesh_shape(this, the_mesh, sdd),
            );
        } else {
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, ffi::global_cached_mesh_shapes());
                    }),
                )
            } {
                let cached_shape: Ptr = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND_2);
                {
                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shared_ptr_reset_2(
                        shape,
                        ffi::new_bt_scaled_bvh_triangle_mesh_shape(
                            ffi::shared_ptr_get(cached_shape.add(CACHED_SHAPE_SHAPE)),
                            tmp_5.create(|dst| {
                                ffi::init_bt_vector3(
                                    dst,
                                    tmp_2.put(1.0f32),
                                    tmp_3.put(1.0f32),
                                    tmp_4.put(1.0f32),
                                );
                            }),
                        ),
                    );
                }
            } else {
                let cached_shape_2: Ptr =
                    ffi::map_at_2(ffi::global_cached_mesh_shapes(), (&raw mut id).cast::<u8>());
                ffi::shared_ptr_reset(
                    cached_shape_2.add(CACHED_SHAPE_SHAPE),
                    ffi::bullet_world_create_mesh_shape(
                        this,
                        the_mesh,
                        cached_shape_2.add(CACHED_SHAPE_DISPOSAL_DATA),
                    ),
                );
                {
                    let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shared_ptr_reset_2(
                        shape,
                        ffi::new_bt_scaled_bvh_triangle_mesh_shape(
                            ffi::shared_ptr_get(cached_shape_2.add(CACHED_SHAPE_SHAPE)),
                            tmp_9.create(|dst| {
                                ffi::init_bt_vector3(
                                    dst,
                                    tmp_6.put(1.0f32),
                                    tmp_7.put(1.0f32),
                                    tmp_8.put(1.0f32),
                                );
                            }),
                        ),
                    );
                }
            }
        }
        let obj: Ptr = {
            let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body(
                this,
                tmp_10.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                0.0f32,
                flags,
            )
        };
        if !sdd.is_null() {
            ffi::unique_ptr_reset(obj.add(BULLET_OBJECT_SHAPE_DISPOSAL_DATA), sdd);
        }
        ffi::bt_collision_object_set_collision_flags(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ffi::bt_collision_object_get_collision_flags(
                *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ) | (CF_CUSTOM_MATERIAL_CALLBACK as i32),
        );
        obj
    }
}

// BulletWorld::BulletWorld
pub(crate) unsafe fn initialize_bullet_world_bullet_world(this: Ptr) {
    unsafe {
        ffi::init_bt_soft_body_world_info(this.add(BULLET_WORLD_SOFT_BODY_WORLD_INFO));
        *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>() = NULL;
        *this.add(BULLET_WORLD_BROADPHASE_INTERFACE).cast::<Ptr>() = NULL;
        *this.add(BULLET_WORLD_COLLISION_DISPATCHER).cast::<Ptr>() = NULL;
        *this.add(BULLET_WORLD_CONSTRAINT_SOLVER).cast::<Ptr>() = NULL;
        *this.add(BULLET_WORLD_COLLISION_CONFIGURATION).cast::<Ptr>() = NULL;
        ffi::init_list(this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
        ffi::init_list(this.add(BULLET_WORLD_STATIC_OBJECTS));
        ffi::init_vector_2(this.add(BULLET_WORLD_TEMP_CONSTRAINTS));
        ffi::init_vector_2(this.add(BULLET_WORLD_FIXED_CONSTRAINTS));
        ffi::init_vector_3(this.add(BULLET_WORLD_STATIC_ENTRIES));
        ffi::init_vector_4(this.add(BULLET_WORLD_VERT_INDICES));
        ffi::init_vector_5(this.add(BULLET_WORLD_VERTICES));
        ffi::init_map(this.add(BULLET_WORLD_COLLISION_REPORT));
        ffi::init_map_2(this.add(BULLET_WORLD_HULL_SHAPE_CACHE));
    }
}

// BulletWorld::~BulletWorld
#[unsafe(export_name = "_ZN11BulletWorldD1Ev")]
pub(crate) unsafe extern "C" fn destroy_bullet_world_bullet_world(this: Ptr) {
    unsafe {
        ffi::bullet_world_dispose(this);
        // Members unwind in reverse construction order. Dispose clears
        // object ownership but does not release the vector allocations or
        // the contact sets from the previous report.
        ffi::map_clear(this.add(BULLET_WORLD_HULL_SHAPE_CACHE));
        ffi::map_clear_2(this.add(BULLET_WORLD_COLLISION_REPORT));
        for offset in [
            BULLET_WORLD_VERTICES,
            BULLET_WORLD_VERT_INDICES,
            BULLET_WORLD_STATIC_ENTRIES,
            BULLET_WORLD_FIXED_CONSTRAINTS,
            BULLET_WORLD_TEMP_CONSTRAINTS,
        ] {
            view::owners::free(this.add(offset));
        }
        ffi::list_clear(this.add(BULLET_WORLD_STATIC_OBJECTS));
        ffi::list_clear(this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
        crate::physics::body::drop_soft_info(this.add(BULLET_WORLD_SOFT_BODY_WORLD_INFO));
    }
}
#[unsafe(export_name = "_ZN11BulletWorldD2Ev")]
pub(crate) unsafe extern "C" fn base_destroy_bullet_world_bullet_world(this: Ptr) {
    unsafe {
        destroy_bullet_world_bullet_world(this);
    }
}

// (anonymous namespace)::releaseJoints
pub(crate) unsafe extern "C" fn anonymous_namespace_release_joints(
    world: Ptr,
    entries: Ptr,
    owner: Ptr,
) {
    unsafe {
        let queue_storage = std::pin::pin!(Storage::<16>::new(None));
        let queue = queue_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(QUEUE_VIEW_WORLD).cast::<Ptr>() = world;
                *dst.add(QUEUE_VIEW_ENTRIES).cast::<Ptr>() = entries;
            };
        });
        {
            let _tmp = std::pin::pin!(Storage::<1>::new(None));
            let _tmp_2 = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_game_constraints(
                queue,
                owner,
                view::elements::<16>(entries).len(),
                anonymous_namespace_release_joints_callback as *const () as Ptr,
                anonymous_namespace_release_joints_callback_2 as *const () as Ptr,
            );
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_release_joints_callback(q: Ptr, i: u64) -> Ptr {
    unsafe {
        {
            *((view::elements::<16>(*q.add(QUEUE_VIEW_ENTRIES).cast::<Ptr>()).get(i))
                .add(PAIR_FIRST))
            .cast::<Ptr>()
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_release_joints_callback_2(q: Ptr, i: u64) {
    unsafe {
        {
            let joint: Ptr = (view::elements::<16>(*q.add(QUEUE_VIEW_ENTRIES).cast::<Ptr>())
                .get(i))
            .add(PAIR_SECOND_3);
            if !(*joint.cast::<Ptr>()).is_null() {
                ffi::bt_discrete_dynamics_world_remove_constraint(
                    *q.add(QUEUE_VIEW_WORLD).cast::<Ptr>(),
                    *joint.cast::<Ptr>(),
                );
                ffi::delete_bt_typed_constraint(*joint.cast::<Ptr>());
                *joint.cast::<Ptr>() = NULL;
            }
        }
    }
}

// BulletWorld::CreateRigidBody
pub(crate) unsafe extern "C" fn bullet_world_create_rigid_body(
    this: Ptr,
    shape: Ptr,
    mass: f32,
    flags: u8,
    _com: Ptr,
) -> Ptr {
    unsafe {
        let settings_storage = std::pin::pin!(Storage::<20>::new(None));
        let settings = settings_storage.create(|dst| {
            zero_bytes(dst, 20);
        });
        let dynamic: bool = ffi::anonymous_namespace_lich_game_body(mass, flags, settings);
        let inertia_storage = std::pin::pin!(Storage::<16>::new(None));
        let inertia = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            inertia_storage.create(|dst| {
                ffi::init_bt_vector3(
                    dst,
                    tmp.put(0i32 as f32),
                    tmp_2.put(0i32 as f32),
                    tmp_3.put(0i32 as f32),
                );
            })
        };
        if dynamic {
            ffi::bt_collision_shape_calculate_local_inertia(
                ffi::shared_ptr_access_get(shape),
                mass,
                inertia,
            );
        }
        let motion: Ptr = ffi::new_bt_default_motion_state(ffi::bt_transform_get_identity());
        let info_storage = std::pin::pin!(Storage::<160>::new(None));
        let info = info_storage.create(|dst| {
            ffi::init_bt_rigid_body_construction_info(
                dst,
                mass,
                motion,
                ffi::shared_ptr_get(shape),
                inertia,
            );
        });
        let body: Ptr = ffi::new_bt_rigid_body(info);
        ffi::bt_collision_object_set_friction(
            body,
            *settings.add(BODY_SETTINGS_FRICTION).cast::<f32>(),
        );
        ffi::bt_collision_object_set_restitution(
            body,
            *settings.add(BODY_SETTINGS_RESTITUTION).cast::<f32>(),
        );
        ffi::bt_rigid_body_set_sleeping_thresholds(
            body,
            *settings.add(BODY_SETTINGS_SLEEP_LINEAR).cast::<f32>(),
            *settings.add(BODY_SETTINGS_SLEEP_ANGULAR).cast::<f32>(),
        );
        let mut object: Ptr = ffi::new_bullet_object();
        ffi::list_push_back(
            if dynamic {
                this.add(BULLET_WORLD_DYNAMIC_OBJECTS)
            } else {
                this.add(BULLET_WORLD_STATIC_OBJECTS)
            },
            (&raw mut object).cast::<u8>(),
        );
        *object.add(BULLET_OBJECT_BODY).cast::<Ptr>() = body;
        {
            let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_object_set_shape(
                object,
                tmp_4.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
            );
        }
        *object.add(BULLET_OBJECT_VISIBLE).cast::<bool>() = true;
        *object.add(BULLET_OBJECT_COLLISION_GROUP).cast::<i16>() =
            *settings.add(BODY_SETTINGS_GROUP).cast::<i16>();
        *object.add(BULLET_OBJECT_COLLISION_FLAGS).cast::<i16>() =
            *settings.add(BODY_SETTINGS_MASK).cast::<i16>();
        ffi::bt_discrete_dynamics_world_add_rigid_body(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            body,
            *settings.add(BODY_SETTINGS_GROUP).cast::<i16>() as i32,
            *settings.add(BODY_SETTINGS_MASK).cast::<i16>() as i32,
        );
        *object.add(BULLET_OBJECT_LINKED).cast::<bool>() = true;
        ffi::bt_collision_object_set_user_pointer(body, object);
        object
    }
}

// GetBoneMat
pub(crate) unsafe extern "C" fn get_bone_mat(output: Ptr, start: Ptr, end: Ptr) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<64>::new(None));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_mat4_2(dst);
        });
        ffi::anonymous_namespace_lich_game_bone_matrix(
            start.add(VEC3_ENTRIES),
            end.add(VEC3_ENTRIES),
            out_value.add(MAT4_ENTRIES),
        );
        ffi::init_mat4(output, out_value);
        output
    }
}

// BulletWorld::GetCapsuleTransform
pub(crate) unsafe extern "C" fn bullet_world_get_capsule_transform(
    output: Ptr,
    mut start: crate::view::Components<3>,
    mut end: crate::view::Components<3>,
) -> Ptr {
    let start = (&raw mut start).cast::<u8>();
    let end = (&raw mut end).cast::<u8>();
    unsafe {
        ffi::get_bone_mat(output, start, end);
        output
    }
}

// BulletWorld::CreateCapsule
pub(crate) unsafe extern "C" fn bullet_world_create_capsule(
    this: Ptr,
    mut start: crate::view::Components<3>,
    mut end: crate::view::Components<3>,
    radius: f32,
    mass: f32,
    flags: u8,
    _com: Ptr,
) -> Ptr {
    let start = (&raw mut start).cast::<u8>();
    let end = (&raw mut end).cast::<u8>();
    unsafe {
        let params_storage = std::pin::pin!(Storage::<116>::new(None));
        let params = params_storage.create(|dst| {
            ffi::anonymous_namespace_lich_game_capsule(
                start.add(VEC3_ENTRIES),
                end.add(VEC3_ENTRIES),
                radius,
                dst,
            );
        });
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_4(
                dst,
                ffi::new_bt_multi_sphere_shape(
                    params.add(BONE_CAPSULE_POINTS),
                    params.add(BONE_CAPSULE_RADII),
                    2i32,
                ),
            );
        });
        let offset_storage = std::pin::pin!(Storage::<12>::new(None));
        let offset = offset_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let object: Ptr = {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body_3(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                mass,
                flags,
                offset,
            )
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bullet_object_set_transform(
                object,
                tmp_2.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(params.add(BONE_CAPSULE_CENTER)).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                params.add(BONE_CAPSULE_TRANSFORM),
                tmp_3.create(|dst| {
                    (view::Components::<4>::splat(1.0f32)).store(dst);
                }),
            );
        }
        object
    }
}

// BulletWorld::CreateBox
pub(crate) unsafe extern "C" fn bullet_world_create_box(
    this: Ptr,
    position: Ptr,
    dimensions: Ptr,
    flags: u8,
) -> Ptr {
    unsafe {
        let half_storage = std::pin::pin!(Storage::<16>::new(None));
        let half = half_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let mass: f32 =
            ffi::anonymous_namespace_lich_game_primitive(flags, dimensions.add(VEC3_ENTRIES), half);
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_5(dst, ffi::new_bt_box_shape(half));
        });
        let object: Ptr = {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                mass,
                flags,
            )
        };
        ffi::bullet_object_set_position(object, position);
        object
    }
}

// BulletWorld::CreateSphere
pub(crate) unsafe extern "C" fn bullet_world_create_sphere(
    this: Ptr,
    position: Ptr,
    radius: f32,
    flags: u8,
) -> Ptr {
    unsafe {
        let mass: f32 = ffi::anonymous_namespace_lich_game_primitive(flags, NULL, NULL);
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_6(dst, ffi::new_bt_sphere_shape(radius));
        });
        let object: Ptr = {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                mass,
                flags,
            )
        };
        ffi::bullet_object_set_position(object, position);
        object
    }
}

// BulletWorld::RemoveObject
pub(crate) unsafe extern "C" fn bullet_world_remove_object(this: Ptr, bullet_object: Ptr) {
    unsafe {
        if (*bullet_object.cast::<Ptr>()).is_null() {
            return;
        }
        ffi::bullet_world_unlink_object(this, *bullet_object.cast::<Ptr>());
        ffi::bullet_object_dispose(*bullet_object.cast::<Ptr>());
        ffi::delete_bullet_object(*bullet_object.cast::<Ptr>());
        *bullet_object.cast::<Ptr>() = NULL;
    }
}

// BulletWorld::UnlinkObject
pub(crate) unsafe extern "C" fn bullet_world_unlink_object(this: Ptr, mut bullet_object: Ptr) {
    unsafe {
        ffi::anonymous_namespace_release_joints(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            this.add(BULLET_WORLD_TEMP_CONSTRAINTS),
            bullet_object,
        );
        ffi::anonymous_namespace_release_joints(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            this.add(BULLET_WORLD_FIXED_CONSTRAINTS),
            bullet_object,
        );
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_list_iterator(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::list_iterator_assign(
                iter,
                tmp_3.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp.create(|dst| {
                            ffi::list_begin(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                        }),
                        tmp_2.create(|dst| {
                            ffi::list_end(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                        }),
                        (&raw mut bullet_object).cast::<u8>(),
                    );
                }),
            );
        }
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_4.create(|dst| {
                    ffi::list_end(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                }),
            )
        } {
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                tmp_6.create(|dst| {
                    ffi::list_erase(
                        dst,
                        this.add(BULLET_WORLD_DYNAMIC_OBJECTS),
                        tmp_5.create(|dst| {
                            ffi::init_list_const_iterator(dst, iter);
                        }),
                    );
                });
            }
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            ffi::list_iterator_assign(
                iter,
                tmp_9.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp_7.create(|dst| {
                            ffi::list_begin(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                        }),
                        tmp_8.create(|dst| {
                            ffi::list_end(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                        }),
                        (&raw mut bullet_object).cast::<u8>(),
                    );
                }),
            );
        }
        if {
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_10.create(|dst| {
                    ffi::list_end(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                }),
            )
        } {
            {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                tmp_12.create(|dst| {
                    ffi::list_erase(
                        dst,
                        this.add(BULLET_WORLD_STATIC_OBJECTS),
                        tmp_11.create(|dst| {
                            ffi::init_list_const_iterator(dst, iter);
                        }),
                    );
                });
            }
        }
        ffi::bt_discrete_dynamics_world_remove_rigid_body(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *bullet_object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
    }
}

// BulletWorld::UnlinkObjectPermanent
pub(crate) unsafe extern "C" fn bullet_world_unlink_object_permanent(
    this: Ptr,
    bullet_object: Ptr,
) {
    unsafe {
        *bullet_object.add(BULLET_OBJECT_LINKED).cast::<bool>() = false;
        ffi::bullet_world_unlink_object(this, bullet_object);
    }
}

// BulletWorld::LinkObject
pub(crate) unsafe extern "C" fn bullet_world_link_object(this: Ptr, mut bullet_object: Ptr) {
    unsafe {
        // Overgrowth Online: once. A body added twice (an item stuck in a wall
        // and set loose: SetPhysicsTransform links it, ActivatePhysics again) kept
        // a second entry and broadphase proxy after its removal; once it was
        // deleted the collision passes read freed memory (online arena crashes)
        if ffi::bt_collision_object_get_broadphase_handle(
            *bullet_object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        ) != NULL
        {
            *bullet_object.add(BULLET_OBJECT_LINKED).cast::<bool>() = true;
            return;
        }
        ffi::list_push_back(
            this.add(BULLET_WORLD_DYNAMIC_OBJECTS),
            (&raw mut bullet_object).cast::<u8>(),
        );
        ffi::bt_discrete_dynamics_world_add_rigid_body(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *bullet_object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *bullet_object
                .add(BULLET_OBJECT_COLLISION_GROUP)
                .cast::<i16>() as i32,
            *bullet_object
                .add(BULLET_OBJECT_COLLISION_FLAGS)
                .cast::<i16>() as i32,
        );
        *bullet_object.add(BULLET_OBJECT_LINKED).cast::<bool>() = true;
    }
}

// BulletWorld::UnlinkConstraint
pub(crate) unsafe extern "C" fn bullet_world_unlink_constraint(this: Ptr, constraint: Ptr) {
    unsafe {
        ffi::bt_discrete_dynamics_world_remove_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            constraint,
        );
    }
}

// BulletWorld::LinkConstraint
pub(crate) unsafe extern "C" fn bullet_world_link_constraint(this: Ptr, constraint: Ptr) {
    unsafe {
        if {
            let _tmp = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_game_link_joint(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                constraint,
                ffi::bt_discrete_dynamics_world_get_num_constraints(
                    *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                ),
                bullet_world_link_constraint_callback as *const () as Ptr,
            )
        } {
            ffi::bt_discrete_dynamics_world_add_constraint(
                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                constraint,
                true,
            );
        }
    }
}
pub(crate) unsafe extern "C" fn bullet_world_link_constraint_callback(world: Ptr, i: i32) -> Ptr {
    unsafe { ffi::bt_discrete_dynamics_world_get_constraint(world, i) }
}

// BulletWorld::RemoveStaticObject
pub(crate) unsafe extern "C" fn bullet_world_remove_static_object(this: Ptr, bullet_object: Ptr) {
    unsafe {
        let mut bullet_object_2: Ptr = *bullet_object.cast::<Ptr>();
        let constraint_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let constraint_it = constraint_it_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    constraint_it,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<16>(this.add(BULLET_WORLD_TEMP_CONSTRAINTS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(constraint_it)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<16>(this.add(BULLET_WORLD_TEMP_CONSTRAINTS)).last,
                        );
                    }))
            } {
                {
                    if *view::cursor(constraint_it).add(PAIR_FIRST).cast::<Ptr>() == bullet_object_2
                    {
                        if !(*view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>())
                            .is_null()
                        {
                            ffi::bt_discrete_dynamics_world_remove_constraint(
                                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                                *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>(),
                            );
                            ffi::delete_bt_typed_constraint(
                                *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>(),
                            );
                            *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>() = NULL;
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, constraint_it, 0i32);
                    });
                }
            }
        }
        {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    constraint_it,
                    tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<16>(this.add(BULLET_WORLD_FIXED_CONSTRAINTS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(constraint_it)
                    != view::cursor(tmp_6.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<16>(this.add(BULLET_WORLD_FIXED_CONSTRAINTS)).last,
                        );
                    }))
            } {
                {
                    if *view::cursor(constraint_it).add(PAIR_FIRST).cast::<Ptr>() == bullet_object_2
                    {
                        if !(*view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>())
                            .is_null()
                        {
                            ffi::bt_discrete_dynamics_world_remove_constraint(
                                *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                                *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>(),
                            );
                            ffi::delete_bt_typed_constraint(
                                *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>(),
                            );
                            *view::cursor(constraint_it).add(PAIR_SECOND_3).cast::<Ptr>() = NULL;
                        }
                    }
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_5.create(|dst| {
                        ffi::normal_iterator_next(dst, constraint_it, 0i32);
                    });
                }
            }
        }
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_list_iterator(dst);
        });
        {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            ffi::list_iterator_assign(
                iter,
                tmp_9.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp_7.create(|dst| {
                            ffi::list_begin(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                        }),
                        tmp_8.create(|dst| {
                            ffi::list_end(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                        }),
                        (&raw mut bullet_object_2).cast::<u8>(),
                    );
                }),
            );
        }
        if {
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            !(ffi::std_different(
                iter,
                tmp_10.create(|dst| {
                    ffi::list_end(dst, this.add(BULLET_WORLD_STATIC_OBJECTS));
                }),
            ))
        } {
            {
                crate::logging::Line::new(FATAL, b"__", b"contacts.cpp", 935)
                    .bytes(b"Failed assert \x22iter != static_objects_.end()\x22")
                    .newline();
            }
        }
        let object: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
        {
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            tmp_13.create(|dst| {
                ffi::list_erase(
                    dst,
                    this.add(BULLET_WORLD_STATIC_OBJECTS),
                    tmp_12.create(|dst| {
                        ffi::init_list_const_iterator(dst, iter);
                    }),
                );
            });
        }
        ffi::bt_discrete_dynamics_world_remove_rigid_body(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
        ffi::bullet_object_dispose(object);
        ffi::delete_bullet_object(object);
        *bullet_object.cast::<Ptr>() = NULL;
    }
}

// BulletWorld::RayMayHit
pub(crate) unsafe extern "C" fn bullet_world_ray_may_hit(this: Ptr, start: Ptr, end: Ptr) -> bool {
    unsafe {
        let phase = this
            .add(BULLET_WORLD_BROADPHASE_INTERFACE)
            .cast::<Ptr>()
            .read();
        contacts::ray_may_hit(phase, xyz(start), xyz(end))
    }
}

// BulletWorld::CheckRayCollision
pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
    static_col: bool,
) -> Ptr {
    unsafe {
        let btstart_storage = std::pin::pin!(Storage::<16>::new(None));
        let btstart = btstart_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let btend_storage = std::pin::pin!(Storage::<16>::new(None));
        let btend = btend_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let callback_storage = std::pin::pin!(Storage::<48>::new(Some(
            ffi::drop_simple_ray_result_callback
        )));
        let callback = callback_storage.create(|dst| {
            ffi::init_simple_ray_result_callback(dst);
        });
        if static_col {
            *callback
                .add(RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
                .cast::<i32>() = STATIC_FILTER;
        }
        if contacts::valid_sweep(xyz(start), xyz(end)) {
            if ffi::bullet_world_ray_may_hit(this, start, end) {
                ffi::bt_collision_world_ray_test(
                    *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
                    btstart,
                    btend,
                    callback,
                );
            }
            if !point.is_null() {
                {
                    let tmp = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp.create(|dst| {
                        ffi::ray_contact_point(
                            start,
                            end,
                            *callback
                                .add(RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION)
                                .cast::<f32>(),
                        )
                        .store(dst);
                    }))
                    .store(point);
                }
            }
            if !normal.is_null() {
                view::Components::<3>::load(callback.add(SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL))
                    .store(normal);
            }
        } else {
            loop {
                {
                    static mut once: bool = true;
                    if once {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"contacts.cpp", 1001)
                                .bytes(b"Tried to do a ray-cast with a zero-length ray, skipping test and returning null")
                                .newline();
                        }
                        once = false;
                    }
                }
                if !false {
                    break;
                }
            }
        }
        *callback
            .add(RAY_RESULT_CALLBACK_M_COLLISION_OBJECT)
            .cast::<Ptr>()
    }
}

// BulletWorld::CheckRayCollisionObj
pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision_obj(
    _this: Ptr,
    start: Ptr,
    end: Ptr,
    obj: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        let btstart_storage = std::pin::pin!(Storage::<16>::new(None));
        let btstart = btstart_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let btend_storage = std::pin::pin!(Storage::<16>::new(None));
        let btend = btend_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let callback_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_tri_result_callback
        )));
        let callback = callback_storage.create(|dst| {
            ffi::init_simple_ray_tri_result_callback(dst);
        });
        *callback.add(RAY_RESULT_CALLBACK_M_FLAGS).cast::<u32>() = K_F_FILTER_BACKFACES;
        let ray_from_storage = std::pin::pin!(Storage::<64>::new(None));
        let ray_from = ray_from_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        let ray_to_storage = std::pin::pin!(Storage::<64>::new(None));
        let ray_to = ray_to_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bt_transform_set_origin(ray_from, btstart);
        ffi::bt_transform_set_origin(ray_to, btend);
        ffi::bt_collision_world_ray_test_single(
            ray_from,
            ray_to,
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ffi::shared_ptr_get(obj.add(BULLET_OBJECT_SHAPE)),
            ffi::bt_collision_object_get_world_transform(
                *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            callback,
        );
        if !point.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::ray_contact_point(
                        start,
                        end,
                        *callback
                            .add(RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION)
                            .cast::<f32>(),
                    )
                    .store(dst);
                }))
                .store(point);
            }
        }
        if !normal.is_null() {
            view::Components::<3>::load(callback.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL))
                .store(normal);
        }
        if ffi::ray_result_callback_has_hit(callback) {
            *callback
                .add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI)
                .cast::<i32>()
        } else {
            1i32.wrapping_neg()
        }
    }
}

// (anonymous namespace)::WriteJointLimits
pub(crate) unsafe extern "C" fn anonymous_namespace_write_joint_limits(joint: Ptr, bounds: Ptr) {
    unsafe {
        // The Rust setup functions have already run btNormalizeAngle.
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    let motor: Ptr =
                        ffi::bt_generic6_dof_constraint_get_rotational_limit_motor(joint, i);
                    *motor
                        .add(BT_ROTATIONAL_LIMIT_MOTOR_M_LO_LIMIT)
                        .cast::<f32>() = *(array_element::<4>(bounds, i as isize)).cast::<f32>();
                    *motor
                        .add(BT_ROTATIONAL_LIMIT_MOTOR_M_HI_LIMIT)
                        .cast::<f32>() =
                        *(array_element::<4>(bounds.wrapping_add(12), i as isize)).cast::<f32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// (anonymous namespace)::CreateJointFrames
pub(crate) unsafe extern "C" fn anonymous_namespace_create_joint_frames(
    a: Ptr,
    b: Ptr,
    anchor: Ptr,
    axis1: Ptr,
    axis2: Ptr,
    lower: f32,
    upper: f32,
) -> Ptr {
    unsafe {
        let frame_a_storage = std::pin::pin!(Storage::<64>::new(None));
        let frame_a = frame_a_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        let frame_b_storage = std::pin::pin!(Storage::<64>::new(None));
        let frame_b = frame_b_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::lich_joint_frames(
            ffi::bt_rigid_body_get_center_of_mass_transform(a),
            ffi::bt_rigid_body_get_center_of_mass_transform(b),
            anchor.add(VEC3_ENTRIES),
            axis1,
            axis2,
            frame_a,
            frame_b,
        );
        let joint: Ptr = ffi::new_bt_generic6_dof_constraint(a, b, frame_a, frame_b, true);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_generic6_dof_constraint_set_linear_lower_limit(
                joint,
                tmp_4.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        tmp.put(0i32 as f32),
                        tmp_2.put(0i32 as f32),
                        tmp_3.put(0i32 as f32),
                    );
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bt_generic6_dof_constraint_set_linear_upper_limit(
                joint,
                tmp_8.create(|dst| {
                    ffi::init_bt_vector3(
                        dst,
                        tmp_5.put(0i32 as f32),
                        tmp_6.put(0i32 as f32),
                        tmp_7.put(0i32 as f32),
                    );
                }),
            );
        }
        let bounds_storage = std::pin::pin!(Storage::<24>::new(None));
        let bounds = bounds_storage.zeroed();
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            ffi::lich_joint_limits(
                (tmp_9.create(|dst| {
                    (view::Components::<3>::splat(lower)).store(dst);
                }))
                .add(VEC3_ENTRIES),
                (tmp_10.create(|dst| {
                    (view::Components::<3>::splat(upper)).store(dst);
                }))
                .add(VEC3_ENTRIES),
                bounds,
            );
        }
        ffi::anonymous_namespace_write_joint_limits(joint, bounds);
        joint
    }
}

// (anonymous namespace)::CreateDragJoint
pub(crate) unsafe extern "C" fn anonymous_namespace_create_drag_joint(
    body: Ptr,
    from: Ptr,
    to: Ptr,
    temporary: bool,
) -> Ptr {
    unsafe {
        ffi::bt_collision_object_activate(body);
        let local_storage = std::pin::pin!(Storage::<16>::new(None));
        let local = local_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let target_storage = std::pin::pin!(Storage::<16>::new(None));
        let target = target_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let settings_storage = std::pin::pin!(Storage::<8>::new(None));
        let settings = settings_storage.zeroed();
        ffi::lich_joint_drag(
            ffi::bt_rigid_body_get_center_of_mass_transform(body),
            from.add(VEC3_ENTRIES),
            to.add(VEC3_ENTRIES),
            temporary as i32,
            local,
            target,
            settings,
        );
        let joint: Ptr = ffi::new_bt_point2_point_constraint(body, local);
        ffi::bt_point2_point_constraint_set_pivot_b(joint, target);
        *joint
            .add(BT_POINT2_POINT_CONSTRAINT_M_SETTING)
            .add(BT_CONSTRAINT_SETTING_M_IMPULSE_CLAMP)
            .cast::<f32>() = *settings.cast::<f32>();
        if temporary {
            *joint
                .add(BT_POINT2_POINT_CONSTRAINT_M_SETTING)
                .add(BT_CONSTRAINT_SETTING_M_TAU)
                .cast::<f32>() = *settings.wrapping_add(4).cast::<f32>();
        }
        joint
    }
}

// BulletWorld::AddBallJoint
pub(crate) unsafe extern "C" fn bullet_world_add_ball_joint(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    world_point: Ptr,
) -> Ptr {
    unsafe {
        let a_storage = std::pin::pin!(Storage::<16>::new(None));
        let a = a_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let b_storage = std::pin::pin!(Storage::<16>::new(None));
        let b = b_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        ffi::lich_joint_ball(
            ffi::bt_collision_object_get_world_transform(
                *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            ffi::bt_collision_object_get_world_transform(
                *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            world_point.add(VEC3_ENTRIES),
            a,
            b,
        );
        let joint: Ptr = ffi::new_bt_point2_point_constraint_2(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            a,
            b,
        );
        ffi::bt_discrete_dynamics_world_add_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
            true,
        );
        joint
    }
}

// BulletWorld::UpdateFixedJoint
pub(crate) unsafe extern "C" fn bullet_world_update_fixed_joint(
    constraint: Ptr,
    mat_a: Ptr,
    mat_b: Ptr,
) {
    unsafe {
        let joint: Ptr = constraint;
        ffi::lich_joint_fixed_update(
            mat_a.add(MAT4_ENTRIES),
            ffi::bt_transform_get_basis_2(ffi::bt_generic6_dof_constraint_get_frame_offset_a(
                joint,
            )),
        );
        ffi::lich_joint_fixed_update(
            mat_b.add(MAT4_ENTRIES),
            ffi::bt_transform_get_basis_2(ffi::bt_generic6_dof_constraint_get_frame_offset_b(
                joint,
            )),
        );
    }
}

// BulletWorld::AddFixedJoint
pub(crate) unsafe extern "C" fn bullet_world_add_fixed_joint(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    anchor: Ptr,
) -> Ptr {
    unsafe {
        let joint: Ptr = ffi::anonymous_namespace_create_joint_frames(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            anchor,
            NULL,
            NULL,
            0.0f32,
            0.0f32,
        );
        ffi::bt_discrete_dynamics_world_add_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
            true,
        );
        joint
    }
}

// BulletWorld::AddNullConstraint
pub(crate) unsafe extern "C" fn bullet_world_add_null_constraint(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
) -> Ptr {
    unsafe {
        let a_storage = std::pin::pin!(Storage::<16>::new(None));
        let a = a_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let b_storage = std::pin::pin!(Storage::<16>::new(None));
        let b = b_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let clamp: f32 = ffi::lich_joint_ball(
            ffi::bt_collision_object_get_world_transform(
                *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            ffi::bt_collision_object_get_world_transform(
                *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            NULL,
            a,
            b,
        );
        let joint: Ptr = ffi::new_bt_point2_point_constraint_2(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            a,
            b,
        );
        *joint
            .add(BT_POINT2_POINT_CONSTRAINT_M_SETTING)
            .add(BT_CONSTRAINT_SETTING_M_IMPULSE_CLAMP)
            .cast::<f32>() = clamp;
        ffi::bt_discrete_dynamics_world_add_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
            true,
        );
        joint
    }
}

// BinaryContactCallback::addSingleResult
pub(crate) unsafe extern "C" fn binary_contact_callback_add_single_result(
    this: Ptr,
    cp: Ptr,
    _col_obj_wrap0: Ptr,
    _part_id0: i32,
    _index0: i32,
    _col_obj_wrap1: Ptr,
    _part_id1: i32,
    _index1: i32,
) -> f32 {
    unsafe {
        if ffi::bt_manifold_point_get_distance(cp) < 0.0f32 {
            *this
                .add(BINARY_CONTACT_CALLBACK_HIT_SOMETHING)
                .cast::<bool>() = true;
            0.0f32
        } else {
            0.0f32
        }
    }
}

// BinaryContactCallback::HitSomething
pub(crate) unsafe extern "C" fn binary_contact_callback_hit_something(this: Ptr) -> bool {
    unsafe {
        *this
            .add(BINARY_CONTACT_CALLBACK_HIT_SOMETHING)
            .cast::<bool>()
    }
}

// BulletWorld::CheckCollision
pub(crate) unsafe extern "C" fn bullet_world_check_collision(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
) -> bool {
    unsafe {
        let callback_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_binary_contact_callback)));
        let callback = callback_storage.create(|dst| {
            ffi::init_binary_contact_callback(dst);
        });
        ffi::bt_collision_world_contact_pair_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            callback,
        );
        binary_contact_callback_hit_something(callback)
    }
}

// BulletWorld::RemoveJoint
pub(crate) unsafe extern "C" fn bullet_world_remove_joint(this: Ptr, bt_joint: Ptr) {
    unsafe {
        ffi::bt_discrete_dynamics_world_remove_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *bt_joint.cast::<Ptr>(),
        );
        ffi::delete_bt_typed_constraint(*bt_joint.cast::<Ptr>());
        *bt_joint.cast::<Ptr>() = NULL;
    }
}

// BulletWorld::AddHingeJoint
pub(crate) unsafe extern "C" fn bullet_world_add_hinge_joint(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    anchor: Ptr,
    axis: Ptr,
    low_limit: f32,
    high_limit: f32,
    initial_angle_ptr: Ptr,
) -> Ptr {
    unsafe {
        let a: Ptr = ffi::bt_collision_object_get_world_transform(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
        let b: Ptr = ffi::bt_collision_object_get_world_transform(
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
        let point_a_storage = std::pin::pin!(Storage::<16>::new(None));
        let point_a = point_a_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let point_b_storage = std::pin::pin!(Storage::<16>::new(None));
        let point_b = point_b_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let axis_a_storage = std::pin::pin!(Storage::<16>::new(None));
        let axis_a = axis_a_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        let axis_b_storage = std::pin::pin!(Storage::<16>::new(None));
        let axis_b = axis_b_storage.create(|dst| {
            ffi::init_bt_vector3_2(dst);
        });
        ffi::lich_joint_hinge(
            a,
            anchor.add(VEC3_ENTRIES),
            axis.add(VEC3_ENTRIES),
            point_a,
            axis_a,
        );
        ffi::lich_joint_hinge(
            b,
            anchor.add(VEC3_ENTRIES),
            axis.add(VEC3_ENTRIES),
            point_b,
            axis_b,
        );
        let joint: Ptr = ffi::new_bt_hinge_constraint(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            point_a,
            point_b,
            axis_a,
            axis_b,
        );
        let angle: f32 = ffi::bt_hinge_constraint_get_hinge_angle(joint, a, b);
        let range_storage = std::pin::pin!(Storage::<8>::new(None));
        let range = range_storage.zeroed();
        ffi::lich_joint_hinge_range(angle, low_limit, high_limit, range);
        ffi::bt_hinge_constraint_set_limit(
            joint,
            *range.cast::<f32>(),
            *range.wrapping_add(4).cast::<f32>(),
        );
        if !initial_angle_ptr.is_null() {
            *initial_angle_ptr.cast::<f32>() = angle;
        }
        ffi::bt_discrete_dynamics_world_add_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
            true,
        );
        joint
    }
}

// BulletWorld::AddAngularStop
pub(crate) unsafe extern "C" fn bullet_world_add_angular_stop(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    anchor: Ptr,
    axis1: Ptr,
    axis2: Ptr,
    _axis3: Ptr,
    low_stop: f32,
    high_stop: f32,
) -> Ptr {
    unsafe {
        let joint: Ptr = ffi::anonymous_namespace_create_joint_frames(
            *obj_a.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            *obj_b.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            anchor,
            axis1.add(VEC3_ENTRIES),
            axis2.add(VEC3_ENTRIES),
            low_stop,
            high_stop,
        );
        ffi::bt_discrete_dynamics_world_add_constraint(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
            true,
        );
        joint
    }
}

// BulletWorld::AddAngleConstraints
pub(crate) unsafe extern "C" fn bullet_world_add_angle_constraints(
    this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    anchor: Ptr,
    limit: f32,
) -> Ptr {
    unsafe {
        let display_storage = std::pin::pin!(Storage::<64>::new(None));
        let display = display_storage.create(|dst| {
            ffi::init_bt_transform(dst);
        });
        ffi::bullet_object_get_display_transform(obj_a, display);
        let axes_storage = std::pin::pin!(Storage::<36>::new(None));
        let axes = axes_storage.zeroed();
        ffi::lich_joint_angle_axes(
            ffi::bt_vector3_as_float(ffi::bt_transform_get_origin(display)),
            anchor.add(VEC3_ENTRIES),
            axes,
        );
        let axis_storage = std::pin::pin!(Storage::<8>::new(None));
        let axis = axis_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = axes;
            };
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_add_angular_stop(
                this,
                obj_a,
                obj_b,
                anchor,
                tmp.create(|dst| {
                    bullet_world_add_angle_constraints_axis(dst, axis, 0i32);
                }),
                tmp_2.create(|dst| {
                    bullet_world_add_angle_constraints_axis(dst, axis, 1i32);
                }),
                tmp_3.create(|dst| {
                    bullet_world_add_angle_constraints_axis(dst, axis, 2i32);
                }),
                -limit,
                limit,
            )
        }
    }
}
pub(crate) unsafe extern "C" fn bullet_world_add_angle_constraints_axis(
    output: Ptr,
    environment: Ptr,
    i: i32,
) -> Ptr {
    unsafe {
        let axes = *environment.add(0).cast::<Ptr>();
        {
            (view::Components::<3>([
                *(array_element::<12>(axes, i as isize)).cast::<f32>(),
                *((array_element::<12>(axes, i as isize)).wrapping_add(4)).cast::<f32>(),
                *((array_element::<12>(axes, i as isize)).wrapping_add(8)).cast::<f32>(),
            ]))
            .store(output);
            output
        }
    }
}

// BulletWorld::CreatePlane
pub(crate) unsafe extern "C" fn bullet_world_create_plane(this: Ptr, normal: Ptr, d: f32) -> Ptr {
    unsafe {
        let bt_normal_storage = std::pin::pin!(Storage::<16>::new(None));
        let bt_normal = bt_normal_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                normal.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                normal.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                normal.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_7(dst, ffi::new_bt_static_plane_shape(bt_normal, d));
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body_2(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                0.0f32,
            )
        }
    }
}

// BulletWorld::GetD6Axis
pub(crate) unsafe extern "C" fn bullet_world_get_d6_axis(
    _this: Ptr,
    constraint: Ptr,
    which: i32,
) -> crate::view::Components<3> {
    unsafe {
        let genericdof: Ptr = constraint;
        let bt_axis_storage = std::pin::pin!(Storage::<16>::new(None));
        let bt_axis = bt_axis_storage.create(|dst| {
            ffi::bt_generic6_dof_constraint_get_axis(dst, genericdof, which);
        });
        view::Components::<3>([
            *ffi::bt_vector3_as_float(bt_axis).cast::<f32>(),
            *ffi::bt_vector3_as_float(bt_axis)
                .wrapping_add(4)
                .cast::<f32>(),
            *ffi::bt_vector3_as_float(bt_axis)
                .wrapping_add(8)
                .cast::<f32>(),
        ])
    }
}

// BulletWorld::HandleContactEffect
pub(crate) unsafe extern "C" fn bullet_world_handle_contact_effect(
    _this: Ptr,
    obj_a: Ptr,
    obj_b: Ptr,
    pt: Ptr,
) {
    unsafe {
        // Copy the values needed by both handlers before either callback
        // can change the underlying manifold.
        let impulse = body::impulse(pt);
        let (mut position, true_impact) = contacts::effect(
            xyz(body::contact_a(pt)),
            xyz(body::contact_b(pt)),
            body::distance(pt),
            body::life(pt),
            impulse,
        );
        let mut info = Impact {
            normal: xyz(pt.add(BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B)),
            true_impact,
        };
        for object in [body::user(obj_a), body::user(obj_b)] {
            if !object.is_null() {
                ffi::bullet_object_collided(
                    object,
                    (&raw mut position).cast(),
                    impulse,
                    (&raw mut info).cast(),
                );
            }
        }
    }
}

// BulletWorld::UpdateBulletObjectTransforms
pub(crate) unsafe extern "C" fn bullet_world_update_bullet_object_transforms(this: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::list_begin(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::list_end(dst, this.add(BULLET_WORLD_DYNAMIC_OBJECTS));
                }),
            )
        } {
            {
                let object: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
                ffi::bullet_object_update_transform(object);
            }
            ffi::list_iterator_next(iter);
        }
    }
}

// BulletWorld::RemoveTempConstraints
pub(crate) unsafe extern "C" fn bullet_world_remove_temp_constraints(this: Ptr) {
    unsafe {
        ffi::anonymous_namespace_release_joints(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            this.add(BULLET_WORLD_TEMP_CONSTRAINTS),
            NULL,
        );
        ffi::vector_clear(this.add(BULLET_WORLD_TEMP_CONSTRAINTS));
    }
}

// CenterAtCOMTri
pub(crate) unsafe extern "C" fn center_at_com_tri(mesh: Ptr) {
    unsafe {
        let remaining: u64 = ffi::anonymous_namespace_lich_game_center_hull(
            view::elements::<4>(mesh.add(MODEL_VERTICES)).first,
            (view::elements::<4>(mesh.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            view::elements::<4>(mesh.add(MODEL_FACES)).first,
            view::elements::<4>(mesh.add(MODEL_FACES)).len(),
            mesh.add(MODEL_OLD_CENTER).add(VEC3_ENTRIES),
        );
        ffi::vector_resize_3(
            mesh.add(MODEL_VERTICES),
            remaining.wrapping_mul(3i32 as u64),
        );
    }
}

// CreateConvexHullShape
pub(crate) unsafe extern "C" fn create_convex_hull_shape(
    path: Ptr,
    display_list: Ptr,
    offset: Ptr,
) -> Ptr {
    unsafe {
        let hull_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let hull_path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            hull_path_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    tmp.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            path,
                            0i32 as u64,
                            view::characters(path).len().wrapping_sub(4i32 as u64),
                        );
                    }),
                    c_text(c"hull.obj"),
                );
            })
        };
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(hull_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) != 1i32.wrapping_neg()
        {
            let mesh_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
            let mesh = mesh_storage.create(|dst| {
                ffi::init_model(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::model_load_obj(
                    mesh,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, view::characters(hull_path).first);
                    }),
                    ((MDL_SIMPLE as i32) | (MDL_CENTER as i32)) as i8,
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_3.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .store(mesh.add(MODEL_OLD_CENTER));
            }
            ffi::center_at_com_tri(mesh);
            let convex_hull_shape: Ptr = ffi::new_bt_convex_hull_shape();
            {
                let mut i: i32 = 0i32;
                let len: i32 = (view::elements::<4>(mesh.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i < len {
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bt_convex_hull_shape_add_point(
                                convex_hull_shape,
                                tmp_4.create(|dst| {
                                    ffi::init_bt_vector3(
                                        dst,
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64),
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64),
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64),
                                    );
                                }),
                            );
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::bt_convex_internal_shape_set_margin(convex_hull_shape, 0.0f32);
            if !offset.is_null() {
                view::Components::<3>::load(mesh.add(MODEL_OLD_CENTER)).store(offset);
            }
            return convex_hull_shape;
        } else {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Warning"),
                    view::characters(tmp_5.create(|dst| {
                        ffi::std_add_2(dst, c_text(c"No convex hull found for "), path);
                    }))
                    .first,
                );
            }
        }
        let mesh_2_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
        let mesh_2 = mesh_2_storage.create(|dst| {
            ffi::init_model(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::model_load_obj_2(
                mesh_2,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, view::characters(path).first);
                }),
            );
        }
        let index_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        let vertex_stride: i32 = (3i32 as u64).wrapping_mul(4u64) as i32;
        let faces_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let faces = faces_storage.create(|dst| {
            ffi::init_vector_6(dst, view::elements::<4>(mesh_2.add(MODEL_FACES)).len());
        });
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64) < view::elements::<4>(faces).len() {
                {
                    *(view::elements::<4>(faces).get(i_2 as u64)).cast::<i32>() =
                        *(view::elements::<4>(mesh_2.add(MODEL_FACES)).get(i_2 as u64))
                            .cast::<u32>() as i32;
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        let mut m_index_vertex_arrays: Ptr = NULL;
        m_index_vertex_arrays = ffi::new_bt_triangle_index_vertex_array(
            (view::elements::<4>(mesh_2.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64) as i32,
            view::elements::<4>(faces).get(0i32 as u64),
            index_stride,
            (view::elements::<4>(mesh_2.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64)
                as i32,
            view::elements::<4>(mesh_2.add(MODEL_VERTICES)).get(0i32 as u64),
            vertex_stride,
        );
        let tmpshape: Ptr = ffi::new_bt_convex_triangle_mesh_shape(m_index_vertex_arrays);
        let hull: Ptr = ffi::new_bt_shape_hull(tmpshape);
        ffi::bt_shape_hull_build_hull(hull, 0.0f32);
        if !display_list.is_null() {
            *display_list.cast::<u32>() = 0i32 as u32;
        }
        let vertices_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_bt_aligned_object_array)));
        let vertices = vertices_storage.create(|dst| {
            ffi::init_bt_aligned_object_array(dst);
        });
        {
            let mut i_3: i32 = 0i32;
            while i_3 < ffi::bt_shape_hull_num_vertices(hull) {
                {
                    ffi::bt_aligned_object_array_push_back(
                        vertices,
                        array_element::<16>(
                            ffi::bt_shape_hull_get_vertex_pointer(hull),
                            i_3 as isize,
                        ),
                    );
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        let mut sz: i32 = 0i32;
        sz = ffi::bt_aligned_object_array_size(vertices);
        let convex_hull_shape_2: Ptr = ffi::new_bt_convex_hull_shape();
        {
            let mut i_4: i32 = 0i32;
            while i_4 < sz {
                {
                    ffi::bt_convex_hull_shape_add_point(
                        convex_hull_shape_2,
                        ffi::bt_aligned_object_array_at(vertices, i_4),
                    );
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        ffi::bt_convex_internal_shape_set_margin(convex_hull_shape_2, 0.0f32);
        ffi::delete_bt_convex_triangle_mesh_shape(tmpshape);
        ffi::delete_bt_shape_hull(hull);
        convex_hull_shape_2
    }
}

// GetSimplifiedHull
pub(crate) unsafe extern "C" fn get_simplified_hull(input: Ptr, output_2: Ptr, faces: Ptr) {
    unsafe {
        let tmpshape: Ptr = ffi::create_convex_hull_shape_2(input);
        let hull: Ptr = ffi::new_bt_shape_hull(tmpshape);
        ffi::bt_shape_hull_build_hull(hull, 0.0f32);
        let hull_faces: Ptr = ffi::bt_shape_hull_get_index_pointer(hull);
        let mut index: u32 = 0i32 as u32;
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_shape_hull_num_triangles(hull) {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back(
                            faces,
                            tmp.put(
                                *(array_element::<4>(hull_faces, index as isize)).cast::<u32>()
                                    as i32,
                            ),
                        );
                    }
                    {
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back(
                            faces,
                            tmp_2.put(
                                *(array_element::<4>(
                                    hull_faces,
                                    index.wrapping_add(1i32 as u32) as isize,
                                ))
                                .cast::<u32>() as i32,
                            ),
                        );
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back(
                            faces,
                            tmp_3.put(
                                *(array_element::<4>(
                                    hull_faces,
                                    index.wrapping_add(2i32 as u32) as isize,
                                ))
                                .cast::<u32>() as i32,
                            ),
                        );
                    }
                    index = index.wrapping_add(3i32 as u32);
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::vector_resize_4(output_2, ffi::bt_shape_hull_num_vertices(hull) as u64);
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64) < view::elements::<12>(output_2).len() {
                {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_4.create(|dst| {
                            ffi::to_vec3(
                                dst,
                                array_element::<16>(
                                    ffi::bt_shape_hull_get_vertex_pointer(hull),
                                    i_2 as isize,
                                ),
                            );
                        }))
                        .store(view::elements::<12>(output_2).get(i_2 as u64));
                    }
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        ffi::delete_bt_convex_hull_shape(tmpshape);
        ffi::delete_bt_shape_hull(hull);
    }
}

// CreateConvexHullShape
pub(crate) unsafe extern "C" fn create_convex_hull_shape_2(verts: Ptr) -> Ptr {
    unsafe {
        let convex_hull_shape: Ptr = ffi::new_bt_convex_hull_shape();
        {
            let range1: Ptr = verts;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let vert: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bt_convex_hull_shape_add_point(
                                convex_hull_shape,
                                tmp.create(|dst| {
                                    ffi::init_bt_vector3(
                                        dst,
                                        vert.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        vert.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        vert.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
        ffi::bt_convex_internal_shape_set_margin(convex_hull_shape, 0.0f32);
        convex_hull_shape
    }
}

// BulletWorld::CreateConvexObject
pub(crate) unsafe extern "C" fn bullet_world_create_convex_object(
    this: Ptr,
    verts: Ptr,
    _faces: Ptr,
    is_static: bool,
) -> Ptr {
    unsafe {
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_3(dst, ffi::create_convex_hull_shape_2(verts));
        });
        let obj: Ptr = {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body_2(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                if is_static { 0.0f32 } else { 1.0f32 },
            )
        };
        obj
    }
}

// BulletWorld::CreateConvexModel
pub(crate) unsafe extern "C" fn bullet_world_create_convex_model(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    path: Ptr,
    offset: Ptr,
    flags: u8,
) -> Ptr {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        let mut display_list: u32 = 0u32;
        let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
        let shape = shape_storage.create(|dst| {
            ffi::init_shared_ptr_3(
                dst,
                ffi::create_convex_hull_shape_3(path, (&raw mut display_list).cast::<u8>(), offset),
            );
        });
        let obj: Ptr = {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
            ffi::bullet_world_create_rigid_body(
                this,
                tmp.create(|dst| {
                    ffi::init_shared_ptr_2(dst, shape);
                }),
                1.0f32,
                flags,
            )
        };
        ffi::bullet_object_set_position(obj, pos);
        obj
    }
}

// BulletWorld::SetJointStrength
pub(crate) unsafe extern "C" fn bullet_world_set_joint_strength(
    _this: Ptr,
    joint: Ptr,
    strength: f32,
) {
    unsafe {
        if (ffi::bt_typed_constraint_get_constraint_type(joint) as i32)
            != (D6_CONSTRAINT_TYPE as i32)
        {
            return;
        }
        let params_storage = std::pin::pin!(Storage::<8>::new(None));
        let params = params_storage.zeroed();
        ffi::lich_joint_strength(strength, params);
        {
            let mut i: i32 = 3i32;
            while i < 6i32 {
                {
                    ffi::bt_typed_constraint_set_param(
                        joint,
                        BT_CONSTRAINT_STOP_ERP as i32,
                        *params.cast::<f32>(),
                        i,
                    );
                    ffi::bt_typed_constraint_set_param(
                        joint,
                        BT_CONSTRAINT_STOP_CFM as i32,
                        *params.wrapping_add(4).cast::<f32>(),
                        i,
                    );
                    ffi::bt_typed_constraint_set_param(
                        joint,
                        BT_CONSTRAINT_CFM as i32,
                        *params.wrapping_add(4).cast::<f32>(),
                        i,
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// BulletWorld::CheckRayCollisionInfo
pub(crate) unsafe extern "C" fn bullet_world_check_ray_collision_info(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    cb: Ptr,
    static_only: bool,
) {
    unsafe {
        let btstart_storage = std::pin::pin!(Storage::<16>::new(None));
        let btstart = btstart_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let btend_storage = std::pin::pin!(Storage::<16>::new(None));
        let btend = btend_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        if static_only {
            *cb.add(RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
                .cast::<i32>() = STATIC_FILTER;
        }
        ffi::bt_collision_world_ray_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            btstart,
            btend,
            cb,
        );
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_aligned_object_array_size_2(
                cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
            ) {
                {
                    let ci: Ptr = ffi::bt_aligned_object_array_at_2(
                        cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
                        i,
                    );
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp.create(|dst| {
                            ffi::ray_contact_point(
                                start,
                                end,
                                *ci.add(RAY_CONTACT_INFO_HIT_FRACTION).cast::<f32>(),
                            )
                            .store(dst);
                        }))
                        .store(ci.add(RAY_CONTACT_INFO_POINT));
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// BulletWorld::CheckRayTriCollisionInfo
pub(crate) unsafe extern "C" fn bullet_world_check_ray_tri_collision_info(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    cb: Ptr,
    static_only: bool,
) {
    unsafe {
        let btstart_storage = std::pin::pin!(Storage::<16>::new(None));
        let btstart = btstart_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                start.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        let btend_storage = std::pin::pin!(Storage::<16>::new(None));
        let btend = btend_storage.create(|dst| {
            ffi::init_bt_vector3(
                dst,
                end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            );
        });
        if static_only {
            *cb.add(RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
                .cast::<i32>() = STATIC_FILTER;
        }
        ffi::bt_collision_world_ray_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            btstart,
            btend,
            cb,
        );
        if ffi::ray_result_callback_has_hit(cb) {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::ray_contact_point(
                        start,
                        end,
                        *cb.add(RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION)
                            .cast::<f32>(),
                    )
                    .store(dst);
                }))
                .store(cb.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS));
            }
        }
    }
}

// BulletWorld::UpdateAABB
pub(crate) unsafe extern "C" fn bullet_world_update_aabb(this: Ptr) {
    unsafe {
        ffi::bt_collision_world_update_aabbs(*this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>());
    }
}

// BulletWorld::GetHullShape
pub(crate) unsafe extern "C" fn bullet_world_get_hull_shape(this: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let hsc_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let hsc_iter = hsc_iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(BULLET_WORLD_HULL_SHAPE_CACHE), path);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                hsc_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(BULLET_WORLD_HULL_SHAPE_CACHE));
                }),
            )
        } {
            let mesh_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
            let mesh = mesh_storage.create(|dst| {
                ffi::init_model(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::model_load_obj(
                    mesh,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, view::characters(path).first);
                    }),
                    MDL_SIMPLE as i8,
                );
            }
            let shape: Ptr = ffi::new_bt_convex_hull_shape();
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < view::elements::<4>(mesh.add(MODEL_VERTICES)).len() {
                    {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bt_convex_hull_shape_add_point(
                                shape,
                                tmp_3.create(|dst| {
                                    ffi::init_bt_vector3(
                                        dst,
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(0i32 as u32) as u64),
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(1i32 as u32) as u64),
                                        view::elements::<4>(mesh.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(2i32 as u32) as u64),
                                    );
                                }),
                            );
                        }
                    }
                    i = i.wrapping_add(3i32 as u32);
                }
            }
            ffi::bt_convex_internal_shape_set_margin(shape, 0.0f32);
            *(ffi::map_at_3(this.add(BULLET_WORLD_HULL_SHAPE_CACHE), path)).cast::<Ptr>() = shape;
            shape
        } else {
            *ffi::rb_tree_iterator_get_2(hsc_iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>()
        }
    }
}

// BulletWorld::CreateCustomHullShape
pub(crate) unsafe extern "C" fn bullet_world_create_custom_hull_shape(
    this: Ptr,
    key_value: Ptr,
    points: Ptr,
) {
    unsafe {
        let hsc_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let hsc_iter = hsc_iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(BULLET_WORLD_HULL_SHAPE_CACHE), key_value);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                hsc_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(BULLET_WORLD_HULL_SHAPE_CACHE));
                }),
            )
        } {
            ffi::delete_bt_convex_hull_shape(
                *ffi::rb_tree_iterator_get_2(hsc_iter)
                    .add(PAIR_SECOND)
                    .cast::<Ptr>(),
            );
        }
        let shape: Ptr = ffi::new_bt_convex_hull_shape();
        {
            let range1: Ptr = points;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let point: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bt_convex_hull_shape_add_point(
                                shape,
                                tmp_2.create(|dst| {
                                    ffi::init_bt_vector3(
                                        dst,
                                        point.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        point.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        point.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
        ffi::bt_convex_internal_shape_set_margin(shape, 0.0f32);
        *(ffi::map_at_3(this.add(BULLET_WORLD_HULL_SHAPE_CACHE), key_value)).cast::<Ptr>() = shape;
    }
}

// BulletWorld::GetPairCollisions
pub(crate) unsafe extern "C" fn bullet_world_get_pair_collisions(
    this: Ptr,
    a: Ptr,
    b: Ptr,
    cb: Ptr,
) {
    unsafe {
        ffi::bt_collision_world_contact_pair_test(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            a,
            b,
            cb,
        );
    }
}

// BulletWorld::CreateTempDragConstraint
pub(crate) unsafe extern "C" fn bullet_world_create_temp_drag_constraint(
    this: Ptr,
    mut obj: Ptr,
    from: Ptr,
    to: Ptr,
) {
    unsafe {
        let mut joint: Ptr = ffi::anonymous_namespace_create_drag_joint(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            from,
            to,
            true,
        );
        ffi::bt_discrete_dynamics_world_add_constraint_2(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
        );
        ffi::vector_emplace_back_2(
            this.add(BULLET_WORLD_TEMP_CONSTRAINTS),
            (&raw mut obj).cast::<u8>(),
            (&raw mut joint).cast::<u8>(),
        );
    }
}

// BulletWorld::CreateBoneConstraint
pub(crate) unsafe extern "C" fn bullet_world_create_bone_constraint(
    this: Ptr,
    mut obj: Ptr,
    from: Ptr,
    to: Ptr,
) {
    unsafe {
        let mut joint: Ptr = ffi::anonymous_namespace_create_drag_joint(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            from,
            to,
            false,
        );
        ffi::bt_discrete_dynamics_world_add_constraint_2(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
        );
        ffi::vector_emplace_back_2(
            this.add(BULLET_WORLD_FIXED_CONSTRAINTS),
            (&raw mut obj).cast::<u8>(),
            (&raw mut joint).cast::<u8>(),
        );
    }
}

// BulletWorld::CreateSpikeConstraint
pub(crate) unsafe extern "C" fn bullet_world_create_spike_constraint(
    this: Ptr,
    mut obj: Ptr,
    from: Ptr,
    to: Ptr,
    pos: Ptr,
) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<144>::new(None));
        let p = p_storage.create(|dst| {
            ffi::init_slide_joint(dst);
        });
        ffi::anonymous_namespace_lich_game_slide_joint(
            ffi::bt_rigid_body_get_center_of_mass_transform(
                *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            ),
            from.add(VEC3_ENTRIES),
            to.add(VEC3_ENTRIES),
            pos.add(VEC3_ENTRIES),
            p,
        );
        let mut joint: Ptr = ffi::new_bt_generic6_dof_constraint_2(
            *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
            p.add(SLIDE_JOINT_FRAME),
            true,
        );
        ffi::bt_generic6_dof_constraint_set_linear_lower_limit(joint, p.add(SLIDE_JOINT_BOUNDS));
        ffi::bt_generic6_dof_constraint_set_linear_upper_limit(
            joint,
            p.add(SLIDE_JOINT_BOUNDS).wrapping_add(16),
        );
        ffi::bt_generic6_dof_constraint_set_angular_lower_limit(
            joint,
            p.add(SLIDE_JOINT_BOUNDS).wrapping_add(32),
        );
        ffi::bt_generic6_dof_constraint_set_angular_upper_limit(
            joint,
            p.add(SLIDE_JOINT_BOUNDS).wrapping_add(48),
        );
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    ffi::bt_generic6_dof_constraint_set_param(
                        joint,
                        BT_CONSTRAINT_STOP_ERP as i32,
                        *p.add(SLIDE_JOINT_ERP).cast::<f32>(),
                        i,
                    );
                    ffi::bt_generic6_dof_constraint_set_param(
                        joint,
                        BT_CONSTRAINT_STOP_CFM as i32,
                        *p.add(SLIDE_JOINT_CFM).cast::<f32>(),
                        i,
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        let lin: Ptr = ffi::bt_generic6_dof_constraint_get_translational_limit_motor(joint);
        *lin.add(BT_TRANSLATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR)
            .wrapping_add(2)
            .cast::<bool>() = true;
        *((ffi::bt_vector3_as_float(lin.add(BT_TRANSLATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY)))
            .wrapping_add(8))
        .cast::<f32>() = *p.add(SLIDE_JOINT_TARGET).cast::<f32>();
        *((ffi::bt_vector3_as_float(lin.add(BT_TRANSLATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE)))
            .wrapping_add(8))
        .cast::<f32>() = *p.add(SLIDE_JOINT_FORCE).cast::<f32>();
        let ang: Ptr = ffi::bt_generic6_dof_constraint_get_rotational_limit_motor(joint, 2i32);
        *ang.add(BT_ROTATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR)
            .cast::<bool>() = true;
        *ang.add(BT_ROTATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY)
            .cast::<f32>() = *p.add(SLIDE_JOINT_TARGET).cast::<f32>();
        *ang.add(BT_ROTATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE)
            .cast::<f32>() = *p.add(SLIDE_JOINT_FORCE).cast::<f32>();
        ffi::bt_discrete_dynamics_world_add_constraint_2(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            joint,
        );
        ffi::vector_emplace_back_3(
            this.add(BULLET_WORLD_FIXED_CONSTRAINTS),
            (&raw mut obj).cast::<u8>(),
            (&raw mut joint).cast::<u8>(),
        );
    }
}

// BulletWorld::ClearBoneConstraints
pub(crate) unsafe extern "C" fn bullet_world_clear_bone_constraints(this: Ptr) {
    unsafe {
        ffi::anonymous_namespace_release_joints(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            this.add(BULLET_WORLD_FIXED_CONSTRAINTS),
            NULL,
        );
        ffi::vector_clear(this.add(BULLET_WORLD_FIXED_CONSTRAINTS));
    }
}

// BulletWorld::UpdateSingleAABB
pub(crate) unsafe extern "C" fn bullet_world_update_single_aabb(this: Ptr, bullet_object: Ptr) {
    unsafe {
        ffi::bt_collision_world_update_single_aabb(
            *this.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>(),
            *bullet_object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
        );
    }
}

pub(crate) mod sight;
