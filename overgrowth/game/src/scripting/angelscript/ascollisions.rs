//! Scripting/angelscript/ascollisions from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ascollisions.cpp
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
#[path = "bindings/ascollisions.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const AS_COLLISIONS_AS_COL: usize = 8;
const SPHERE_COLLISION_POSITION: usize = 4;
const SPHERE_COLLISION_RADIUS: usize = 0;
const CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK: usize = 12;
const CONTACT_SLIDE_CALLBACK_SINGLE_SIDED: usize = 48;
const AS_COLLISIONS_SCENEGRAPH: usize = 0;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const SPHERE_COLLISION_ADJUSTED_POSITION: usize = 16;
const CONTACT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const SCENE_GRAPH_PLANT_BULLET_WORLD: usize = 33416;
const CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK: usize = 16;
const SWEPT_SLIDE_CALLBACK_COLLISION_INFO: usize = 24;
const SWEPT_SLIDE_CALLBACK_SINGLE_SIDED: usize = 48;
const SPHERE_COLLISION_CONTACTS: usize = 32;
const SLIDE_COLLISION_INFO_CONTACTS: usize = 0;
const COLLISION_POINT_POSITION: usize = 0;
const COLLISION_POINT_NORMAL: usize = 12;
const COLLISION_POINT_CUSTOM_NORMAL: usize = 24;
const COLLISION_POINT_ID: usize = 36;
const COLLISION_POINT_TRI: usize = 40;
const CONTACT_INFO_CALLBACK_CONTACT_INFO: usize = 24;
const CONTACT_INFO_POINT: usize = 8;
const CONTACT_INFO_OBJECT: usize = 0;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO: usize = 40;
const RAY_CONTACT_INFO_POINT: usize = 8;
const RAY_CONTACT_INFO_OBJECT: usize = 0;
const SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION: usize = 52;
const SINGLE_SIDED: u32 = 0u32;
const DOUBLE_SIDED: u32 = 1u32;
const STATIC_FILTER: i32 = 2i32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_POD: u32 = 8u32;
const AS_OBJ_APP_CLASS: u32 = 256u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;

