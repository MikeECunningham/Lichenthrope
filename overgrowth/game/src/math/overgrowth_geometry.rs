//! Math/overgrowth_geometry from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: overgrowth_geometry.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Simple geometry primitives and calculations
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
#[path = "bindings/overgrowth_geometry.rs"]
mod ffi;
use crate::{Ptr, Storage, view};

const VEC3_ENTRIES: usize = 0;
const BOX_CENTER: usize = 0;
const BOX_DIMS: usize = 12;
const FATAL: u32 = 32u32;

// FaceAxis
pub(crate) unsafe fn face_axis(index: i32, axis: i32) -> crate::view::Components<3> {
    unsafe {
        if !((index >= 0i32) && (index < 6i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"geometry_queries.cpp", 47)
                    .bytes(b"Failed assert \x22index >= 0 && index < Box::NUM_FACES\x22")
                    .newline();
            }
        }
        let out_value_storage = std::pin::pin!(Storage::<12>::new(None));
        let out_value = out_value_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_geometry_axis(index, axis, &mut *out_value.add(VEC3_ENTRIES).cast());
        crate::view::Components::<3>::load(out_value)
    }
}

// Box::GetPlaneNormal
pub(crate) unsafe extern "C" fn box_get_plane_normal(index: i32) -> crate::view::Components<3> {
    unsafe { ffi::face_axis(index, 0i32) }
}

// Box::GetPlaneTangent
pub(crate) unsafe extern "C" fn box_get_plane_tangent(index: i32) -> crate::view::Components<3> {
    unsafe { ffi::face_axis(index, 1i32) }
}

// Box::GetPlaneBitangent
pub(crate) unsafe extern "C" fn box_get_plane_bitangent(index: i32) -> crate::view::Components<3> {
    unsafe { ffi::face_axis(index, 2i32) }
}

// Box::GetPlanePoint
pub(crate) unsafe extern "C" fn box_get_plane_point(
    this: Ptr,
    index: i32,
) -> crate::view::Components<3> {
    unsafe {
        if !((index >= 0i32) && (index < 6i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"geometry_queries.cpp", 56)
                    .bytes(b"Failed assert \x22index >= 0 && index < NUM_FACES\x22")
                    .newline();
            }
        }
        let out_value_storage = std::pin::pin!(Storage::<12>::new(None));
        let out_value = out_value_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_geometry_point(
            &*this.add(BOX_CENTER).add(VEC3_ENTRIES).cast(),
            &*this.add(BOX_DIMS).add(VEC3_ENTRIES).cast(),
            index,
            true,
            &mut *out_value.add(VEC3_ENTRIES).cast(),
        );
        crate::view::Components::<3>::load(out_value)
    }
}

// Box::GetPoint
pub(crate) unsafe extern "C" fn box_get_point(this: Ptr, index: i32) -> crate::view::Components<3> {
    unsafe {
        if !((index >= 0i32) && (index < 8i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"geometry_queries.cpp", 62)
                    .bytes(b"Failed assert \x22index >= 0 && index < NUM_POINTS\x22")
                    .newline();
            }
        }
        let out_value_storage = std::pin::pin!(Storage::<12>::new(None));
        let out_value = out_value_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_geometry_point(
            &*this.add(BOX_CENTER).add(VEC3_ENTRIES).cast(),
            &*this.add(BOX_DIMS).add(VEC3_ENTRIES).cast(),
            index,
            false,
            &mut *out_value.add(VEC3_ENTRIES).cast(),
        );
        crate::view::Components::<3>::load(out_value)
    }
}

// Box::lineCheck
pub(crate) unsafe extern "C" fn box_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let n_storage = std::pin::pin!(Storage::<12>::new(None));
        let n = n_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let hit: i32 = ffi::lich_geometry_box_line(
            &*this.add(BOX_CENTER).add(VEC3_ENTRIES).cast(),
            &*this.add(BOX_DIMS).add(VEC3_ENTRIES).cast(),
            &*start.add(VEC3_ENTRIES).cast(),
            &*end.add(VEC3_ENTRIES).cast(),
            &mut *p.add(VEC3_ENTRIES).cast(),
            &mut *n.add(VEC3_ENTRIES).cast(),
        );
        if hit == 1i32 {
            if !point.is_null() {
                view::Components::<3>::load(p).store(point);
            }
            if !normal.is_null() {
                view::Components::<3>::load(n).store(normal);
            }
        }
        hit
    }
}

