//! Physics/bulletcollision from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: bulletcollision.cpp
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
#[path = "bindings/bulletcollision.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, copy_bytes, view};

const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const SLIDE_COLLISION_CONTACT_OBJ_ID: usize = 36;
const SLIDE_COLLISION_CONTACT_TRI: usize = 40;
const ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM: usize = 1016;
const SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL: usize = 24;
const CONTACT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const SLIDE_COLLISION_INFO_CONTACTS: usize = 0;
const CONTACT_SLIDE_CALLBACK_SINGLE_SIDED: usize = 48;
const BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B: usize = 64;
const BT_MANIFOLD_POINT_M_POSITION_WORLD_ON_B: usize = 32;
const SLIDE_COLLISION_CONTACT_NORMAL: usize = 12;
const SLIDE_COLLISION_CONTACT_POINT: usize = 0;
const SWEPT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const LOCAL_CONVEX_RESULT_M_HIT_COLLISION_OBJECT: usize = 0;
const SWEPT_SLIDE_CALLBACK_SINGLE_SIDED: usize = 48;
const LOCAL_CONVEX_RESULT_M_LOCAL_SHAPE_INFO: usize = 8;
const LOCAL_SHAPE_INFO_M_TRIANGLE_INDEX: usize = 4;
const SWEPT_SLIDE_CALLBACK_START_POS: usize = 56;
const SWEPT_SLIDE_CALLBACK_END_POS: usize = 72;
const LOCAL_CONVEX_RESULT_M_HIT_NORMAL_LOCAL: usize = 16;
const LOCAL_CONVEX_RESULT_M_HIT_POINT_LOCAL: usize = 32;
const LOCAL_CONVEX_RESULT_M_HIT_FRACTION: usize = 48;
const SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION: usize = 52;
const CONVEX_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION: usize = 8;
const LOCAL_RAY_RESULT_M_LOCAL_SHAPE_INFO: usize = 8;
const LOCAL_RAY_RESULT_M_HIT_FRACTION: usize = 32;
const RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION: usize = 8;
const LOCAL_RAY_RESULT_M_HIT_NORMAL_LOCAL: usize = 16;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL: usize = 36;
const LOCAL_RAY_RESULT_M_COLLISION_OBJECT: usize = 0;
const RAY_RESULT_CALLBACK_M_COLLISION_OBJECT: usize = 16;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI: usize = 48;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT: usize = 64;
const SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL: usize = 36;
const CONTACT_INFO_OBJECT: usize = 0;
const CONTACT_INFO_POINT: usize = 8;
const CONTACT_INFO_TRI: usize = 24;
const CONTACT_INFO_CALLBACK_CONTACT_INFO: usize = 24;
const RAY_CONTACT_INFO_OBJECT: usize = 0;
const RAY_CONTACT_INFO_HIT_FRACTION: usize = 32;
const SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO: usize = 40;
const TRI_LIST_CALLBACK_TRI_LIST: usize = 24;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 4;
const MESH_COLLISION_CALLBACK_TRI_PAIRS: usize = 24;
const ENV_OBJECT: u32 = 20u32;
const PHY_FIXEDPOINT88: u32 = 4u32;
const PHY_FLOAT: u32 = 0u32;
const PHY_INTEGER: u32 = 2u32;
const TRIANGLE_SHAPE_PROXYTYPE: u32 = 1u32;
const SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE: u32 = 22u32;
const TRIANGLE_MESH_SHAPE_PROXYTYPE: u32 = 21u32;

pub(crate) mod query;
mod solve;
mod surface;
use crate::physics::body;
use surface::xyz;

pub(crate) unsafe extern "C" fn contact_slide_callback_add_single_result(
    this: Ptr,
    cp: Ptr,
    _: Ptr,
    _: i32,
    _: i32,
    hit: Ptr,
    _: i32,
    index: i32,
) -> f32 {
    unsafe {
        let slot = surface::slot(this.add(CONTACT_SLIDE_CALLBACK_COLLISION_INFO));
        let face = if this
            .add(CONTACT_SLIDE_CALLBACK_SINGLE_SIDED)
            .cast::<bool>()
            .read()
        {
            surface::contact_face(hit)
        } else {
            None
        };
        if face.is_some() {
            surface::owner(body::wrapped_body(hit), index, slot);
        }
        if let Some(plane) = solve::contact(
            face.as_ref(),
            xyz(cp.add(BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B)),
            xyz(cp.add(BT_MANIFOLD_POINT_M_POSITION_WORLD_ON_B)),
        ) {
            surface::commit(slot, plane);
        }
        1.
    }
}