// LineLineIntersect
pub(crate) unsafe extern "C" fn line_line_intersect(
    p1: Ptr,
    p2: Ptr,
    p3: Ptr,
    p4: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        let p13_storage = std::pin::pin!(Storage::<12>::new(None));
        let p13 = p13_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let p43_storage = std::pin::pin!(Storage::<12>::new(None));
        let p43 = p43_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let p21_storage = std::pin::pin!(Storage::<12>::new(None));
        let p21 = p21_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut d1343: f32 = 0.0f32;
        let mut d4321: f32 = 0.0f32;
        let mut d1321: f32 = 0.0f32;
        let mut d4343: f32 = 0.0f32;
        let mut d2121: f32 = 0.0f32;
        let mut numer: f32 = 0.0f32;
        let mut denom: f32 = 0.0f32;
        let eps: f32 = 1E-6_f32;
        *(p13.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p1.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p13.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p1.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p13.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p1.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p4.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p4.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p4.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p3.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
        if ((ffi::std_fabs(*(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            < eps)
            && (ffi::std_fabs(
                *(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ) < eps))
            && (ffi::std_fabs(
                *(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ) < eps)
        {
            return view::Components::<2>::splat(0.0f32);
        }
        *(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p2.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p1.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p2.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p1.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
        *(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() =
            *(p2.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                - *(p1.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
        if ((ffi::std_fabs(*(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            < eps)
            && (ffi::std_fabs(
                *(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ) < eps))
            && (ffi::std_fabs(
                *(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ) < eps)
        {
            return view::Components::<2>::splat(0.0f32);
        }
        d1343 = ((*(p13.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * *(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            + (*(p13.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            + (*(p13.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>());
        d4321 = ((*(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * *(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            + (*(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            + (*(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>());
        d1321 = ((*(p13.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * *(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            + (*(p13.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            + (*(p13.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>());
        d4343 = ((*(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * *(p43.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            + (*(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p43.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            + (*(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p43.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>());
        d2121 = ((*(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
            * *(p21.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
            + (*(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
            + (*(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                * *(p21.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>());
        denom = (d2121 * d4343) - (d4321 * d4321);
        if ffi::std_fabs(denom) < eps {
            return view::Components::<2>::splat(0.0f32);
        }
        numer = (d1343 * d4321) - (d1321 * d4343);
        let mua: f32 = numer / denom;
        let mub: f32 = (d1343 + (d4321 * mua)) / d4343;
        view::Components::<2>([mua, mub])
    }
}

// ASLineLineIntersect
pub(crate) unsafe extern "C" fn as_line_line_intersect(
    mut p1: view::Components<3>,
    mut p2: view::Components<3>,
    mut p3: view::Components<3>,
    mut p4: view::Components<3>,
) -> view::Components<3> {
    let p1: Ptr = std::ptr::from_mut(&mut p1).cast();
    let p2: Ptr = std::ptr::from_mut(&mut p2).cast();
    let p3: Ptr = std::ptr::from_mut(&mut p3).cast();
    let p4: Ptr = std::ptr::from_mut(&mut p4).cast();
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let vec_storage = std::pin::pin!(Storage::<8>::new(None));
        let vec = vec_storage.create(|dst| {
            ffi::line_line_intersect(p1, p2, p3, p4).store(dst);
        });
        (view::Components::<3>([
            *(vec.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
            *(vec.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
            0.0f32,
        ]))
        .store(output);
        script_result
    }
}

// ASCollisions::ASGetSlidingSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_sliding_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_sliding_sphere_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                this.add(AS_COLLISIONS_AS_COL),
                SINGLE_SIDED,
            );
        }
    }
}

// ASCollisions::ASGetSlidingSphereCollisionDoubleSided
pub(crate) unsafe extern "C" fn as_collisions_as_get_sliding_sphere_collision_double_sided(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_sliding_sphere_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                this.add(AS_COLLISIONS_AS_COL),
                DOUBLE_SIDED,
            );
        }
    }
}

// ASCollisions::GetSlidingSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_get_sliding_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    col: Ptr,
    sides: u32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        view::Components::<3>::load(pos).store(col.add(SPHERE_COLLISION_POSITION));
        *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_slide_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        if (sides as i32) == (DOUBLE_SIDED as i32) {
            *cb.add(CONTACT_SLIDE_CALLBACK_SINGLE_SIDED).cast::<bool>() = false;
        }
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_sphere_collisions(
            bullet_world,
            col.add(SPHERE_COLLISION_POSITION),
            *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
            cb,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::bullet_world_apply_sphere_slide(
                    bullet_world,
                    col.add(SPHERE_COLLISION_POSITION),
                    *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
                    cb.add(CONTACT_SLIDE_CALLBACK_COLLISION_INFO),
                )
                .store(dst);
            }))
            .store(col.add(SPHERE_COLLISION_ADJUSTED_POSITION));
        }
        ffi::sphere_collision_set_from_callback(col, cb);
    }
}

// ASCollisions::GetSlidingScaledSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_get_sliding_scaled_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    mut scale: crate::view::Components<3>,
    col: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        view::Components::<3>::load(pos).store(col.add(SPHERE_COLLISION_POSITION));
        *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_slide_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_scaled_sphere_collisions(
            bullet_world,
            col.add(SPHERE_COLLISION_POSITION),
            *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
            scale,
            cb,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::bullet_world_apply_scaled_sphere_slide(
                    bullet_world,
                    col.add(SPHERE_COLLISION_POSITION),
                    *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
                    scale,
                    cb.add(CONTACT_SLIDE_CALLBACK_COLLISION_INFO),
                )
                .store(dst);
            }))
            .store(col.add(SPHERE_COLLISION_ADJUSTED_POSITION));
        }
        ffi::sphere_collision_set_from_callback(col, cb);
    }
}

// ASCollisions::ASGetScaledSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_scaled_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    mut scale: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_scaled_sphere_collision(
                this,
                tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                }),
                radius,
                tmp_2.create(|dst| {
                    copy_bytes(scale, dst, 12);
                }),
                this.add(AS_COLLISIONS_AS_COL),
            );
        }
    }
}

// ASCollisions::ASGetScaledSpherePlantCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_scaled_sphere_plant_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    mut scale: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_scaled_sphere_collision_2(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(scale, dst, 12);
                })),
                this.add(AS_COLLISIONS_AS_COL),
                true,
            );
        }
        view::Components::<3>::load(pos).store(
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_POSITION),
        );
        *this
            .add(AS_COLLISIONS_AS_COL)
            .add(SPHERE_COLLISION_RADIUS)
            .cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        let bw: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_PLANT_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_scaled_sphere_collisions(
            bw,
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_POSITION),
            *this
                .add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_RADIUS)
                .cast::<f32>(),
            scale,
            cb,
        );
        let result = this.add(AS_COLLISIONS_AS_COL);
        ffi::sphere_collision_set_from_callback_2(result, cb);
        if crate::main::scenegraph::placements::fixed_updates() {
            let hits = view::elements::<44>(result.add(SPHERE_COLLISION_CONTACTS));
            if hits.len() > 1 {
                order_foliage(std::slice::from_raw_parts_mut(
                    hits.first.cast::<CollisionPoint>(),
                    hits.len() as usize,
                ));
            }
        }
    }
}

// ASCollisions::ASGetSlidingScaledSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_sliding_scaled_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    mut scale: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_sliding_scaled_sphere_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(scale, dst, 12);
                })),
                this.add(AS_COLLISIONS_AS_COL),
            );
        }
    }
}

// ASCollisions::GetScaledSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_get_scaled_sphere_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    mut scale: crate::view::Components<3>,
    col: Ptr,
    plant_world: bool,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        view::Components::<3>::load(pos).store(col.add(SPHERE_COLLISION_POSITION));
        *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_slide_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        let bullet_world: Ptr = if plant_world {
            *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_PLANT_BULLET_WORLD))
            .cast::<Ptr>()
        } else {
            *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>()
        };
        ffi::bullet_world_get_scaled_sphere_collisions(
            bullet_world,
            col.add(SPHERE_COLLISION_POSITION),
            *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
            scale,
            cb,
        );
        ffi::sphere_collision_set_from_callback(col, cb);
    }
}

// ASCollisions::ASGetCylinderCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_cylinder_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    height: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_cylinder_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                height,
                this.add(AS_COLLISIONS_AS_COL),
                SINGLE_SIDED,
            );
        }
    }
}

// ASCollisions::ASGetCylinderCollisionDoubleSided
pub(crate) unsafe extern "C" fn as_collisions_as_get_cylinder_collision_double_sided(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    height: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_cylinder_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                height,
                this.add(AS_COLLISIONS_AS_COL),
                DOUBLE_SIDED,
            );
        }
    }
}

