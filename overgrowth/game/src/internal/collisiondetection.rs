//! Internal/collisiondetection from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: collisiondetection.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This file handles collision detection functions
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

use crate::{
    NULL, Ptr,
    view::{self, Components},
};
use lichenthrope_physics::physics::collision;

// vec3 and the original float[3] arguments are both three consecutive
// lanes. Copy inputs before writing any outputs: the API permits a hit
// point to share storage with an endpoint.
unsafe fn v(p: Ptr) -> [f32; 3] {
    unsafe { p.cast::<[f32; 3]>().read_unaligned() }
}

unsafe fn triangle(p: Ptr) -> [[f32; 3]; 3] {
    unsafe { p.cast::<[Ptr; 3]>().read_unaligned().map(|point| v(point)) }
}

const COLLISION_HIT: usize = 0;
const COLLISION_HIT_WHAT: usize = 8;
const COLLISION_HIT_HOW: usize = 16;
const COLLISION_HIT_NORMAL: usize = 20;
const COLLISION_HIT_WHERE: usize = 32;

// DistancePointLine
#[cfg_attr(lich_reference, unsafe(export_name = "_Z17DistancePointLineRK4vec3S1_S1_PfPS_"))]
pub(crate) unsafe extern "C" fn distance_point_line(
    point: Ptr,
    start: Ptr,
    end: Ptr,
    distance: Ptr,
    intersection: Ptr,
) -> bool {
    unsafe {
        let mut hit = [0.; 3];
        let mut dist = 0.;
        let inside =
            collision::lich_distance_point_line(&v(point), &v(start), &v(end), &mut dist, &mut hit);
        intersection.cast::<[f32; 3]>().write_unaligned(hit);
        distance.cast::<f32>().write_unaligned(dist);
        inside != 0
    }
}

// sphere_line_intersection
#[cfg_attr(lich_reference, unsafe(export_name = "_Z24sphere_line_intersectionRK4vec3S1_S1_RKfPS_"))]
pub(crate) unsafe extern "C" fn sphere_line_intersection(
    a: Ptr,
    b: Ptr,
    center: Ptr,
    radius: Ptr,
    out_value: Ptr,
) -> bool {
    unsafe {
        let mut point = [0.; 3];
        let hit = collision::lich_sphere_line(
            &v(a),
            &v(b),
            &v(center),
            radius.cast::<f32>().read_unaligned(),
            (!out_value.is_null()).then_some(&mut point),
        ) != 0;
        if hit && !out_value.is_null() {
            out_value.cast::<[f32; 3]>().write_unaligned(point);
        }
        hit
    }
}

// inTriangle
#[cfg_attr(lich_reference, unsafe(export_name = "_Z10inTriangleRK4vec3S1_S1_S1_S1_"))]
pub(crate) unsafe extern "C" fn in_triangle(p: Ptr, n: Ptr, a: Ptr, b: Ptr, c: Ptr) -> bool {
    unsafe { collision::lich_in_triangle(&v(p), &v(n), &v(a), &v(b), &v(c)) != 0 }
}

// vec3 returns in the two floating-point registers of the SysV ABI.
#[cfg_attr(lich_reference, unsafe(export_name = "_Z11barycentricRK4vec3S1_S1_S1_S1_"))]
pub(crate) unsafe extern "C" fn barycentric(
    p: Ptr,
    n: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
) -> Components<3> {
    let mut result = [0.; 3];
    unsafe {
        collision::lich_barycentric(&v(p), &v(n), &v(a), &v(b), &v(c), &mut result);
    }
    Components(result)
}

unsafe fn facet(
    start: Ptr,
    end: Ptr,
    [a, b, c]: [Ptr; 3],
    out_value: Ptr,
    normal: Ptr,
    cull: bool,
) -> i32 {
    unsafe {
        let mut hit = [0.; 3];
        let n = (!normal.is_null()).then(|| v(normal));
        let status = collision::lich_line_facet(
            &v(start),
            &v(end),
            &v(a),
            &v(b),
            &v(c),
            n.as_ref(),
            cull,
            &mut hit,
        );
        // Status 0 can still have a plane intersection outside the triangle.
        if status >= 0 {
            out_value.cast::<[f32; 3]>().write_unaligned(hit);
        }
        i32::from(status == 1)
    }
}