pub(crate) unsafe extern "C" fn swept_slide_callback_add_single_result(
    this: Ptr,
    result: Ptr,
    world_normal: bool,
) -> f32 {
    unsafe {
        let slot = surface::slot(this.add(SWEPT_SLIDE_CALLBACK_COLLISION_INFO));
        let hit = result
            .add(LOCAL_CONVEX_RESULT_M_HIT_COLLISION_OBJECT)
            .cast::<Ptr>()
            .read();
        let shape = body::shape(hit);
        let world = body::world(hit);
        let kind = body::kind(shape) as u32;
        let scaled = kind == SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE;
        let info = result
            .add(LOCAL_CONVEX_RESULT_M_LOCAL_SHAPE_INFO)
            .cast::<Ptr>()
            .read();
        let face = if this
            .add(SWEPT_SLIDE_CALLBACK_SINGLE_SIDED)
            .cast::<bool>()
            .read()
            && !info.is_null()
            && (scaled || kind == TRIANGLE_MESH_SHAPE_PROXYTYPE)
        {
            let mesh = if scaled {
                body::mesh_child(shape)
            } else {
                shape
            };
            let triangle = info
                .add(LOCAL_SHAPE_INFO_M_TRIANGLE_INDEX)
                .cast::<i32>()
                .read();
            let Some(face) = surface::sweep_face(mesh, triangle, body::scaling(shape), world)
            else {
                return 1.;
            };
            surface::owner(hit, triangle, slot);
            Some(face)
        } else {
            None
        };
        // Scaled meshes already supply world normals even if the flag is false.
        let rotation = (!world_normal && !scaled).then(|| surface::rotation(world));
        let sweep = solve::Sweep {
            start: xyz(this.add(SWEPT_SLIDE_CALLBACK_START_POS)),
            end: xyz(this.add(SWEPT_SLIDE_CALLBACK_END_POS)),
            normal: xyz(result.add(LOCAL_CONVEX_RESULT_M_HIT_NORMAL_LOCAL)),
            point: xyz(result.add(LOCAL_CONVEX_RESULT_M_HIT_POINT_LOCAL)),
            fraction: result
                .add(LOCAL_CONVEX_RESULT_M_HIT_FRACTION)
                .cast::<f32>()
                .read(),
        };
        let closest = this
            .add(SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION)
            .cast::<f32>();
        if let Some(out) = sweep.solve(face.as_ref(), rotation, closest.read()) {
            closest.write(out.nearest);
            if let Some(plane) = out.plane {
                surface::commit(slot, plane);
                // Overgrowth needs all valid planes even beyond the first hit.
                this.add(CONVEX_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION)
                    .cast::<f32>()
                    .write(1.);
            }
        }
        1.
    }
}

unsafe fn accept_ray(this: Ptr, ray: Ptr, include_face: bool) -> f32 {
    unsafe {
        let limit = this
            .add(RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION)
            .cast::<f32>();
        let fraction = ray
            .add(LOCAL_RAY_RESULT_M_HIT_FRACTION)
            .cast::<f32>()
            .read();
        let normal = xyz(ray.add(LOCAL_RAY_RESULT_M_HIT_NORMAL_LOCAL));
        let face = if include_face {
            let info = ray
                .add(LOCAL_RAY_RESULT_M_LOCAL_SHAPE_INFO)
                .cast::<Ptr>()
                .read();
            (!info.is_null()).then(|| {
                info.add(LOCAL_SHAPE_INFO_M_TRIANGLE_INDEX)
                    .cast::<i32>()
                    .read()
            })
        } else {
            None
        };
        if let Some(triangle) = solve::ray(fraction, limit.read(), normal, face) {
            let obj = ray
                .add(LOCAL_RAY_RESULT_M_COLLISION_OBJECT)
                .cast::<Ptr>()
                .read();
            let offset = if include_face {
                SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL
            } else {
                SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL
            };
            this.add(offset).cast::<[f32; 3]>().write(normal);
            limit.write(fraction);
            this.add(RAY_RESULT_CALLBACK_M_COLLISION_OBJECT)
                .cast::<Ptr>()
                .write(obj);
            if include_face {
                this.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI)
                    .cast::<i32>()
                    .write(triangle);
                this.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT)
                    .cast::<Ptr>()
                    .write(body::user(obj));
            }
        }
        limit.read()
    }
}

pub(crate) unsafe extern "C" fn simple_ray_tri_result_callback_add_single_result(
    this: Ptr,
    ray: Ptr,
    _: bool,
) -> f32 {
    unsafe { accept_ray(this, ray, true) }
}

pub(crate) unsafe extern "C" fn simple_ray_result_callback_add_single_result(
    this: Ptr,
    ray: Ptr,
    _: bool,
) -> f32 {
    unsafe { accept_ray(this, ray, false) }
}