// ASCollisions::GetCylinderCollision
pub(crate) unsafe extern "C" fn as_collisions_get_cylinder_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    height: f32,
    col: Ptr,
    sides: u32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        view::Components::<3>::load(pos).store(col.add(SPHERE_COLLISION_POSITION));
        *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_slide_callback(dst);
        });
        *cb.add(CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        if (sides as i32) == (DOUBLE_SIDED as i32) {
            *cb.add(CONTACT_SLIDE_CALLBACK_SINGLE_SIDED).cast::<bool>() = false;
        }
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_cylinder_collisions(
            bullet_world,
            col.add(SPHERE_COLLISION_POSITION),
            *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
            height,
            cb,
        );
        ffi::sphere_collision_set_from_callback(col, cb);
    }
}

// ASCollisions::ASGetSweptSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_swept_sphere_collision(
    this: Ptr,
    pos: Ptr,
    pos2: Ptr,
    radius: f32,
) {
    unsafe {
        ffi::as_collisions_get_swept_sphere_collision(
            this,
            pos,
            pos2,
            radius,
            this.add(AS_COLLISIONS_AS_COL),
        );
    }
}

// ASCollisions::ASGetSweptBoxCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_swept_box_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    mut dimensions: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    let dimensions = (&raw mut dimensions).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_swept_box_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(pos2, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_3.create(|dst| {
                    copy_bytes(dimensions, dst, 12);
                })),
                this.add(AS_COLLISIONS_AS_COL),
            );
        }
    }
}

// ASCollisions::GetSweptSphereCollision
pub(crate) unsafe extern "C" fn as_collisions_get_swept_sphere_collision(
    this: Ptr,
    pos: Ptr,
    pos2: Ptr,
    radius: f32,
    col: Ptr,
) {
    unsafe {
        *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>() = radius;
        let cb_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_swept_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_swept_slide_callback(dst);
        });
        *cb.add(CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_swept_sphere_collisions(
            bullet_world,
            pos,
            pos2,
            *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
            cb,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::bullet_world_apply_sphere_slide(
                    bullet_world,
                    pos2,
                    *col.add(SPHERE_COLLISION_RADIUS).cast::<f32>(),
                    cb.add(SWEPT_SLIDE_CALLBACK_COLLISION_INFO),
                )
                .store(dst);
            }))
            .store(col.add(SPHERE_COLLISION_ADJUSTED_POSITION));
        }
        ffi::sphere_collision_set_from_callback_3(col, pos, pos2, cb);
    }
}