// LineFacet
#[cfg_attr(lich_reference, unsafe(export_name = "_Z9LineFacetRK4vec3S1_S1_S1_S1_PS_S1_"))]
pub(crate) unsafe extern "C" fn line_facet(
    s: Ptr,
    e: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    p: Ptr,
    n: Ptr,
) -> i32 {
    unsafe { facet(s, e, [a, b, c], p, n, false) }
}

// LineFacetNoBackface
#[cfg_attr(lich_reference, unsafe(export_name = "_Z19LineFacetNoBackfaceRK4vec3S1_S1_S1_S1_PS_S1_"))]
pub(crate) unsafe extern "C" fn line_facet_no_backface(
    s: Ptr,
    e: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    p: Ptr,
    n: Ptr,
) -> i32 {
    unsafe { facet(s, e, [a, b, c], p, n, true) }
}

// LineFacet
#[cfg_attr(lich_reference, unsafe(export_name = "_Z9LineFacetRK4vec3S1_S1_S1_S1_PS_"))]
pub(crate) unsafe extern "C" fn line_facet_2(
    s: Ptr,
    e: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    p: Ptr,
) -> i32 {
    unsafe { facet(s, e, [a, b, c], p, NULL, false) }
}

// lineBox
#[cfg_attr(lich_reference, unsafe(export_name = "_Z7lineBoxRK4vec3S1_S1_S1_Pf"))]
pub(crate) unsafe extern "C" fn line_box(
    start: Ptr,
    end: Ptr,
    low: Ptr,
    high: Ptr,
    time: Ptr,
) -> bool {
    unsafe {
        let mut t = 0.;
        let hit = collision::lich_line_box(&v(start), &v(end), &v(low), &v(high), &mut t) != 0;
        if hit && !time.is_null() {
            time.cast::<f32>().write_unaligned(t);
        }
        hit
    }
}

// planeBoxOverlap
#[cfg_attr(lich_reference, unsafe(export_name = "_Z15planeBoxOverlapPffS_"))]
pub(crate) unsafe extern "C" fn plane_box_overlap(normal: Ptr, d: f32, half: Ptr) -> i32 {
    unsafe { collision::lich_plane_box(&v(normal), d, &v(half)) }
}

// triBoxOverlap
#[cfg_attr(lich_reference, unsafe(export_name = "_Z13triBoxOverlapRK4vec3S1_S1_S1_S1_"))]
pub(crate) unsafe extern "C" fn tri_box_overlap(
    low: Ptr,
    high: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
) -> bool {
    unsafe { collision::lich_tri_box(&v(low), &v(high), &v(a), &v(b), &v(c)) != 0 }
}

// coplanar_tri_tri_OG
#[cfg_attr(lich_reference, unsafe(export_name = "_Z19coplanar_tri_tri_OGPfS_S_S_S_S_S_"))]
pub(crate) unsafe extern "C" fn coplanar_tri_tri_og(
    n: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    e: Ptr,
    f: Ptr,
) -> i32 {
    unsafe { collision::lich_coplanar_triangles(&v(n), &v(a), &v(b), &v(c), &v(d), &v(e), &v(f)) }
}

// tri_tri_intersect
#[cfg_attr(lich_reference, unsafe(export_name = "_Z17tri_tri_intersectPfS_S_S_S_S_"))]
pub(crate) unsafe extern "C" fn tri_tri_intersect(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    e: Ptr,
    f: Ptr,
) -> i32 {
    unsafe { collision::lich_triangles(&v(a), &v(b), &v(c), &v(d), &v(e), &v(f), false) }
}

// NoDivTriTriIsect
#[cfg_attr(lich_reference, unsafe(export_name = "_Z16NoDivTriTriIsectPfS_S_S_S_S_"))]
pub(crate) unsafe extern "C" fn no_div_tri_tri_isect(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    e: Ptr,
    f: Ptr,
) -> i32 {
    unsafe { collision::lich_triangles(&v(a), &v(b), &v(c), &v(d), &v(e), &v(f), true) }
}