// ContactInfoCallback::addSingleResult
pub(crate) unsafe extern "C" fn contact_info_callback_add_single_result(
    this: Ptr,
    cp: Ptr,
    col_obj_wrap0: Ptr,
    _part_id0: i32,
    _index0: i32,
    col_obj_wrap1: Ptr,
    _part_id1: i32,
    index1: i32,
) -> f32 {
    unsafe {
        let point_world_storage = std::pin::pin!(Storage::<16>::new(None));
        let point_world = point_world_storage.create(|dst| {
            copy_bytes(cp.add(BT_MANIFOLD_POINT_M_POSITION_WORLD_ON_B), dst, 16);
        });
        let ci_storage = std::pin::pin!(Storage::<32>::new(None));
        let ci = ci_storage.create(|dst| {
            ffi::init_contact_info(dst);
        });
        *ci.add(CONTACT_INFO_OBJECT).cast::<Ptr>() = ffi::bt_collision_object_get_user_pointer(
            ffi::bt_collision_object_wrapper_get_collision_object(col_obj_wrap1),
        );
        if (*ci.add(CONTACT_INFO_OBJECT).cast::<Ptr>()).is_null() {
            *ci.add(CONTACT_INFO_OBJECT).cast::<Ptr>() = ffi::bt_collision_object_get_user_pointer(
                ffi::bt_collision_object_wrapper_get_collision_object(col_obj_wrap0),
            );
        }
        ffi::bt_vector3_assign(ci.add(CONTACT_INFO_POINT), point_world);
        *ci.add(CONTACT_INFO_TRI).cast::<i32>() = index1;
        ffi::bt_aligned_object_array_push_back(this.add(CONTACT_INFO_CALLBACK_CONTACT_INFO), ci);
        1.0f32
    }
}

// SimpleRayResultCallbackInfo::addSingleResult
pub(crate) unsafe extern "C" fn simple_ray_result_callback_info_add_single_result(
    this: Ptr,
    cp: Ptr,
    _normal_in_world_space: bool,
) -> f32 {
    unsafe {
        let ci_storage = std::pin::pin!(Storage::<40>::new(None));
        let ci = ci_storage.create(|dst| {
            ffi::init_ray_contact_info(dst);
        });
        *ci.add(RAY_CONTACT_INFO_OBJECT).cast::<Ptr>() = ffi::bt_collision_object_get_user_pointer(
            *cp.add(LOCAL_RAY_RESULT_M_COLLISION_OBJECT).cast::<Ptr>(),
        );
        *ci.add(RAY_CONTACT_INFO_HIT_FRACTION).cast::<f32>() =
            *cp.add(LOCAL_RAY_RESULT_M_HIT_FRACTION).cast::<f32>();
        ffi::bt_aligned_object_array_push_back_2(
            this.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
            ci,
        );
        1.0f32
    }
}

// TriListCallback::addSingleResult
pub(crate) unsafe extern "C" fn tri_list_callback_add_single_result(
    this: Ptr,
    _cp: Ptr,
    _col_obj_wrap0: Ptr,
    _part_id0: i32,
    _index0: i32,
    col_obj_wrap1: Ptr,
    _part_id1: i32,
    mut index1: i32,
) -> f32 {
    unsafe {
        let mut obj: Ptr = ffi::bt_collision_object_get_user_pointer(
            ffi::bt_collision_object_wrapper_get_collision_object(col_obj_wrap1),
        );
        if !obj.is_null() {
            ffi::vector_push_back(
                ffi::map_at(
                    *this.add(TRI_LIST_CALLBACK_TRI_LIST).cast::<Ptr>(),
                    (&raw mut obj).cast::<u8>(),
                ),
                (&raw mut index1).cast::<u8>(),
            );
        }
        1.0f32
    }
}

// The SDK returns three floats by value. Ignore Bullet's extra lane.

// MeshCollisionCallback::addSingleResult
pub(crate) unsafe extern "C" fn mesh_collision_callback_add_single_result(
    this: Ptr,
    _cp: Ptr,
    _col_obj0_wrap: Ptr,
    _part_id0: i32,
    index0: i32,
    _col_obj1_wrap: Ptr,
    _part_id1: i32,
    index1: i32,
) -> f32 {
    unsafe {
        let pair_storage = std::pin::pin!(Storage::<8>::new(None));
        let pair = pair_storage.create(|dst| {
            ffi::init_pair(dst);
        });
        *pair.add(PAIR_FIRST).cast::<i32>() = index0;
        *pair.add(PAIR_SECOND).cast::<i32>() = index1;
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            tmp.create(|dst| {
                ffi::set_insert(dst, this.add(MESH_COLLISION_CALLBACK_TRI_PAIRS), pair);
            });
        }
        1.0f32
    }
}