// ASCollisions::GetSweptBoxCollision
pub(crate) unsafe extern "C" fn as_collisions_get_swept_box_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    mut dimensions: crate::view::Components<3>,
    col: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    let dimensions = (&raw mut dimensions).cast::<u8>();
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_swept_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_swept_slide_callback(dst);
        });
        *cb.add(CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_swept_box_collisions(bullet_world, pos, pos2, dimensions, cb);
        ffi::sphere_collision_set_from_callback_3(col, pos, pos2, cb);
    }
}

// ASCollisions::GetSweptCylinderCollision
pub(crate) unsafe extern "C" fn as_collisions_get_swept_cylinder_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    radius: f32,
    height: f32,
    col: Ptr,
    sides: u32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_swept_slide_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_swept_slide_callback(dst);
        });
        *cb.add(CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK)
            .cast::<i32>() = STATIC_FILTER;
        if (sides as i32) == (DOUBLE_SIDED as i32) {
            *cb.add(SWEPT_SLIDE_CALLBACK_SINGLE_SIDED).cast::<bool>() = false;
        }
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        ffi::bullet_world_get_swept_cylinder_collisions(
            bullet_world,
            pos,
            pos2,
            radius,
            height,
            cb,
        );
        ffi::sphere_collision_set_from_callback_3(col, pos, pos2, cb);
    }
}

// ASCollisions::ASGetSweptCylinderCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_swept_cylinder_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    radius: f32,
    height: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_swept_cylinder_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(pos2, dst, 12);
                })),
                radius,
                height,
                this.add(AS_COLLISIONS_AS_COL),
                SINGLE_SIDED,
            );
        }
    }
}

// ASCollisions::ASGetSweptCylinderCollisionDoubleSided
pub(crate) unsafe extern "C" fn as_collisions_as_get_swept_cylinder_collision_double_sided(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    radius: f32,
    height: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_swept_cylinder_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(pos2, dst, 12);
                })),
                radius,
                height,
                this.add(AS_COLLISIONS_AS_COL),
                DOUBLE_SIDED,
            );
        }
    }
}

// Both slide callbacks report the same fields in the same order as the
// public script record. The native layout checks cover every member.
const CONTACTS: view::vector::Ops = view::vector::Ops::plain(44);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct CollisionPoint {
    position: [f32; 3],
    normal: [f32; 3],
    custom_normal: [f32; 3],
    object: i32,
    triangle: i32,
}

const _: () = {
    assert!(size_of::<CollisionPoint>() == 44);
    assert!(std::mem::offset_of!(CollisionPoint, position) == COLLISION_POINT_POSITION);
    assert!(std::mem::offset_of!(CollisionPoint, normal) == COLLISION_POINT_NORMAL);
    assert!(std::mem::offset_of!(CollisionPoint, custom_normal) == COLLISION_POINT_CUSTOM_NORMAL);
    assert!(std::mem::offset_of!(CollisionPoint, object) == COLLISION_POINT_ID);
    assert!(std::mem::offset_of!(CollisionPoint, triangle) == COLLISION_POINT_TRI);
};

pub(crate) unsafe extern "C" fn num_contacts(this: Ptr) -> u64 {
    unsafe { view::elements::<44>(this.add(SPHERE_COLLISION_CONTACTS)).len() }
}

unsafe extern "C" fn script_num_contacts(this: Ptr) -> i32 {
    i32::try_from(unsafe { num_contacts(this) }).unwrap_or(i32::MAX)
}

unsafe extern "C" fn get_contact(this: Ptr, index: i32) -> CollisionPoint {
    let hits = unsafe { view::elements::<44>(this.add(SPHERE_COLLISION_CONTACTS)) };
    if index < 0 || index as u64 >= hits.len() {
        return CollisionPoint {
            object: -1,
            triangle: -1,
            ..Default::default()
        };
    }
    unsafe { hits.get(index as u64).cast::<CollisionPoint>().read() }
}

pub(crate) unsafe extern "C" fn sphere_collision_set_from_callback(this: Ptr, cb: Ptr) {
    unsafe {
        CONTACTS.assign(
            this.add(SPHERE_COLLISION_CONTACTS),
            cb.add(SWEPT_SLIDE_CALLBACK_COLLISION_INFO + SLIDE_COLLISION_INFO_CONTACTS),
        );
    }
}

pub(crate) unsafe extern "C" fn sphere_collision_set_from_callback_2(this: Ptr, cb: Ptr) {
    unsafe {
        CONTACTS.assign(
            this.add(SPHERE_COLLISION_CONTACTS),
            cb.add(CONTACT_SLIDE_CALLBACK_COLLISION_INFO + SLIDE_COLLISION_INFO_CONTACTS),
        );
    }
}