// Box::GetNearestPointIndex
pub(crate) unsafe extern "C" fn box_get_nearest_point_index(
    this: Ptr,
    point: Ptr,
    dist: Ptr,
) -> i32 {
    unsafe {
        let mut d: f32 = 0.0f32;
        let index: i32 = ffi::lich_geometry_nearest(
            &*this.add(BOX_CENTER).add(VEC3_ENTRIES).cast(),
            &*this.add(BOX_DIMS).add(VEC3_ENTRIES).cast(),
            &*point.add(VEC3_ENTRIES).cast(),
            &mut d,
        );
        *dist.cast::<f32>() = d;
        index
    }
}

// Box::GetHitFaceIndex
pub(crate) unsafe extern "C" fn box_get_hit_face_index(_this: Ptr, normal: Ptr, _n: Ptr) -> i32 {
    unsafe { ffi::lich_geometry_hit_face(&*normal.add(VEC3_ENTRIES).cast()) }
}

// Box::IsInFace
pub(crate) unsafe extern "C" fn box_is_in_face(
    this: Ptr,
    point: Ptr,
    face: i32,
    shrink: f32,
) -> bool {
    unsafe {
        if !((face >= 0i32) && (face < 6i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"geometry_queries.cpp", 86)
                    .bytes(b"Failed assert \x22face >= 0 && face < NUM_FACES\x22")
                    .newline();
            }
        }
        ffi::lich_geometry_in_face(
            &*this.add(BOX_CENTER).add(VEC3_ENTRIES).cast(),
            &*this.add(BOX_DIMS).add(VEC3_ENTRIES).cast(),
            &*point.add(VEC3_ENTRIES).cast(),
            face,
            shrink,
        ) != 0i32
    }
}

// Box::operator==

// RayPlaneIntersection
pub(crate) unsafe extern "C" fn ray_plane_intersection(
    start: Ptr,
    dir: Ptr,
    point: Ptr,
    normal: Ptr,
) -> f32 {
    unsafe {
        ffi::lich_geometry_ray_plane(
            &*start.add(VEC3_ENTRIES).cast(),
            &*dir.add(VEC3_ENTRIES).cast(),
            &*point.add(VEC3_ENTRIES).cast(),
            &*normal.add(VEC3_ENTRIES).cast(),
        )
    }
}

// RayLineClosestPoint
pub(crate) unsafe extern "C" fn ray_line_closest_point(
    mut start: crate::view::Components<3>,
    mut dir: crate::view::Components<3>,
    mut point: crate::view::Components<3>,
    mut normal: crate::view::Components<3>,
    closest: Ptr,
) -> bool {
    let start = (&raw mut start).cast::<u8>();
    let dir = (&raw mut dir).cast::<u8>();
    let point = (&raw mut point).cast::<u8>();
    let normal = (&raw mut normal).cast::<u8>();
    unsafe {
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if !(ffi::lich_geometry_ray_line(
            &*start.add(VEC3_ENTRIES).cast(),
            &*dir.add(VEC3_ENTRIES).cast(),
            &*point.add(VEC3_ENTRIES).cast(),
            &*normal.add(VEC3_ENTRIES).cast(),
            if !closest.is_null() {
                Some(&mut *p.add(VEC3_ENTRIES).cast())
            } else {
                None
            },
        ) != 0i32)
        {
            return false;
        }
        if !closest.is_null() {
            view::Components::<3>::load(p).store(closest);
        }
        true
    }
}

// GetAngleBetween
pub(crate) unsafe extern "C" fn get_angle_between(a: Ptr, b: Ptr) -> f32 {
    unsafe { ffi::lich_geometry_angle(&*a.add(VEC3_ENTRIES).cast(), &*b.add(VEC3_ENTRIES).cast()) }
}