// tri_tri_intersect_with_isectline
#[cfg_attr(lich_reference, unsafe(export_name = "_Z32tri_tri_intersect_with_isectlinePfS_S_S_S_S_PiS_S_"))]
pub(crate) unsafe extern "C" fn tri_tri_intersect_with_isectline(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    e: Ptr,
    f: Ptr,
    coplanar: Ptr,
    start: Ptr,
    end: Ptr,
) -> i32 {
    unsafe {
        let mut first = [0.; 3];
        let mut last = [0.; 3];
        let mut flag = -1;
        let hit = collision::lich_triangle_segment(
            &v(a),
            &v(b),
            &v(c),
            &v(d),
            &v(e),
            &v(f),
            &mut flag,
            &mut first,
            &mut last,
        );
        if flag >= 0 {
            coplanar.cast::<i32>().write_unaligned(flag);
        }
        if hit != 0 && flag == 0 {
            start.cast::<[f32; 3]>().write_unaligned(first);
            end.cast::<[f32; 3]>().write_unaligned(last);
        }
        hit
    }
}

// PointInTriangle
#[cfg_attr(lich_reference, unsafe(export_name = "_Z15PointInTriangleR4vec3PPS_"))]
pub(crate) unsafe extern "C" fn point_in_triangle(point: Ptr, tri: Ptr) -> bool {
    unsafe {
        let [a, b, c] = triangle(tri);
        collision::lich_point_in_triangle_xz(&v(point), &a, &b, &c) != 0
    }
}

// LineIntersection2D
#[cfg_attr(lich_reference, unsafe(export_name = "_Z18LineIntersection2DRK4vec3S1_S1_S1_"))]
pub(crate) unsafe extern "C" fn line_intersection2_d(a: Ptr, b: Ptr, c: Ptr, d: Ptr) -> bool {
    unsafe { collision::lich_lines_xz(&v(a), &v(b), &v(c), &v(d)) != 0 }
}

// LineSquareIntersection2D
#[cfg_attr(lich_reference, unsafe(export_name = "_Z24LineSquareIntersection2DR4vec3S0_S0_S0_"))]
pub(crate) unsafe extern "C" fn line_square_intersection2_d(
    low: Ptr,
    high: Ptr,
    start: Ptr,
    end: Ptr,
) -> bool {
    unsafe { collision::lich_line_square_xz(&v(low), &v(high), &v(start), &v(end)) != 0 }
}

// TriangleSquareIntersection2D
#[cfg_attr(lich_reference, unsafe(export_name = "_Z28TriangleSquareIntersection2DR4vec3S0_PPS_"))]
pub(crate) unsafe extern "C" fn triangle_square_intersection2_d(
    low: Ptr,
    high: Ptr,
    tri: Ptr,
) -> bool {
    unsafe {
        let [a, b, c] = triangle(tri);
        collision::lich_triangle_square_xz(&v(low), &v(high), &a, &b, &c) != 0
    }
}

// Collision::Collision
#[cfg_attr(lich_reference, unsafe(export_name = "_ZN9CollisionC1Ev"))]
pub(crate) unsafe extern "C" fn initialize_collision_collision(this: Ptr) {
    unsafe {
        *this.add(COLLISION_HIT).cast::<bool>() = false;
        *this.add(COLLISION_HIT_WHAT).cast::<Ptr>() = NULL;
        *this.add(COLLISION_HIT_HOW).cast::<i32>() = 1i32.wrapping_neg();
        (view::Components::<3>::splat(0.0)).store(this.add(COLLISION_HIT_NORMAL));
        (view::Components::<3>::splat(0.0)).store(this.add(COLLISION_HIT_WHERE));
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "_ZN9CollisionC2Ev"))]
pub(crate) unsafe extern "C" fn base_initialize_collision_collision(this: Ptr) {
    unsafe { initialize_collision_collision(this) }
}