// The non-slide queries provide a point and a Bullet object. Neither
// callback provides a surface normal. Keep the resize and overwrite
// semantics of SetFromCallback, including ownerless terrain.
unsafe fn points<const STRIDE: usize>(this: Ptr, list: Ptr, owner: usize, point: usize) {
    unsafe {
        let count = ffi::bt_aligned_object_array_size(list);
        let target = this.add(SPHERE_COLLISION_CONTACTS);
        CONTACTS.resize(target, count as u64);
        let hits = view::elements::<44>(target);
        for i in 0..count {
            let entry = crate::physics::body::array_at::<STRIDE>(list, i);
            let body = entry.add(owner).cast::<Ptr>().read();
            let object = if body.is_null() {
                crate::NULL
            } else {
                body.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>().read()
            };
            let hit = hits.get(i as u64).cast::<CollisionPoint>();
            (*hit).position = entry.add(point).cast::<[f32; 3]>().read();
            (*hit).normal = [0.0; 3];
            (*hit).object = if object.is_null() {
                -1
            } else {
                ffi::object_get_id(object)
            };
        }
    }
}

pub(crate) unsafe extern "C" fn sphere_collision_set_from_callback_3(this: Ptr, cb: Ptr) {
    unsafe {
        points::<32>(
            this,
            cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
            CONTACT_INFO_OBJECT,
            CONTACT_INFO_POINT,
        );
    }
}

pub(crate) unsafe extern "C" fn sphere_collision_set_from_callback_4(this: Ptr, cb: Ptr) {
    unsafe {
        points::<40>(
            this,
            cb.add(SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO),
            RAY_CONTACT_INFO_OBJECT,
            RAY_CONTACT_INFO_POINT,
        );
    }
}

pub(crate) unsafe extern "C" fn sphere_collision_set_from_callback_5(
    this: Ptr,
    pos: Ptr,
    pos2: Ptr,
    cb: Ptr,
) {
    unsafe {
        sphere_collision_set_from_callback(this, cb);
        let dst = this.add(SPHERE_COLLISION_POSITION);
        if num_contacts(this) == 0 {
            view::Components::<3>::load(pos2).store(dst);
        } else {
            let fraction = cb
                .add(SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION)
                .cast::<f32>()
                .read();
            ffi::mix(dst, pos, pos2, fraction);
        }
    }
}

// ASGetPlantRayCollision
pub(crate) unsafe extern "C" fn as_get_plant_ray_collision(
    as_collisions: Ptr,
    mut start: view::Components<3>,
    mut end: view::Components<3>,
) {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    unsafe {
        ffi::vector_clear(
            as_collisions
                .add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_CONTACTS),
        );
        let bullet_world: Ptr = *((*as_collisions.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_PLANT_BULLET_WORLD))
        .cast::<Ptr>();
        let cb_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_result_callback_info
        )));
        let cb = cb_storage.create(|dst| {
            ffi::init_simple_ray_result_callback_info(dst);
        });
        ffi::bullet_world_check_ray_collision_info(bullet_world, start, end, cb, true);
        ffi::sphere_collision_set_from_callback_5(as_collisions.add(AS_COLLISIONS_AS_COL), cb);
    }
}

// ASCollisions::AttachToContext
pub(crate) unsafe extern "C" fn as_collisions_attach_to_context(this: Ptr, as_context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(as_context, c_text(c"CollisionSides"));
        ffi::as_context_register_enum_value(
            as_context,
            c_text(c"CollisionSides"),
            c_text(c"DOUBLE_SIDED"),
            DOUBLE_SIDED as i32,
        );
        ffi::as_context_register_enum_value(
            as_context,
            c_text(c"CollisionSides"),
            c_text(c"SINGLE_SIDED"),
            SINGLE_SIDED as i32,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"CollisionPoint"),
            44u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"CollisionPoint"),
            c_text(c"vec3 position"),
            COLLISION_POINT_POSITION as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"CollisionPoint"),
            c_text(c"vec3 normal"),
            COLLISION_POINT_NORMAL as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"CollisionPoint"),
            c_text(c"vec3 custom_normal"),
            COLLISION_POINT_CUSTOM_NORMAL as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"CollisionPoint"),
            c_text(c"int id"),
            COLLISION_POINT_ID as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"CollisionPoint"),
            c_text(c"int tri"),
            COLLISION_POINT_TRI as i32,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"SphereCollision"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"SphereCollision"),
            c_text(c"vec3 position"),
            SPHERE_COLLISION_POSITION as i32,
        );
        ffi::as_context_register_object_property_2(
            as_context,
            c_text(c"SphereCollision"),
            c_text(c"vec3 adjusted_position"),
            SPHERE_COLLISION_ADJUSTED_POSITION as i32,
            c_text(c"Position after collision response is applied"),
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"SphereCollision"),
            c_text(c"float radius"),
            SPHERE_COLLISION_RADIUS as i32,
        );
        HostCall::Method(script_num_contacts as *const ()).method(
            as_context,
            c"SphereCollision",
            c"int NumContacts()",
            None,
        );
        HostCall::Method(get_contact as *const ()).method(
            as_context,
            c"SphereCollision",
            c"CollisionPoint GetContact(int)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"ASCollisions"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_get_sliding_capsule_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"vec3 GetSlidingCapsuleCollision(vec3 start, vec3 end, float radius)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_sliding_sphere_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSlidingSphereCollision(vec3 pos, float radius)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_sliding_sphere_collision_double_sided as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSlidingSphereCollisionDoubleSided(vec3 pos, float radius)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_scaled_sphere_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetScaledSphereCollision(vec3 pos, float radius, vec3 scale)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_scaled_sphere_plant_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetScaledSpherePlantCollision(vec3 pos, float radius, vec3 scale)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_sliding_scaled_sphere_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSlidingScaledSphereCollision(vec3 pos, float radius, vec3 scale)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_as_get_cylinder_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"void GetCylinderCollision(vec3 pos, float radius, float height)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_cylinder_collision_double_sided as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetCylinderCollisionDoubleSided(vec3 pos, float radius, float height)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_sphere_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"void GetSweptSphereCollision(const vec3 &in start, const vec3 &in end, float radius)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_sphere_collision_characters as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSweptSphereCollisionCharacters(vec3 start, vec3 end, float radius)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_cylinder_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSweptCylinderCollision(vec3 start, vec3 end, float radius, float height)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_cylinder_collision_double_sided as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetSweptCylinderCollisionDoubleSided(vec3 start, vec3 end, float radius, float height)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_box_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"void GetSweptBoxCollision(vec3 start, vec3 end, vec3 dimensions)",
            None,
        );
        HostCall::Method(crate::scripting::angelscript::ascollisions::as_collisions_as_check_ray_collision_characters as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void CheckRayCollisionCharacters(vec3 start, vec3 end)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_get_ray_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"vec3 GetRayCollision(vec3 start, vec3 end)",
            None,
        );
        HostCall::Method(sight_ray as *const ()).method(
            as_context,
            c"ASCollisions",
            c"vec3 GetSightRayCollision(const vec3 &in start, const vec3 &in end)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_as_get_obj_ray_collision
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"void GetObjRayCollision(vec3 start, vec3 end)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_plant_ray_collision as *const ()).method(
            as_context,
            c"ASCollisions",
            c"void GetPlantRayCollision(vec3 start, vec3 end)",
            None,
        );
        HostCall::Method(
            crate::scripting::angelscript::ascollisions::as_collisions_as_get_objects_in_sphere
                as *const (),
        )
        .method(
            as_context,
            c"ASCollisions",
            c"void GetObjectsInSphere(vec3 pos, float radius)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_global_property(
            as_context,
            c_text(c"ASCollisions col"),
            this,
            c_text(c"Used to access collision functions"),
        );
        ffi::as_context_register_global_property(
            as_context,
            c_text(c"SphereCollision sphere_col"),
            this.add(AS_COLLISIONS_AS_COL),
            c_text(c"Stores results of collision functions"),
        );
        HostCall::Cdecl(self::as_line_line_intersect as *const ()).function(
            as_context,
            c"vec3 LineLineIntersect(vec3 start_a, vec3 end_a, vec3 start_b, vec3 end_b)",
            Some(c"Get closest point between two line segments"),
        );
    }
}

// ASCollisions::ASCollisions
pub(crate) unsafe fn initialize_as_collisions_as_collisions(this: Ptr, scenegraph: Ptr) {
    unsafe {
        *this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>() = scenegraph;
        ffi::init_sphere_collision(this.add(AS_COLLISIONS_AS_COL));
    }
}

// ASCollisions::GetSlidingCapsuleCollision
pub(crate) unsafe extern "C" fn as_collisions_get_sliding_capsule_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    radius: f32,
) -> crate::view::Components<3> {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();

    unsafe {
        ffi::bullet_world_check_capsule_collision_slide(
            *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            pos,
            pos2,
            radius,
        )
    }
}

// ASCollisions::GetRayCollision
pub(crate) unsafe extern "C" fn as_collisions_get_ray_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
) -> crate::view::Components<3> {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();

    unsafe {
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::bullet_world_check_ray_collision(
            *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            pos,
            pos2,
            point,
        );
        crate::view::Components::<3>::load(point)
    }
}

// Keep the exact start and end of every sub-ray. One longer physics query
// would not give the same first contact at triangle boundaries. This call
// leaves the separate plant query and its contact buffer to the script.
unsafe extern "C" fn sight_ray(
    this: Ptr,
    start: &crate::math::script::operand::Arg<view::Components<3>>,
    end: &crate::math::script::operand::Arg<view::Components<3>>,
) -> view::Components<3> {
    use crate::math::script::{distance, mix};
    let segments = ((distance(start, end) / 5.) as i32).clamp(1, 10);
    let (a, b) = (start.read(), end.read());
    let mut from = mix(a, b, 0.);
    let mut hit = b;
    for i in 1..=segments {
        let to = mix(a, b, i as f32 / segments as f32);
        hit = unsafe { as_collisions_get_ray_collision(this, from, to) };
        if hit.0 != to.0 {
            break;
        }
        from = to;
    }
    hit
}

// ASCollisions::ASGetObjRayCollision
pub(crate) unsafe extern "C" fn as_collisions_as_get_obj_ray_collision(
    this: Ptr,
    mut start: crate::view::Components<3>,
    mut end: crate::view::Components<3>,
) {
    let start = (&raw mut start).cast::<u8>();
    let end = (&raw mut end).cast::<u8>();
    unsafe {
        ffi::vector_clear(
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_CONTACTS),
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_obj_ray_collision(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(start, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(end, dst, 12);
                })),
                this.add(AS_COLLISIONS_AS_COL),
            );
        }
    }
}

// ASCollisions::GetObjRayCollision
pub(crate) unsafe extern "C" fn as_collisions_get_obj_ray_collision(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    col: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        let bullet_world: Ptr = *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_BULLET_WORLD))
        .cast::<Ptr>();
        let cb_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_result_callback_info
        )));
        let cb = cb_storage.create(|dst| {
            ffi::init_simple_ray_result_callback_info(dst);
        });
        ffi::bullet_world_check_ray_collision_info(bullet_world, pos, pos2, cb, true);
        ffi::sphere_collision_set_from_callback_5(col, cb);
    }
}

// ASCollisions::ASGetObjectsInSphere
pub(crate) unsafe extern "C" fn as_collisions_as_get_objects_in_sphere(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        ffi::vector_clear(
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_CONTACTS),
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_collisions_get_objects_in_sphere(
                this,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                radius,
                this.add(AS_COLLISIONS_AS_COL),
            );
        }
    }
}

// ASCollisions::GetObjectsInSphere
pub(crate) unsafe extern "C" fn as_collisions_get_objects_in_sphere(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    radius: f32,
    col: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        ffi::bullet_world_get_sphere_collisions(
            *((*this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            pos,
            radius,
            cb,
        );
        let scb_storage = std::pin::pin!(Storage::<72>::new(Some(
            ffi::drop_simple_ray_result_callback_info
        )));
        let _scb = scb_storage.create(|dst| {
            ffi::init_simple_ray_result_callback_info(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_aligned_object_array_size(cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO))
            {
                {}
                i = i.wrapping_add(1i32);
            }
        }
        ffi::sphere_collision_set_from_callback_2(col, cb);
    }
}

// ASCollisions::ASGetSweptSphereCollisionCharacters
pub(crate) unsafe extern "C" fn as_collisions_as_get_swept_sphere_collision_characters(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
    radius: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        ffi::scene_graph_get_swept_sphere_collision_characters(
            *this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>(),
            pos,
            pos2,
            radius,
            this.add(AS_COLLISIONS_AS_COL),
        )
    }
}

// ASCollisions::ASCheckRayCollisionCharacters
pub(crate) unsafe extern "C" fn as_collisions_as_check_ray_collision_characters(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut pos2: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let pos2 = (&raw mut pos2).cast::<u8>();
    unsafe {
        ffi::vector_clear(
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_CONTACTS),
        );
        view::Components::<3>::load(pos2).store(
            this.add(AS_COLLISIONS_AS_COL)
                .add(SPHERE_COLLISION_POSITION),
        );
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let normal = normal_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut bone: i32 = 1i32.wrapping_neg();
        let hit: i32 = ffi::scene_graph_check_ray_collision_characters(
            *this.add(AS_COLLISIONS_SCENEGRAPH).cast::<Ptr>(),
            pos,
            pos2,
            point,
            normal,
            (&raw mut bone).cast::<u8>(),
        );
        if hit != 1i32.wrapping_neg() {
            view::Components::<3>::load(point).store(
                this.add(AS_COLLISIONS_AS_COL)
                    .add(SPHERE_COLLISION_POSITION),
            );
            CONTACTS.resize(
                this.add(AS_COLLISIONS_AS_COL)
                    .add(SPHERE_COLLISION_CONTACTS),
                1i32 as u64,
            );
            view::Components::<3>::load(point).store(
                (view::elements::<44>(
                    this.add(AS_COLLISIONS_AS_COL)
                        .add(SPHERE_COLLISION_CONTACTS),
                )
                .back())
                .add(COLLISION_POINT_POSITION),
            );
            view::Components::<3>::load(normal).store(
                (view::elements::<44>(
                    this.add(AS_COLLISIONS_AS_COL)
                        .add(SPHERE_COLLISION_CONTACTS),
                )
                .back())
                .add(COLLISION_POINT_NORMAL),
            );
            *((view::elements::<44>(
                this.add(AS_COLLISIONS_AS_COL)
                    .add(SPHERE_COLLISION_CONTACTS),
            )
            .back())
            .add(COLLISION_POINT_ID))
            .cast::<i32>() = hit;
            *((view::elements::<44>(
                this.add(AS_COLLISIONS_AS_COL)
                    .add(SPHERE_COLLISION_CONTACTS),
            )
            .back())
            .add(COLLISION_POINT_TRI))
            .cast::<i32>() = bone;
        } else {
            CONTACTS.resize(
                this.add(AS_COLLISIONS_AS_COL)
                    .add(SPHERE_COLLISION_CONTACTS),
                0i32 as u64,
            );
        }
    }
}

// aschar selects one of the distinct plant IDs with a seeded draw. The
// query world's broadphase can visit them in a different order after a
// checkpoint, even if all hit positions and the random draw agree.
// This ordering is specific to foliage. Slide planes retain solver order.
fn order_foliage(hits: &mut [CollisionPoint]) {
    hits.sort_by_key(|hit| (hit.object, hit.position.map(f32::to_bits)));
}

#[test]
fn foliage_contact_order_survives_a_different_tree_walk() {
    let point = |object, x| CollisionPoint {
        object,
        position: [x, 0., 0.],
        ..Default::default()
    };
    let mut a = [point(321, 1.), point(214, 2.), point(321, 3.)];
    let mut b = [a[2], a[0], a[1]];
    order_foliage(&mut a);
    order_foliage(&mut b);
    assert_eq!(a, b);
    assert_eq!(a.map(|p| p.object), [214, 321, 321]);
}

#[test]
fn script_contact_read_preserves_fields_and_rejects_stale_indices() {
    let expected = CollisionPoint {
        position: [1., -3., 4.],
        normal: [1., 0., 0.],
        custom_normal: [0., 1., 0.],
        object: 67,
        triangle: 130,
    };
    let mut records = [CollisionPoint::default(), expected];
    let mut result = [0usize; 7];
    unsafe {
        let object = result.as_mut_ptr().cast::<u8>();
        let list = object
            .add(SPHERE_COLLISION_CONTACTS)
            .cast::<*mut CollisionPoint>();
        list.write(records.as_mut_ptr());
        list.add(1).write(records.as_mut_ptr().add(2));
        list.add(2).write(list.add(1).read());
        assert_eq!(num_contacts(object), 2);
        assert_eq!(get_contact(object, 1), expected);
        for i in [-1, 2, i32::MAX] {
            let none = get_contact(object, i);
            assert_eq!((none.object, none.triangle), (-1, -1));
        }
        list.add(1).write(list.read());
        assert_eq!(num_contacts(object), 0);
        assert_eq!(get_contact(object, 0).object, -1);
    }
}

#[unsafe(export_name = "_ZN12ASCollisionsD1Ev")]
pub(crate) unsafe extern "C" fn release(this: Ptr) {
    unsafe { view::owners::free(this.add(AS_COLLISIONS_AS_COL + SPHERE_COLLISION_CONTACTS)) }
}
