//! Graphics/csg from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: csg.cpp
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
#[path = "bindings/csg.rs"]
mod ffi;
/// One temporary triangle mesh per operand. The GImpact shape is released
/// by the boolean operation before these storage records are destroyed.
unsafe fn init_shapes(base: Ptr) {
    unsafe {
        for index in 0..2 {
            let dst = base.add(index * 496);
            dst.write_bytes(0, 496);
            crate::physics::bulletobject::initialize_shape_disposal_data_shape_disposal_data(
                dst.add(TRI_INTERSECTION_SHAPE_SDD),
            );
            ffi::init_collision_body(dst.add(TRI_INTERSECTION_SHAPE_COL_OBJ));
        }
    }
}
unsafe fn drop_shape(shape: Ptr) {
    unsafe {
        crate::physics::body::destroy(shape.add(TRI_INTERSECTION_SHAPE_COL_OBJ));
        for at in [
            TRI_INTERSECTION_SHAPE_FACES,
            TRI_INTERSECTION_SHAPE_VERTICES_FLOAT,
        ] {
            view::records::WORD.free(shape.add(at));
        }
        view::records::WIDE.free(shape.add(TRI_INTERSECTION_SHAPE_VERTICES));
        crate::physics::bulletobject::destroy_shape_disposal_data_shape_disposal_data(
            shape.add(TRI_INTERSECTION_SHAPE_SDD),
        );
    }
}
use crate::{Ptr, Storage, array_element, copy_bytes, view, zero_bytes};

const TRIANGLE_EDGE_POINTS: usize = 0;
const TRI_NEIGHBOR_INFO_TRI_NEIGHBORS: usize = 0;
const TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS: usize = 24;
const TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX: usize = 48;
const TRIANGLE_EDGE_TRI: usize = 8;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 4;
const VEC3D_ENTRIES: usize = 0;
const TRI_INTERSECT_INFO_TRIS: usize = 0;
const TRI_INTERSECT_VALID: usize = 64;
const TRI_INTERSECT_EDGE_ID: usize = 0;
const TRI_INTERSECT_TRUE_INTERSECT: usize = 16;
const VEC2D_ENTRIES: usize = 0;
const TRIANGLE_POINT_FLAT_COORD: usize = 0;
const VERT_SORTER_COORD: usize = 0;
const VERT_SORTER_OLD_ID: usize = 24;
const VERT_SORTER_MERGE_TARGET: usize = 28;
const MODEL_VERTICES: usize = 8;
const TRI_INTERSECTION_SHAPE_VERTICES: usize = 40;
const TRI_INTERSECTION_SHAPE_FACES: usize = 88;
const MODEL_FACES: usize = 200;
const TRI_INTERSECTION_SHAPE_VERTICES_FLOAT: usize = 64;
const TRI_INTERSECTION_SHAPE_SDD: usize = 0;
const TRI_INTERSECTION_SHAPE_GIMPACT_SHAPE: usize = 112;
const TRI_INTERSECTION_SHAPE_COL_OBJ: usize = 120;
const LABELED_EDGE_POINTS: usize = 0;
const TRI_INTERSECT_OUTPUT_FACES_TO_REMOVE: usize = 0;
const TRIANGLE_POINT_BARY: usize = 64;
const TRIANGLE_POINT_COORD: usize = 16;
const TRIANGLE_POINT_ID: usize = 88;
const TRIANGLE_POINT_ON_EDGE: usize = 92;
const TRIANGLE_POINT_SIDE: usize = 96;
const TRI_INTERSECT_INFO_TRI_INTERSECT: usize = 8;
const LABELED_EDGE_SIDE: usize = 12;
const LABELED_EDGE_NORM: usize = 16;
const PAIR_SECOND_2: usize = 8;
const PAIR_FIRST_2: usize = 0;
const TRI_INTERSECT_OUTPUT_NEW_BARY: usize = 8;
const TRI_INTERSECT_OUTPUT_NEW_VERTICES: usize = 16;
const TRI_INTERSECT_OUTPUT_NEW_VERT_TRI_POINTS: usize = 24;
const LABELED_EDGE_TRI: usize = 44;
const LABELED_EDGE_ID: usize = 40;
const TRI_INTERSECT_OUTPUT_NEW_FACES: usize = 32;
const TRI_INTERSECT_OUTPUT_NEW_TRIANGLE_SIDES: usize = 40;
const MERGE_DIST_POINT: usize = 8;
const MERGE_DIST_DIST: usize = 0;
const CSG_MODEL_INFO_FACES: usize = 0;
const CSG_RESULT_INDICES: usize = 0;
const CSG_MODEL_INFO_VERTS: usize = 24;
const CSG_RESULT_VERTS: usize = 72;
const CSG_MODEL_INFO_TEX_COORDS: usize = 48;
const CSG_MODEL_INFO_TEX_COORDS2: usize = 72;
const CSG_RESULT_BARY: usize = 48;
const CSG_RESULT_VERT_ID: usize = 24;
const MODEL_TEX_COORDS: usize = 128;
const MODEL_TEX_COORDS2: usize = 152;
const MODEL_NORMALS: usize = 32;
const MODEL_TANGENTS: usize = 56;
const MODEL_BITANGENTS: usize = 80;
const MODEL_FACE_NORMALS: usize = 104;
const MESH_COLLISION_CALLBACK_TRI_PAIRS: usize = 24;
const CSG_RESULT_COMBINED_RESULT: usize = 0;
const MAT4_ENTRIES: usize = 0;
const PERSISTENT: u32 = 3u32;
const DD_XRAY: u32 = 1u32;
const UNKNOWN: u32 = 3u32;
const EDGE: u32 = 1u32;
const OUTSIDE: u32 = 0u32;
const INSIDE: u32 = 2u32;
const ERROR: u32 = 16u32;

// Test::operator<

// Test::operator<

// Test::operator!=

// (anonymous namespace)::orient2d_double
pub(crate) unsafe extern "C" fn anonymous_namespace_orient2d_double(a: Ptr, b: Ptr, c: Ptr) -> f64 {
    unsafe {
        ((*b.cast::<f64>() - *a.cast::<f64>())
            * (*c.wrapping_add(8).cast::<f64>() - *a.wrapping_add(8).cast::<f64>()))
            - ((*b.wrapping_add(8).cast::<f64>() - *a.wrapping_add(8).cast::<f64>())
                * (*c.cast::<f64>() - *a.cast::<f64>()))
    }
}

// (anonymous namespace)::NeighborSort
pub(crate) unsafe extern "C" fn anonymous_namespace_neighbor_sort(a: Ptr, b: Ptr) -> bool {
    unsafe {
        let points_storage = std::pin::pin!(Storage::<16>::new(None));
        let points = points_storage.zeroed();
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    *(array_element::<4>(points, i as isize)).cast::<i32>() =
                        *(array_element::<4>(a.add(TRIANGLE_EDGE_POINTS), i as isize))
                            .cast::<i32>();
                    *(array_element::<4>(points.wrapping_add(8), i as isize)).cast::<i32>() =
                        *(array_element::<4>(b.add(TRIANGLE_EDGE_POINTS), i as isize))
                            .cast::<i32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let range1: Ptr = points;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((2i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let point: Ptr = begin1;
                    {
                        if *point.cast::<i32>() > *point.wrapping_add(4).cast::<i32>() {
                            ffi::std_swap(point, point.wrapping_add(4));
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        if *points.cast::<i32>() == *points.wrapping_add(8).cast::<i32>() {
            *points.wrapping_add(4).cast::<i32>()
                < *points.wrapping_add(8).wrapping_add(4).cast::<i32>()
        } else {
            *points.cast::<i32>() < *points.wrapping_add(8).cast::<i32>()
        }
    }
}

// (anonymous namespace)::GetTriNeighbors
pub(crate) unsafe extern "C" fn anonymous_namespace_get_tri_neighbors(
    faces: Ptr,
    verts: Ptr,
    info: Ptr,
    display: bool,
) {
    unsafe {
        ffi::vector_clear(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS));
        ffi::vector_clear_2(info.add(TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS));
        ffi::vector_clear_2(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX));
        let edges_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let edges = edges_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_reserve(edges, view::elements::<4>(faces).len());
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<4>(faces).len() as i32;
            while i < len {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < 3i32 {
                            {
                                let edge_storage = std::pin::pin!(Storage::<12>::new(None));
                                let edge = edge_storage.create(|dst| {
                                    zero_bytes(dst, 12);
                                });
                                *edge.add(TRIANGLE_EDGE_POINTS).cast::<i32>() =
                                    *(view::elements::<4>(faces).get(i.wrapping_add(j) as u64))
                                        .cast::<i32>();
                                *edge.add(TRIANGLE_EDGE_POINTS).wrapping_add(4).cast::<i32>() =
                                    *(view::elements::<4>(faces).get(
                                        i.wrapping_add(j.wrapping_add(1i32).wrapping_rem(3i32))
                                            as u64,
                                    ))
                                    .cast::<i32>();
                                *edge.add(TRIANGLE_EDGE_TRI).cast::<i32>() = i.wrapping_div(3i32);
                                ffi::vector_push_back(edges, edge);
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(3i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(edges).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(edges).last);
                }),
                crate::graphics::csg::anonymous_namespace_neighbor_sort as *const () as Ptr,
            );
        }
        let edge_twin_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let edge_twin = {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            edge_twin_storage.create(|dst| {
                ffi::init_vector_2(
                    dst,
                    view::elements::<12>(edges).len(),
                    tmp_3.put(1i32.wrapping_neg()),
                );
            })
        };
        {
            let mut i_2: i32 = 1i32;
            let len_2: i32 = view::elements::<12>(edges).len() as i32;
            while i_2 < len_2 {
                {
                    if (*((view::elements::<12>(edges).get(i_2 as u64)).add(TRIANGLE_EDGE_POINTS))
                        .cast::<i32>()
                        == *(((view::elements::<12>(edges).get(i_2.wrapping_sub(1i32) as u64))
                            .add(TRIANGLE_EDGE_POINTS))
                        .wrapping_add(4))
                        .cast::<i32>())
                        && (*(((view::elements::<12>(edges).get(i_2 as u64))
                            .add(TRIANGLE_EDGE_POINTS))
                        .wrapping_add(4))
                        .cast::<i32>()
                            == *((view::elements::<12>(edges).get(i_2.wrapping_sub(1i32) as u64))
                                .add(TRIANGLE_EDGE_POINTS))
                            .cast::<i32>())
                    {
                        *(view::elements::<4>(edge_twin).get(i_2 as u64)).cast::<i32>() =
                            i_2.wrapping_sub(1i32);
                        *(view::elements::<4>(edge_twin).get(i_2.wrapping_sub(1i32) as u64))
                            .cast::<i32>() = i_2;
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let mut i_3: i32 = 0i32;
            let len_3: i32 = view::elements::<4>(edge_twin).len() as i32;
            while i_3 < len_3 {
                {
                    if (*(view::elements::<4>(edge_twin).get(i_3 as u64)).cast::<i32>()
                        != 1i32.wrapping_neg())
                        && (*(view::elements::<4>(edge_twin).get(
                            *(view::elements::<4>(edge_twin).get(i_3 as u64)).cast::<i32>() as u64,
                        ))
                        .cast::<i32>()
                            == i_3)
                    {
                        let neighbor_storage = std::pin::pin!(Storage::<8>::new(None));
                        let neighbor = neighbor_storage.create(|dst| {
                            ffi::init_pair(dst);
                        });
                        *neighbor.add(PAIR_FIRST).cast::<i32>() =
                            *((view::elements::<12>(edges).get(i_3 as u64)).add(TRIANGLE_EDGE_TRI))
                                .cast::<i32>();
                        *neighbor.add(PAIR_SECOND).cast::<i32>() = *((view::elements::<12>(edges)
                            .get(
                                *(view::elements::<4>(edge_twin).get(i_3 as u64)).cast::<i32>()
                                    as u64,
                            ))
                        .add(TRIANGLE_EDGE_TRI))
                        .cast::<i32>();
                        ffi::vector_push_back_2(
                            info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS),
                            neighbor,
                        );
                    } else {
                        if display {
                            let points_storage = std::pin::pin!(Storage::<24>::new(None));
                            let points =
                                points_storage.create(|dst| crate::math::values::clear::<6>(dst));
                            let edge_2: Ptr = view::elements::<12>(edges).get(i_3 as u64);
                            {
                                let mut j_2: i32 = 0i32;
                                while j_2 < 2i32 {
                                    {
                                        let vert_index: i32 = (*(array_element::<4>(
                                            edge_2.add(TRIANGLE_EDGE_POINTS),
                                            j_2 as isize,
                                        ))
                                        .cast::<i32>())
                                        .wrapping_mul(3i32);
                                        {
                                            let mut i_4: i32 = 0i32;
                                            while i_4 < 3i32 {
                                                {
                                                    *((array_element::<12>(points, j_2 as isize)).wrapping_offset((i_4 as isize).wrapping_mul(4))).cast::<f32>() = *(view::elements::<8>(verts).get(vert_index.wrapping_add(i_4) as u64)).cast::<f64>() as f32;
                                                }
                                                i_4 = i_4.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                    j_2 = j_2.wrapping_add(1i32);
                                }
                            }
                            {
                                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::debug_draw_add_line(
                                    ffi::debug_draw_instance(),
                                    points,
                                    points.wrapping_add(12),
                                    tmp_4.create(|dst| {
                                        (view::Components::<4>::splat(1.0f32)).store(dst);
                                    }),
                                    PERSISTENT,
                                    tmp_5.put(DD_XRAY),
                                );
                            }
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_2(
                tmp_6.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS)).first,
                    );
                }),
                tmp_7.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS)).last,
                    );
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize(
                info.add(TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS),
                (view::elements::<4>(faces).len()).wrapping_div(3i32 as u64),
                tmp_8.put(0i32),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize(
                info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX),
                (view::elements::<4>(faces).len()).wrapping_div(3i32 as u64),
                tmp_9.put(1i32.wrapping_neg()),
            );
        }
        {
            let mut i_5: i32 = 0i32;
            let len_4: i32 =
                view::elements::<8>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS)).len() as i32;
            while i_5 < len_4 {
                {
                    let tri: i32 =
                        *((view::elements::<8>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS))
                            .get(i_5 as u64))
                        .add(PAIR_FIRST))
                        .cast::<i32>();
                    if *(view::elements::<4>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX))
                        .get(tri as u64))
                    .cast::<i32>()
                        == 1i32.wrapping_neg()
                    {
                        *(view::elements::<4>(info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX))
                            .get(tri as u64))
                        .cast::<i32>() = i_5;
                    }
                    {
                        let place =
                            view::elements::<4>(info.add(TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS))
                                .get(tri as u64);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                }
                i_5 = i_5.wrapping_add(1i32);
            }
        }
    }
}

// (anonymous namespace)::vec3d::vec3d
pub(crate) unsafe extern "C" fn initialize_vec3d_vec3d(this: Ptr, val: f64) {
    unsafe {
        {
            let range2: Ptr = this.add(VEC3D_ENTRIES);
            let mut begin2: Ptr = range2;
            let end2: Ptr = range2.wrapping_offset((3i64 as isize) * 8);
            while begin2 != end2 {
                {
                    let entry: Ptr = begin2;
                    {
                        *entry.cast::<f64>() = val;
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// (anonymous namespace)::vec3d::vec3d
#[unsafe(export_name = "lich_graphics_csg_rust_initialize_vec3d_vec3d_2")]
pub(crate) unsafe extern "C" fn initialize_vec3d_vec3d_2(this: Ptr) {
    unsafe {
        {
            let range2: Ptr = this.add(VEC3D_ENTRIES);
            let mut begin2: Ptr = range2;
            let end2: Ptr = range2.wrapping_offset((3i64 as isize) * 8);
            while begin2 != end2 {
                {
                    let entry: Ptr = begin2;
                    {
                        *entry.cast::<f64>() = 0.0f64;
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// (anonymous namespace)::vec3d::operator[]
pub(crate) unsafe extern "C" fn vec3d_at(this: Ptr, which: i32) -> Ptr {
    unsafe { array_element::<8>(this.add(VEC3D_ENTRIES), which as isize) }
}

// (anonymous namespace)::vec3d::operator[]
pub(crate) unsafe extern "C" fn vec3d_at_2(this: Ptr, which: i32) -> Ptr {
    unsafe { array_element::<8>(this.add(VEC3D_ENTRIES), which as isize) }
}

// (anonymous namespace)::TriIntersectInfoSortFirstTri
pub(crate) unsafe extern "C" fn anonymous_namespace_tri_intersect_info_sort_first_tri(
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        *a.add(TRI_INTERSECT_INFO_TRIS).cast::<i32>()
            < *b.add(TRI_INTERSECT_INFO_TRIS).cast::<i32>()
    }
}

// (anonymous namespace)::TriIntersectInfoSortSecondTri
pub(crate) unsafe extern "C" fn anonymous_namespace_tri_intersect_info_sort_second_tri(
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe {
        *a.add(TRI_INTERSECT_INFO_TRIS).wrapping_add(4).cast::<i32>()
            < *b.add(TRI_INTERSECT_INFO_TRIS).wrapping_add(4).cast::<i32>()
    }
}

// (anonymous namespace)::operator-
pub(crate) unsafe extern "C" fn anonymous_namespace_sub(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vec3d(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    *ffi::vec3d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec3d_at(a, i).cast::<f64>() - *ffi::vec3d_at(b, i).cast::<f64>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 24);
        output
    }
}

// (anonymous namespace)::operator+
pub(crate) unsafe extern "C" fn anonymous_namespace_add(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vec3d(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    *ffi::vec3d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec3d_at(a, i).cast::<f64>() + *ffi::vec3d_at(b, i).cast::<f64>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 24);
        output
    }
}

// (anonymous namespace)::operator*
pub(crate) unsafe extern "C" fn anonymous_namespace_star(output: Ptr, a: Ptr, b: f64) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vec3d(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    *ffi::vec3d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec3d_at(a, i).cast::<f64>() * b;
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 24);
        output
    }
}

// (anonymous namespace)::cross
pub(crate) unsafe extern "C" fn anonymous_namespace_cross(
    output: Ptr,
    vec_a: Ptr,
    vec_b: Ptr,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vec3d(dst);
        });
        *ffi::vec3d_at_2(result_2, 0i32).cast::<f64>() =
            (*ffi::vec3d_at(vec_a, 1i32).cast::<f64>() * *ffi::vec3d_at(vec_b, 2i32).cast::<f64>())
                - (*ffi::vec3d_at(vec_a, 2i32).cast::<f64>()
                    * *ffi::vec3d_at(vec_b, 1i32).cast::<f64>());
        *ffi::vec3d_at_2(result_2, 1i32).cast::<f64>() =
            (*ffi::vec3d_at(vec_a, 2i32).cast::<f64>() * *ffi::vec3d_at(vec_b, 0i32).cast::<f64>())
                - (*ffi::vec3d_at(vec_a, 0i32).cast::<f64>()
                    * *ffi::vec3d_at(vec_b, 2i32).cast::<f64>());
        *ffi::vec3d_at_2(result_2, 2i32).cast::<f64>() =
            (*ffi::vec3d_at(vec_a, 0i32).cast::<f64>() * *ffi::vec3d_at(vec_b, 1i32).cast::<f64>())
                - (*ffi::vec3d_at(vec_a, 1i32).cast::<f64>()
                    * *ffi::vec3d_at(vec_b, 0i32).cast::<f64>());
        copy_bytes(result_2, output, 24);
        output
    }
}

// (anonymous namespace)::length_squared
pub(crate) unsafe extern "C" fn anonymous_namespace_length_squared(vec: Ptr) -> f64 {
    unsafe {
        ((*ffi::vec3d_at(vec, 0i32).cast::<f64>() * *ffi::vec3d_at(vec, 0i32).cast::<f64>())
            + (*ffi::vec3d_at(vec, 1i32).cast::<f64>() * *ffi::vec3d_at(vec, 1i32).cast::<f64>()))
            + (*ffi::vec3d_at(vec, 2i32).cast::<f64>() * *ffi::vec3d_at(vec, 2i32).cast::<f64>())
    }
}

// (anonymous namespace)::normalize
pub(crate) unsafe extern "C" fn anonymous_namespace_normalize(output: Ptr, vec: Ptr) -> Ptr {
    unsafe {
        let length_squared_val: f64 = ffi::anonymous_namespace_length_squared(vec);
        if length_squared_val == 0.0f64 {
            ffi::init_vec3d_2(output, 0.0f64);
            return output;
        }
        ffi::anonymous_namespace_star(output, vec, 1.0f64 / f64::sqrt(length_squared_val));
        output
    }
}

// (anonymous namespace)::dot
pub(crate) unsafe extern "C" fn anonymous_namespace_dot(vec_a: Ptr, vec_b: Ptr) -> f64 {
    unsafe {
        ((*ffi::vec3d_at(vec_a, 0i32).cast::<f64>() * *ffi::vec3d_at(vec_b, 0i32).cast::<f64>())
            + (*ffi::vec3d_at(vec_a, 1i32).cast::<f64>()
                * *ffi::vec3d_at(vec_b, 1i32).cast::<f64>()))
            + (*ffi::vec3d_at(vec_a, 2i32).cast::<f64>()
                * *ffi::vec3d_at(vec_b, 2i32).cast::<f64>())
    }
}

// (anonymous namespace)::GetTriIntersection
pub(crate) unsafe extern "C" fn anonymous_namespace_get_tri_intersection(
    tri: Ptr,
    tri_intersect: Ptr,
) {
    unsafe {
        let tri_intersect_t_storage = std::pin::pin!(Storage::<32>::new(None));
        let tri_intersect_t = tri_intersect_t_storage.zeroed();
        let tri_intersect_outlier_storage = std::pin::pin!(Storage::<8>::new(None));
        let tri_intersect_outlier = tri_intersect_outlier_storage.zeroed();
        // Get normal for each triangle
        let norm_storage = std::pin::pin!(Storage::<48>::new(None));
        let norm = norm_storage.create(|dst| ffi::init_array_vec3d(dst));
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<24>::new(None));
                        ffi::vec3d_assign(
                            array_element::<24>(norm, i as isize),
                            tmp_4.create(|dst| {
                                ffi::anonymous_namespace_normalize(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::anonymous_namespace_cross(
                                            dst,
                                            tmp.create(|dst| {
                                                ffi::anonymous_namespace_sub(
                                                    dst,
                                                    (array_element::<72>(tri, i as isize))
                                                        .wrapping_add(24),
                                                    array_element::<72>(tri, i as isize),
                                                );
                                            }),
                                            tmp_2.create(|dst| {
                                                ffi::anonymous_namespace_sub(
                                                    dst,
                                                    (array_element::<72>(tri, i as isize))
                                                        .wrapping_add(48),
                                                    array_element::<72>(tri, i as isize),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Find position of each triangle along its normal
        let plane_d_storage = std::pin::pin!(Storage::<16>::new(None));
        let plane_d = plane_d_storage.zeroed();
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 2i32 {
                {
                    *(array_element::<8>(plane_d, i_2 as isize)).cast::<f64>() =
                        ffi::anonymous_namespace_dot(
                            array_element::<72>(tri, i_2 as isize),
                            array_element::<24>(norm, i_2 as isize),
                        );
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Get position of each triangle vertex relative to the plane of the other triangle
        let other_plane_d_storage = std::pin::pin!(Storage::<48>::new(None));
        let other_plane_d = other_plane_d_storage.zeroed();
        {
            let mut i_3: i32 = 0i32;
            while i_3 < 2i32 {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < 3i32 {
                            {
                                *(array_element::<8>(
                                    array_element::<24>(other_plane_d, i_3 as isize),
                                    j as isize,
                                ))
                                .cast::<f64>() = ffi::anonymous_namespace_dot(
                                    array_element::<24>(
                                        array_element::<72>(tri, i_3 as isize),
                                        j as isize,
                                    ),
                                    array_element::<24>(norm, 1i32.wrapping_sub(i_3) as isize),
                                ) - *(array_element::<8>(
                                    plane_d,
                                    1i32.wrapping_sub(i_3) as isize,
                                ))
                                .cast::<f64>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        // Get intersection points of each triangle with the other triangle's plane
        {
            let mut i_4: i32 = 0i32;
            while i_4 < 2i32 {
                {
                    // Get number of vertices on each side of other triangle's plane
                    let mut num_pos: i32 = 0i32;
                    let mut num_neg: i32 = 0i32;
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 3i32 {
                            {
                                if *(array_element::<8>(
                                    array_element::<24>(other_plane_d, i_4 as isize),
                                    j_2 as isize,
                                ))
                                .cast::<f64>()
                                    > 0.0f64
                                {
                                    num_pos = num_pos.wrapping_add(1i32);
                                } else {
                                    num_neg = num_neg.wrapping_add(1i32);
                                }
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    if (num_pos == 3i32) || (num_neg == 3i32) {
                        // All vertices of triangle are on the same side of the other triangle
                        // No intersection!
                        *tri_intersect.add(TRI_INTERSECT_VALID).cast::<bool>() = false;
                        return;
                    }
                    // Get the vertex that is on the opposite side of the plane from the other vertices
                    let mut outlier: i32 = 1i32.wrapping_neg();
                    *(array_element::<4>(tri_intersect_outlier, i_4 as isize)).cast::<i32>() =
                        1i32.wrapping_neg();
                    if num_pos == 1i32 {
                        {
                            let mut j_3: i32 = 0i32;
                            while j_3 < 3i32 {
                                {
                                    if *(array_element::<8>(
                                        array_element::<24>(other_plane_d, i_4 as isize),
                                        j_3 as isize,
                                    ))
                                    .cast::<f64>()
                                        > 0.0f64
                                    {
                                        outlier = j_3;
                                    }
                                }
                                j_3 = j_3.wrapping_add(1i32);
                            }
                        }
                    } else {
                        {
                            let mut j_4: i32 = 0i32;
                            while j_4 < 3i32 {
                                {
                                    if *(array_element::<8>(
                                        array_element::<24>(other_plane_d, i_4 as isize),
                                        j_4 as isize,
                                    ))
                                    .cast::<f64>()
                                        <= 0.0f64
                                    {
                                        outlier = j_4;
                                    }
                                }
                                j_4 = j_4.wrapping_add(1i32);
                            }
                        }
                    }
                    // Get intersection points
                    let t_storage = std::pin::pin!(Storage::<16>::new(None));
                    let t = t_storage.zeroed();
                    *t.cast::<f64>() = *(array_element::<8>(
                        array_element::<24>(other_plane_d, i_4 as isize),
                        outlier as isize,
                    ))
                    .cast::<f64>()
                        / (*(array_element::<8>(
                            array_element::<24>(other_plane_d, i_4 as isize),
                            outlier as isize,
                        ))
                        .cast::<f64>()
                            - *(array_element::<8>(
                                array_element::<24>(other_plane_d, i_4 as isize),
                                outlier.wrapping_add(1i32).wrapping_rem(3i32) as isize,
                            ))
                            .cast::<f64>());
                    *t.wrapping_add(8).cast::<f64>() = *(array_element::<8>(
                        array_element::<24>(other_plane_d, i_4 as isize),
                        outlier as isize,
                    ))
                    .cast::<f64>()
                        / (*(array_element::<8>(
                            array_element::<24>(other_plane_d, i_4 as isize),
                            outlier as isize,
                        ))
                        .cast::<f64>()
                            - *(array_element::<8>(
                                array_element::<24>(other_plane_d, i_4 as isize),
                                outlier.wrapping_add(2i32).wrapping_rem(3i32) as isize,
                            ))
                            .cast::<f64>());
                    *(array_element::<4>(tri_intersect_outlier, i_4 as isize)).cast::<i32>() =
                        outlier;
                    *(array_element::<16>(tri_intersect_t, i_4 as isize)).cast::<f64>() =
                        *t.cast::<f64>();
                    *((array_element::<16>(tri_intersect_t, i_4 as isize)).wrapping_add(8))
                        .cast::<f64>() = *t.wrapping_add(8).cast::<f64>();
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        let intersect_storage = std::pin::pin!(Storage::<96>::new(None));
        let intersect = intersect_storage.create(|dst| ffi::init_array_vec3d_2(dst));
        {
            let mut i_5: i32 = 0i32;
            while i_5 < 2i32 {
                {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<24>::new(None));
                        ffi::vec3d_assign(
                            array_element::<48>(intersect, i_5 as isize),
                            tmp_7.create(|dst| {
                                ffi::mix(
                                    dst,
                                    tmp_5.create(|dst| {
                                        copy_bytes(
                                            array_element::<24>(
                                                array_element::<72>(tri, i_5 as isize),
                                                *(array_element::<4>(
                                                    tri_intersect_outlier,
                                                    i_5 as isize,
                                                ))
                                                .cast::<i32>()
                                                    as isize,
                                            ),
                                            dst,
                                            24,
                                        );
                                    }),
                                    tmp_6.create(|dst| {
                                        copy_bytes(
                                            array_element::<24>(
                                                array_element::<72>(tri, i_5 as isize),
                                                ((*(array_element::<4>(
                                                    tri_intersect_outlier,
                                                    i_5 as isize,
                                                ))
                                                .cast::<i32>())
                                                .wrapping_add(1i32))
                                                .wrapping_rem(3i32)
                                                    as isize,
                                            ),
                                            dst,
                                            24,
                                        );
                                    }),
                                    *(array_element::<16>(tri_intersect_t, i_5 as isize))
                                        .cast::<f64>(),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_8 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<24>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<24>::new(None));
                        ffi::vec3d_assign(
                            (array_element::<48>(intersect, i_5 as isize)).wrapping_add(24),
                            tmp_10.create(|dst| {
                                ffi::mix(
                                    dst,
                                    tmp_8.create(|dst| {
                                        copy_bytes(
                                            array_element::<24>(
                                                array_element::<72>(tri, i_5 as isize),
                                                *(array_element::<4>(
                                                    tri_intersect_outlier,
                                                    i_5 as isize,
                                                ))
                                                .cast::<i32>()
                                                    as isize,
                                            ),
                                            dst,
                                            24,
                                        );
                                    }),
                                    tmp_9.create(|dst| {
                                        copy_bytes(
                                            array_element::<24>(
                                                array_element::<72>(tri, i_5 as isize),
                                                ((*(array_element::<4>(
                                                    tri_intersect_outlier,
                                                    i_5 as isize,
                                                ))
                                                .cast::<i32>())
                                                .wrapping_add(2i32))
                                                .wrapping_rem(3i32)
                                                    as isize,
                                            ),
                                            dst,
                                            24,
                                        );
                                    }),
                                    *((array_element::<16>(tri_intersect_t, i_5 as isize))
                                        .wrapping_add(8))
                                    .cast::<f64>(),
                                );
                            }),
                        );
                    }
                }
                i_5 = i_5.wrapping_add(1i32);
            }
        }
        // Find the intersection of the two segments
        let intersect_dir_storage = std::pin::pin!(Storage::<24>::new(None));
        let intersect_dir = {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(None));
            intersect_dir_storage.create(|dst| {
                ffi::anonymous_namespace_normalize(
                    dst,
                    tmp_11.create(|dst| {
                        ffi::anonymous_namespace_sub(dst, intersect.wrapping_add(24), intersect);
                    }),
                );
            })
        };
        let t_edge_storage = std::pin::pin!(Storage::<16>::new(None));
        let t_edge = t_edge_storage.zeroed();
        let t_2_storage = std::pin::pin!(Storage::<32>::new(None));
        let t_2 = t_2_storage.zeroed();
        {
            let mut i_6: i32 = 0i32;
            while i_6 < 2i32 {
                {
                    {
                        let mut j_5: i32 = 0i32;
                        while j_5 < 2i32 {
                            {
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<24>::new(None));
                                    *(array_element::<8>(
                                        array_element::<16>(t_2, i_6 as isize),
                                        j_5 as isize,
                                    ))
                                    .cast::<f64>() = ffi::anonymous_namespace_dot(
                                        tmp_12.create(|dst| {
                                            ffi::anonymous_namespace_sub(
                                                dst,
                                                array_element::<24>(
                                                    array_element::<48>(intersect, i_6 as isize),
                                                    j_5 as isize,
                                                ),
                                                intersect,
                                            );
                                        }),
                                        intersect_dir,
                                    );
                                }
                                *(array_element::<4>(
                                    array_element::<8>(t_edge, i_6 as isize),
                                    j_5 as isize,
                                ))
                                .cast::<i32>() = j_5;
                            }
                            j_5 = j_5.wrapping_add(1i32);
                        }
                    }
                    if *(array_element::<16>(t_2, i_6 as isize)).cast::<f64>()
                        > *((array_element::<16>(t_2, i_6 as isize)).wrapping_add(8)).cast::<f64>()
                    {
                        ffi::std_swap_2(
                            array_element::<16>(t_2, i_6 as isize),
                            (array_element::<16>(t_2, i_6 as isize)).wrapping_add(8),
                        );
                        ffi::std_swap(
                            array_element::<8>(t_edge, i_6 as isize),
                            (array_element::<8>(t_edge, i_6 as isize)).wrapping_add(4),
                        );
                    }
                }
                i_6 = i_6.wrapping_add(1i32);
            }
        }
        if (*t_2.wrapping_add(8).cast::<f64>() < *t_2.wrapping_add(16).cast::<f64>())
            || (*t_2.wrapping_add(16).wrapping_add(8).cast::<f64>() < *t_2.cast::<f64>())
        {
            // The intersection segments do not overlap
            // Therefore the triangles do not actually intersect
            *tri_intersect.add(TRI_INTERSECT_VALID).cast::<bool>() = false;
            return;
        }
        let intersect_bounds_storage = std::pin::pin!(Storage::<16>::new(None));
        let intersect_bounds = intersect_bounds_storage.zeroed();
        if *t_2.cast::<f64>() > *t_2.wrapping_add(16).cast::<f64>() {
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .add(PAIR_FIRST)
                .cast::<i32>() = 0i32;
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .add(PAIR_SECOND)
                .cast::<i32>() = *t_edge.cast::<i32>();
            *intersect_bounds.cast::<f64>() = *t_2.cast::<f64>();
        } else {
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .add(PAIR_FIRST)
                .cast::<i32>() = 1i32;
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .add(PAIR_SECOND)
                .cast::<i32>() = *t_edge.wrapping_add(8).cast::<i32>();
            *intersect_bounds.cast::<f64>() = *t_2.wrapping_add(16).cast::<f64>();
        }
        if *t_2.wrapping_add(8).cast::<f64>() < *t_2.wrapping_add(16).wrapping_add(8).cast::<f64>()
        {
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .wrapping_add(8)
                .add(PAIR_FIRST)
                .cast::<i32>() = 0i32;
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .wrapping_add(8)
                .add(PAIR_SECOND)
                .cast::<i32>() = *t_edge.wrapping_add(4).cast::<i32>();
            *intersect_bounds.wrapping_add(8).cast::<f64>() = *t_2.wrapping_add(8).cast::<f64>();
        } else {
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .wrapping_add(8)
                .add(PAIR_FIRST)
                .cast::<i32>() = 1i32;
            *tri_intersect
                .add(TRI_INTERSECT_EDGE_ID)
                .wrapping_add(8)
                .add(PAIR_SECOND)
                .cast::<i32>() = *t_edge.wrapping_add(8).wrapping_add(4).cast::<i32>();
            *intersect_bounds.wrapping_add(8).cast::<f64>() =
                *t_2.wrapping_add(16).wrapping_add(8).cast::<f64>();
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<24>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<24>::new(None));
            ffi::vec3d_assign(
                tri_intersect.add(TRI_INTERSECT_TRUE_INTERSECT),
                tmp_14.create(|dst| {
                    ffi::anonymous_namespace_add(
                        dst,
                        tmp_13.create(|dst| {
                            ffi::anonymous_namespace_star(
                                dst,
                                intersect_dir,
                                (*intersect_bounds.cast::<f64>() as f32) as f64,
                            );
                        }),
                        intersect,
                    );
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<24>::new(None));
            ffi::vec3d_assign(
                tri_intersect
                    .add(TRI_INTERSECT_TRUE_INTERSECT)
                    .wrapping_add(24),
                tmp_16.create(|dst| {
                    ffi::anonymous_namespace_add(
                        dst,
                        tmp_15.create(|dst| {
                            ffi::anonymous_namespace_star(
                                dst,
                                intersect_dir,
                                (*intersect_bounds.wrapping_add(8).cast::<f64>() as f32) as f64,
                            );
                        }),
                        intersect,
                    );
                }),
            );
        }
        *tri_intersect.add(TRI_INTERSECT_VALID).cast::<bool>() = true;
    }
}

mod triangulation;

// These cuts use unconstrained Delaunay. The original "zQ" call ignored
// the supplied segments. Its caller tests edges against the cut separately.
pub(crate) unsafe fn anonymous_namespace_triangulate_wrapper(
    points_in: Ptr,
    _edges: Ptr,
    faces_out: Ptr,
) {
    unsafe {
        let input = view::elements::<4>(points_in);
        let n = input.len() as usize / 2;
        let faces = if (3..=u32::MAX as usize).contains(&n) {
            // The source vector stores adjacent xy pairs of binary32 values.
            triangulation::faces(std::slice::from_raw_parts(
                input.first.cast::<[f32; 2]>(),
                n,
            ))
        } else {
            Vec::new()
        };
        ffi::vector_resize_2(faces_out, (faces.len() * 3) as u64);
        let output = view::elements::<4>(faces_out);
        for (index, [a, b, c]) in faces.into_iter().enumerate() {
            // The editor consumes clockwise triangles.
            output
                .get((index * 3) as u64)
                .cast::<[u32; 3]>()
                .write([c as u32, b as u32, a as u32]);
        }
    }
}

// (anonymous namespace)::vec2d::operator[]
pub(crate) unsafe extern "C" fn vec2d_at(this: Ptr, which: i32) -> Ptr {
    unsafe { array_element::<8>(this.add(VEC2D_ENTRIES), which as isize) }
}

// (anonymous namespace)::vec2d::operator[]
pub(crate) unsafe extern "C" fn vec2d_at_2(this: Ptr, which: i32) -> Ptr {
    unsafe { array_element::<8>(this.add(VEC2D_ENTRIES), which as isize) }
}

// (anonymous namespace)::operator-
pub(crate) unsafe extern "C" fn anonymous_namespace_sub_2(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            zero_bytes(dst, 16);
        });
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    *ffi::vec2d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec2d_at(a, i).cast::<f64>() - *ffi::vec2d_at(b, i).cast::<f64>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 16);
        output
    }
}

// (anonymous namespace)::operator+
pub(crate) unsafe extern "C" fn anonymous_namespace_add_2(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            zero_bytes(dst, 16);
        });
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    *ffi::vec2d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec2d_at(a, i).cast::<f64>() + *ffi::vec2d_at(b, i).cast::<f64>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 16);
        output
    }
}

// (anonymous namespace)::operator*
pub(crate) unsafe extern "C" fn anonymous_namespace_star_2(output: Ptr, a: Ptr, b: f64) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            zero_bytes(dst, 16);
        });
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    *ffi::vec2d_at_2(result_2, i).cast::<f64>() =
                        *ffi::vec2d_at(a, i).cast::<f64>() * b;
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(result_2, output, 16);
        output
    }
}

// (anonymous namespace)::length_squared
pub(crate) unsafe extern "C" fn anonymous_namespace_length_squared_2(a: Ptr) -> f64 {
    unsafe {
        (*ffi::vec2d_at(a, 0i32).cast::<f64>() * *ffi::vec2d_at(a, 0i32).cast::<f64>())
            + (*ffi::vec2d_at(a, 1i32).cast::<f64>() * *ffi::vec2d_at(a, 1i32).cast::<f64>())
    }
}

// (anonymous namespace)::distance_squared
pub(crate) unsafe extern "C" fn anonymous_namespace_distance_squared(a: Ptr, b: Ptr) -> f64 {
    unsafe {
        let diff_storage = std::pin::pin!(Storage::<16>::new(None));
        let diff = diff_storage.create(|dst| {
            ffi::anonymous_namespace_sub_2(dst, b, a);
        });
        ffi::anonymous_namespace_length_squared_2(diff)
    }
}

// (anonymous namespace)::operator<
pub(crate) unsafe extern "C" fn anonymous_namespace_less(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *(ffi::vec2d_at(a.add(TRIANGLE_POINT_FLAT_COORD), 0i32)).cast::<f64>()
            == *(ffi::vec2d_at(b.add(TRIANGLE_POINT_FLAT_COORD), 0i32)).cast::<f64>()
        {
            *(ffi::vec2d_at(a.add(TRIANGLE_POINT_FLAT_COORD), 1i32)).cast::<f64>()
                < *(ffi::vec2d_at(b.add(TRIANGLE_POINT_FLAT_COORD), 1i32)).cast::<f64>()
        } else {
            *(ffi::vec2d_at(a.add(TRIANGLE_POINT_FLAT_COORD), 0i32)).cast::<f64>()
                < *(ffi::vec2d_at(b.add(TRIANGLE_POINT_FLAT_COORD), 0i32)).cast::<f64>()
        }
    }
}

// (anonymous namespace)::VertSortByCoord
pub(crate) unsafe extern "C" fn anonymous_namespace_vert_sort_by_coord(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *a.add(VERT_SORTER_COORD).cast::<f64>() == *b.add(VERT_SORTER_COORD).cast::<f64>() {
            if *a.add(VERT_SORTER_COORD).wrapping_add(8).cast::<f64>()
                == *b.add(VERT_SORTER_COORD).wrapping_add(8).cast::<f64>()
            {
                return *a.add(VERT_SORTER_COORD).wrapping_add(16).cast::<f64>()
                    < *b.add(VERT_SORTER_COORD).wrapping_add(16).cast::<f64>();
            }
            return *a.add(VERT_SORTER_COORD).wrapping_add(8).cast::<f64>()
                < *b.add(VERT_SORTER_COORD).wrapping_add(8).cast::<f64>();
        }
        *a.add(VERT_SORTER_COORD).cast::<f64>() < *b.add(VERT_SORTER_COORD).cast::<f64>()
    }
}

// (anonymous namespace)::VertSortById
pub(crate) unsafe extern "C" fn anonymous_namespace_vert_sort_by_id(a: Ptr, b: Ptr) -> bool {
    unsafe { *a.add(VERT_SORTER_OLD_ID).cast::<i32>() < *b.add(VERT_SORTER_OLD_ID).cast::<i32>() }
}

// (anonymous namespace)::vec3d_equal
pub(crate) unsafe extern "C" fn anonymous_namespace_vec3d_equal(a: Ptr, b: Ptr) -> bool {
    unsafe {
        ((*a.cast::<f64>() == *b.cast::<f64>())
            && (*a.wrapping_add(8).cast::<f64>() == *b.wrapping_add(8).cast::<f64>()))
            && (*a.wrapping_add(16).cast::<f64>() == *b.wrapping_add(16).cast::<f64>())
    }
}

// (anonymous namespace)::MergeDoubleVerts
pub(crate) unsafe extern "C" fn anonymous_namespace_merge_double_verts(
    vertices: Ptr,
    faces: Ptr,
    remove_degenerate_faces: bool,
) {
    unsafe {
        // Merge overlapping vertices
        // -- sort vertices by coordinate
        let vert_sort_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let vert_sort = vert_sort_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        ffi::vector_resize_3(
            vert_sort,
            (view::elements::<8>(vertices).len()).wrapping_div(3i32 as u64),
        );
        {
            let mut i: i32 = 0i32;
            let mut vert: i32 = 0i32;
            let len: i32 = view::elements::<8>(vertices).len() as i32;
            while i < len {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < 3i32 {
                            {
                                *(array_element::<8>(
                                    (view::elements::<32>(vert_sort).get(vert as u64))
                                        .add(VERT_SORTER_COORD),
                                    j as isize,
                                ))
                                .cast::<f64>() = *(view::elements::<8>(vertices)
                                    .get(i.wrapping_add(j) as u64))
                                .cast::<f64>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    *((view::elements::<32>(vert_sort).get(vert as u64)).add(VERT_SORTER_OLD_ID))
                        .cast::<i32>() = vert;
                    *((view::elements::<32>(vert_sort).get(vert as u64))
                        .add(VERT_SORTER_MERGE_TARGET))
                    .cast::<i32>() = vert;
                }
                {
                    {
                        i = i.wrapping_add(3i32);
                        i
                    };
                    {
                        vert = vert.wrapping_add(1i32);
                        vert
                    }
                };
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_3(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(vert_sort).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(vert_sort).last);
                }),
                crate::graphics::csg::anonymous_namespace_vert_sort_by_coord as *const () as Ptr,
            );
        }
        // -- get merge target for each vert
        {
            let mut i_2: i32 = 1i32;
            let len_2: i32 = view::elements::<32>(vert_sort).len() as i32;
            while i_2 < len_2 {
                {
                    if ffi::anonymous_namespace_vec3d_equal(
                        (view::elements::<32>(vert_sort).get(i_2.wrapping_sub(1i32) as u64))
                            .add(VERT_SORTER_COORD),
                        (view::elements::<32>(vert_sort).get(i_2 as u64)).add(VERT_SORTER_COORD),
                    ) {
                        *((view::elements::<32>(vert_sort).get(i_2 as u64))
                            .add(VERT_SORTER_MERGE_TARGET))
                        .cast::<i32>() = *((view::elements::<32>(vert_sort)
                            .get(i_2.wrapping_sub(1i32) as u64))
                        .add(VERT_SORTER_MERGE_TARGET))
                        .cast::<i32>();
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_3(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(vert_sort).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(vert_sort).last);
                }),
                crate::graphics::csg::anonymous_namespace_vert_sort_by_id as *const () as Ptr,
            );
        }
        // -- set faces to use merge targets
        {
            let range1: Ptr = faces;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let face: Ptr = view::cursor(begin1);
                    {
                        *face.cast::<i32>() = *((view::elements::<32>(vert_sort)
                            .get(*face.cast::<i32>() as u64))
                        .add(VERT_SORTER_MERGE_TARGET))
                        .cast::<i32>();
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        if remove_degenerate_faces {
            // -- remove degenerate faces
            {
                let mut i_3: i32 =
                    (view::elements::<4>(faces).len()).wrapping_sub(3i32 as u64) as i32;
                while i_3 >= 0i32 {
                    {
                        let mut degenerate: bool = false;
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 3i32 {
                                {
                                    if *(view::elements::<4>(faces)
                                        .get(i_3.wrapping_add(j_2) as u64))
                                    .cast::<i32>()
                                        == *(view::elements::<4>(faces).get(
                                            i_3.wrapping_add(
                                                j_2.wrapping_add(1i32).wrapping_rem(3i32),
                                            ) as u64,
                                        ))
                                        .cast::<i32>()
                                    {
                                        degenerate = true;
                                    }
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                        if degenerate {
                            {
                                let mut j_3: i32 = 0i32;
                                while j_3 < 3i32 {
                                    {
                                        *(view::elements::<4>(faces)
                                            .get(i_3.wrapping_add(j_3) as u64))
                                        .cast::<i32>() = *(view::elements::<4>(faces).get(
                                            ((view::elements::<4>(faces).len())
                                                .wrapping_sub(3i32 as u64))
                                            .wrapping_add(j_3 as u64),
                                        ))
                                        .cast::<i32>();
                                    }
                                    j_3 = j_3.wrapping_add(1i32);
                                }
                            }
                            ffi::vector_resize_4(
                                faces,
                                (view::elements::<4>(faces).len()).wrapping_sub(3i32 as u64),
                            );
                        }
                    }
                    i_3 = i_3.wrapping_sub(3i32);
                }
            }
        }
    }
}

// (anonymous namespace)::FillTriIntersectionShape
pub(crate) unsafe extern "C" fn anonymous_namespace_fill_tri_intersection_shape(
    model: Ptr,
    transform: Ptr,
    shape: Ptr,
) {
    unsafe {
        // Transform vertices
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<4>(model.add(MODEL_VERTICES)).len() as i32;
            while i < len {
                {
                    let vec_storage = std::pin::pin!(Storage::<24>::new(None));
                    let vec = vec_storage.zeroed();
                    *vec.cast::<f64>() = *(view::elements::<4>(model.add(MODEL_VERTICES))
                        .get(i.wrapping_add(0i32) as u64))
                    .cast::<f32>() as f64;
                    *vec.wrapping_add(8).cast::<f64>() =
                        *(view::elements::<4>(model.add(MODEL_VERTICES))
                            .get(i.wrapping_add(1i32) as u64))
                        .cast::<f32>() as f64;
                    *vec.wrapping_add(16).cast::<f64>() =
                        *(view::elements::<4>(model.add(MODEL_VERTICES))
                            .get(i.wrapping_add(2i32) as u64))
                        .cast::<f32>() as f64;
                    ffi::multiply_mat4_vec3_d(transform, vec);
                    ffi::vector_push_back_3(shape.add(TRI_INTERSECTION_SHAPE_VERTICES), vec);
                    ffi::vector_push_back_3(
                        shape.add(TRI_INTERSECTION_SHAPE_VERTICES),
                        vec.wrapping_add(8),
                    );
                    ffi::vector_push_back_3(
                        shape.add(TRI_INTERSECTION_SHAPE_VERTICES),
                        vec.wrapping_add(16),
                    );
                }
                i = i.wrapping_add(3i32);
            }
        }
        ffi::vector_reserve_2(
            shape.add(TRI_INTERSECTION_SHAPE_FACES),
            view::elements::<4>(model.add(MODEL_FACES)).len(),
        );
        {
            let range1: Ptr = model.add(MODEL_FACES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let face: u32 = *view::cursor(begin1).cast::<u32>();
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_4(
                                shape.add(TRI_INTERSECTION_SHAPE_FACES),
                                tmp.put(face as i32),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        // Create Bullet collision shape
        ffi::vector_reserve_3(
            shape.add(TRI_INTERSECTION_SHAPE_VERTICES_FLOAT),
            view::elements::<8>(shape.add(TRI_INTERSECTION_SHAPE_VERTICES)).len(),
        );
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 =
                view::elements::<8>(shape.add(TRI_INTERSECTION_SHAPE_VERTICES)).len() as i32;
            while i_2 < len_2 {
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back_5(
                            shape.add(TRI_INTERSECTION_SHAPE_VERTICES_FLOAT),
                            tmp_2.put(
                                *(view::elements::<8>(shape.add(TRI_INTERSECTION_SHAPE_VERTICES))
                                    .get(i_2 as u64))
                                .cast::<f64>() as f32,
                            ),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        *shape
            .add(TRI_INTERSECTION_SHAPE_GIMPACT_SHAPE)
            .cast::<Ptr>() = ffi::bullet_world_create_dynamic_mesh_shape(
            shape.add(TRI_INTERSECTION_SHAPE_FACES),
            shape.add(TRI_INTERSECTION_SHAPE_VERTICES_FLOAT),
            shape.add(TRI_INTERSECTION_SHAPE_SDD),
        );
        ffi::bt_collision_object_set_collision_shape(
            shape.add(TRI_INTERSECTION_SHAPE_COL_OBJ),
            *shape
                .add(TRI_INTERSECTION_SHAPE_GIMPACT_SHAPE)
                .cast::<Ptr>(),
        );
    }
}

// (anonymous namespace)::operator<
pub(crate) unsafe extern "C" fn anonymous_namespace_less_2(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *a.add(LABELED_EDGE_POINTS).cast::<i32>() == *b.add(LABELED_EDGE_POINTS).cast::<i32>() {
            *a.add(LABELED_EDGE_POINTS).wrapping_add(4).cast::<i32>()
                < *b.add(LABELED_EDGE_POINTS).wrapping_add(4).cast::<i32>()
        } else {
            *a.add(LABELED_EDGE_POINTS).cast::<i32>() < *b.add(LABELED_EDGE_POINTS).cast::<i32>()
        }
    }
}

// (anonymous namespace)::GetNewTris
pub(crate) unsafe extern "C" fn anonymous_namespace_get_new_tris(
    which: i32,
    tri_intersect_info: Ptr,
    shape: Ptr,
    output_2: Ptr,
) {
    unsafe {
        // sort triangle intersections based on which object we are dealing with
        if which == 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_4(
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<80>(tri_intersect_info).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<80>(tri_intersect_info).last);
                    }),
                    crate::graphics::csg::anonymous_namespace_tri_intersect_info_sort_first_tri
                        as *const () as Ptr,
                );
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_4(
                    tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<80>(tri_intersect_info).first);
                    }),
                    tmp_4.create(|dst| {
                        view::set_pointer(dst, view::elements::<80>(tri_intersect_info).last);
                    }),
                    crate::graphics::csg::anonymous_namespace_tri_intersect_info_sort_second_tri
                        as *const () as Ptr,
                );
            }
        }
        // Handle one triangle at a time
        let mut old_index: i32 = 0i32;
        {
            let mut new_index: i32 = 1i32;
            let len: i32 = view::elements::<80>(tri_intersect_info).len() as i32;
            while new_index <= len {
                {
                    if (new_index == len)
                        || (*(array_element::<4>(
                            (view::elements::<80>(tri_intersect_info).get(new_index as u64))
                                .add(TRI_INTERSECT_INFO_TRIS),
                            which as isize,
                        ))
                        .cast::<i32>()
                            != *(array_element::<4>(
                                (view::elements::<80>(tri_intersect_info).get(old_index as u64))
                                    .add(TRI_INTERSECT_INFO_TRIS),
                                which as isize,
                            ))
                            .cast::<i32>())
                    {
                        let labeled_edges_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                        let labeled_edges = labeled_edges_storage.create(|dst| {
                            ffi::init_vector_6(dst);
                        });
                        // Look at tri_intersect_info old_index - i to get intersecting edges
                        let tri_index: i32 = (*(array_element::<4>(
                            (view::elements::<80>(tri_intersect_info).get(old_index as u64))
                                .add(TRI_INTERSECT_INFO_TRIS),
                            which as isize,
                        ))
                        .cast::<i32>())
                        .wrapping_mul(3i32);
                        ffi::vector_push_back_6(
                            *output_2
                                .add(TRI_INTERSECT_OUTPUT_FACES_TO_REMOVE)
                                .cast::<Ptr>(),
                            array_element::<4>(
                                (view::elements::<80>(tri_intersect_info).get(old_index as u64))
                                    .add(TRI_INTERSECT_INFO_TRIS),
                                which as isize,
                            ),
                        );
                        let tri_vert_storage = std::pin::pin!(Storage::<72>::new(None));
                        let tri_vert = tri_vert_storage.create(|dst| ffi::init_array_vec3d_3(dst));
                        let tri_vert_id_storage = std::pin::pin!(Storage::<12>::new(None));
                        let tri_vert_id = tri_vert_id_storage.zeroed();
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    *(array_element::<4>(tri_vert_id, j as isize)).cast::<i32>() =
                                        *(view::elements::<4>(
                                            (array_element::<496>(
                                                shape,
                                                1i32.wrapping_sub(which) as isize,
                                            ))
                                            .add(TRI_INTERSECTION_SHAPE_FACES),
                                        )
                                        .get(tri_index.wrapping_add(j) as u64))
                                        .cast::<i32>();
                                    let vert_index: i32 =
                                        (*(array_element::<4>(tri_vert_id, j as isize))
                                            .cast::<i32>())
                                        .wrapping_mul(3i32);
                                    {
                                        let mut k: i32 = 0i32;
                                        while k < 3i32 {
                                            {
                                                *(ffi::vec3d_at_2(
                                                    array_element::<24>(tri_vert, j as isize),
                                                    k,
                                                ))
                                                .cast::<f64>() = *(view::elements::<8>(
                                                    (array_element::<496>(
                                                        shape,
                                                        1i32.wrapping_sub(which) as isize,
                                                    ))
                                                    .add(TRI_INTERSECTION_SHAPE_VERTICES),
                                                )
                                                .get(vert_index.wrapping_add(k) as u64))
                                                .cast::<f64>();
                                            }
                                            k = k.wrapping_add(1i32);
                                        }
                                    }
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        // Create orthonormal basis on plane of triangle
                        let norm_storage = std::pin::pin!(Storage::<24>::new(None));
                        let norm = {
                            let tmp_5 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(None));
                            norm_storage.create(|dst| {
                                ffi::anonymous_namespace_normalize(
                                    dst,
                                    tmp_7.create(|dst| {
                                        ffi::anonymous_namespace_cross(
                                            dst,
                                            tmp_5.create(|dst| {
                                                ffi::anonymous_namespace_sub(
                                                    dst,
                                                    tri_vert.wrapping_add(24),
                                                    tri_vert,
                                                );
                                            }),
                                            tmp_6.create(|dst| {
                                                ffi::anonymous_namespace_sub(
                                                    dst,
                                                    tri_vert.wrapping_add(48),
                                                    tri_vert,
                                                );
                                            }),
                                        );
                                    }),
                                );
                            })
                        };
                        let basis_storage = std::pin::pin!(Storage::<48>::new(None));
                        let basis = basis_storage.create(|dst| ffi::init_array_vec3d(dst));
                        {
                            let tmp_8 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<24>::new(None));
                            ffi::vec3d_assign(
                                basis,
                                tmp_9.create(|dst| {
                                    ffi::anonymous_namespace_normalize(
                                        dst,
                                        tmp_8.create(|dst| {
                                            ffi::anonymous_namespace_sub(
                                                dst,
                                                tri_vert.wrapping_add(24),
                                                tri_vert,
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_10 = std::pin::pin!(Storage::<24>::new(None));
                            ffi::vec3d_assign(
                                basis.wrapping_add(24),
                                tmp_10.create(|dst| {
                                    ffi::anonymous_namespace_sub(
                                        dst,
                                        tri_vert.wrapping_add(48),
                                        tri_vert,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_11 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<24>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<24>::new(None));
                            ffi::vec3d_assign(
                                basis.wrapping_add(24),
                                tmp_13.create(|dst| {
                                    ffi::anonymous_namespace_normalize(
                                        dst,
                                        tmp_12.create(|dst| {
                                            ffi::anonymous_namespace_sub(
                                                dst,
                                                basis.wrapping_add(24),
                                                tmp_11.create(|dst| {
                                                    ffi::anonymous_namespace_star(
                                                        dst,
                                                        basis,
                                                        ffi::anonymous_namespace_dot(
                                                            basis,
                                                            basis.wrapping_add(24),
                                                        ),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        // Add initial points to set
                        let triangle_points_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                        let triangle_points = triangle_points_storage.create(|dst| {
                            ffi::init_vector_7(dst);
                        });
                        let on_edge_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let on_edge = on_edge_storage.create(|dst| {
                            ffi::init_vector_8(dst);
                        });
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 3i32 {
                                {
                                    {
                                        let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_4(
                                            on_edge,
                                            tmp_14
                                                .put(view::elements::<104>(triangle_points).len()
                                                    as i32),
                                        );
                                    }
                                    let point_storage = std::pin::pin!(Storage::<104>::new(None));
                                    let point = point_storage.create(|dst| {
                                        ffi::init_triangle_point(dst);
                                    });
                                    {
                                        let tmp_15 = std::pin::pin!(Storage::<24>::new(None));
                                        ffi::vec3d_assign(
                                            point.add(TRIANGLE_POINT_BARY),
                                            tmp_15.create(|dst| {
                                                ffi::init_vec3d_2(dst, 0.0f64);
                                            }),
                                        );
                                    }
                                    *(ffi::vec3d_at_2(point.add(TRIANGLE_POINT_BARY), j_2))
                                        .cast::<f64>() = 1.0f64;
                                    ffi::vec3d_assign_2(
                                        point.add(TRIANGLE_POINT_COORD),
                                        array_element::<24>(tri_vert, j_2 as isize),
                                    );
                                    *(ffi::vec2d_at_2(
                                        point.add(TRIANGLE_POINT_FLAT_COORD),
                                        0i32,
                                    ))
                                    .cast::<f64>() = ffi::anonymous_namespace_dot(
                                        basis,
                                        array_element::<24>(tri_vert, j_2 as isize),
                                    );
                                    *(ffi::vec2d_at_2(
                                        point.add(TRIANGLE_POINT_FLAT_COORD),
                                        1i32,
                                    ))
                                    .cast::<f64>() = ffi::anonymous_namespace_dot(
                                        basis.wrapping_add(24),
                                        array_element::<24>(tri_vert, j_2 as isize),
                                    );
                                    *point.add(TRIANGLE_POINT_ID).cast::<i32>() =
                                        view::elements::<104>(triangle_points).len() as i32;
                                    *(array_element::<1>(
                                        point.add(TRIANGLE_POINT_ON_EDGE),
                                        j_2 as isize,
                                    ))
                                    .cast::<bool>() = true;
                                    *(array_element::<1>(
                                        point.add(TRIANGLE_POINT_ON_EDGE),
                                        j_2.wrapping_add(2i32).wrapping_rem(3i32) as isize,
                                    ))
                                    .cast::<bool>() = true;
                                    *(array_element::<1>(
                                        point.add(TRIANGLE_POINT_ON_EDGE),
                                        j_2.wrapping_add(1i32).wrapping_rem(3i32) as isize,
                                    ))
                                    .cast::<bool>() = false;
                                    *point.add(TRIANGLE_POINT_SIDE).cast::<u32>() = UNKNOWN;
                                    ffi::vector_push_back_7(triangle_points, point);
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                        let edges_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let edges = edges_storage.create(|dst| {
                            ffi::init_vector_8(dst);
                        });
                        // Loop through triangle intersections
                        {
                            let mut j_3: i32 = old_index;
                            while j_3 < new_index {
                                {
                                    let tri_intersect: Ptr =
                                        (view::elements::<80>(tri_intersect_info).get(j_3 as u64))
                                            .add(TRI_INTERSECT_INFO_TRI_INTERSECT);
                                    // Add triangle point for each intersection vertex
                                    {
                                        let mut k_2: i32 = 0i32;
                                        while k_2 < 2i32 {
                                            {
                                                let point_2_storage =
                                                    std::pin::pin!(Storage::<104>::new(None));
                                                let point_2 = point_2_storage.create(|dst| {
                                                    ffi::init_triangle_point(dst);
                                                });
                                                ffi::vec3d_assign_2(
                                                    point_2.add(TRIANGLE_POINT_COORD),
                                                    array_element::<24>(
                                                        tri_intersect
                                                            .add(TRI_INTERSECT_TRUE_INTERSECT),
                                                        k_2 as isize,
                                                    ),
                                                );
                                                *(ffi::vec2d_at_2(
                                                    point_2.add(TRIANGLE_POINT_FLAT_COORD),
                                                    0i32,
                                                ))
                                                .cast::<f64>() = ffi::anonymous_namespace_dot(
                                                    basis,
                                                    array_element::<24>(
                                                        tri_intersect
                                                            .add(TRI_INTERSECT_TRUE_INTERSECT),
                                                        k_2 as isize,
                                                    ),
                                                );
                                                *(ffi::vec2d_at_2(
                                                    point_2.add(TRIANGLE_POINT_FLAT_COORD),
                                                    1i32,
                                                ))
                                                .cast::<f64>() = ffi::anonymous_namespace_dot(
                                                    basis.wrapping_add(24),
                                                    array_element::<24>(
                                                        tri_intersect
                                                            .add(TRI_INTERSECT_TRUE_INTERSECT),
                                                        k_2 as isize,
                                                    ),
                                                );
                                                let vec_a_storage =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let vec_a = vec_a_storage.zeroed();
                                                let vec_b_storage =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let vec_b = vec_b_storage.zeroed();
                                                {
                                                    let mut l: i32 = 0i32;
                                                    while l < 2i32 {
                                                        {
                                                            *(array_element::<8>(
                                                                vec_a, l as isize,
                                                            ))
                                                            .cast::<f64>() = *(ffi::vec2d_at_2(
                                                                (view::elements::<104>(
                                                                    triangle_points,
                                                                )
                                                                .get(1i32 as u64))
                                                                .add(TRIANGLE_POINT_FLAT_COORD),
                                                                l,
                                                            ))
                                                            .cast::<f64>()
                                                                - *(ffi::vec2d_at_2(
                                                                    (view::elements::<104>(
                                                                        triangle_points,
                                                                    )
                                                                    .get(0i32 as u64))
                                                                    .add(TRIANGLE_POINT_FLAT_COORD),
                                                                    l,
                                                                ))
                                                                .cast::<f64>();
                                                            *(array_element::<8>(
                                                                vec_b, l as isize,
                                                            ))
                                                            .cast::<f64>() = *(ffi::vec2d_at_2(
                                                                (view::elements::<104>(
                                                                    triangle_points,
                                                                )
                                                                .get(2i32 as u64))
                                                                .add(TRIANGLE_POINT_FLAT_COORD),
                                                                l,
                                                            ))
                                                            .cast::<f64>()
                                                                - *(ffi::vec2d_at_2(
                                                                    (view::elements::<104>(
                                                                        triangle_points,
                                                                    )
                                                                    .get(0i32 as u64))
                                                                    .add(TRIANGLE_POINT_FLAT_COORD),
                                                                    l,
                                                                ))
                                                                .cast::<f64>();
                                                        }
                                                        l = l.wrapping_add(1i32);
                                                    }
                                                }
                                                let twice_area: f64 = (*vec_a.cast::<f64>()
                                                    * *vec_b.wrapping_add(8).cast::<f64>())
                                                    - (*vec_a.wrapping_add(8).cast::<f64>()
                                                        * *vec_b.cast::<f64>());
                                                *(ffi::vec3d_at_2(
                                                    point_2.add(TRIANGLE_POINT_BARY),
                                                    0i32,
                                                ))
                                                .cast::<f64>() =
                                                    ffi::anonymous_namespace_orient2d_double(
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(1i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(2i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        point_2
                                                            .add(TRIANGLE_POINT_FLAT_COORD)
                                                            .add(VEC2D_ENTRIES),
                                                    );
                                                *(ffi::vec3d_at_2(
                                                    point_2.add(TRIANGLE_POINT_BARY),
                                                    1i32,
                                                ))
                                                .cast::<f64>() =
                                                    ffi::anonymous_namespace_orient2d_double(
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(2i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(0i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        point_2
                                                            .add(TRIANGLE_POINT_FLAT_COORD)
                                                            .add(VEC2D_ENTRIES),
                                                    );
                                                *(ffi::vec3d_at_2(
                                                    point_2.add(TRIANGLE_POINT_BARY),
                                                    2i32,
                                                ))
                                                .cast::<f64>() =
                                                    ffi::anonymous_namespace_orient2d_double(
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(0i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        ((view::elements::<104>(triangle_points)
                                                            .get(1i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD))
                                                        .add(VEC2D_ENTRIES),
                                                        point_2
                                                            .add(TRIANGLE_POINT_FLAT_COORD)
                                                            .add(VEC2D_ENTRIES),
                                                    );
                                                {
                                                    let place = ffi::vec3d_at_2(
                                                        point_2.add(TRIANGLE_POINT_BARY),
                                                        0i32,
                                                    );
                                                    *place.cast::<f64>() =
                                                        *place.cast::<f64>() / twice_area;
                                                };
                                                {
                                                    let place = ffi::vec3d_at_2(
                                                        point_2.add(TRIANGLE_POINT_BARY),
                                                        1i32,
                                                    );
                                                    *place.cast::<f64>() =
                                                        *place.cast::<f64>() / twice_area;
                                                };
                                                {
                                                    let place = ffi::vec3d_at_2(
                                                        point_2.add(TRIANGLE_POINT_BARY),
                                                        2i32,
                                                    );
                                                    *place.cast::<f64>() =
                                                        *place.cast::<f64>() / twice_area;
                                                };
                                                *point_2.add(TRIANGLE_POINT_ID).cast::<i32>() =
                                                    view::elements::<104>(triangle_points).len()
                                                        as i32;
                                                *point_2
                                                    .add(TRIANGLE_POINT_ON_EDGE)
                                                    .cast::<bool>() = false;
                                                *point_2
                                                    .add(TRIANGLE_POINT_ON_EDGE)
                                                    .wrapping_add(1)
                                                    .cast::<bool>() = false;
                                                *point_2
                                                    .add(TRIANGLE_POINT_ON_EDGE)
                                                    .wrapping_add(2)
                                                    .cast::<bool>() = false;
                                                *point_2.add(TRIANGLE_POINT_SIDE).cast::<u32>() =
                                                    EDGE;
                                                if *((array_element::<8>(
                                                    tri_intersect.add(TRI_INTERSECT_EDGE_ID),
                                                    k_2 as isize,
                                                ))
                                                .add(PAIR_FIRST))
                                                .cast::<i32>()
                                                    == which
                                                {
                                                    {
                                                        let tmp_16 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        ffi::vector_push_back_4(
                                                            on_edge,
                                                            tmp_16.put(
                                                                view::elements::<104>(
                                                                    triangle_points,
                                                                )
                                                                .len()
                                                                    as i32,
                                                            ),
                                                        );
                                                    }
                                                }
                                                ffi::vector_push_back_7(triangle_points, point_2);
                                            }
                                            k_2 = k_2.wrapping_add(1i32);
                                        }
                                    }
                                    // Add edge for triangulation
                                    {
                                        let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_4(
                                            edges,
                                            tmp_17.put(
                                                (view::elements::<104>(triangle_points).len())
                                                    .wrapping_sub(2i32 as u64)
                                                    as i32,
                                            ),
                                        );
                                    }
                                    {
                                        let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_4(
                                            edges,
                                            tmp_18.put(
                                                (view::elements::<104>(triangle_points).len())
                                                    .wrapping_sub(1i32 as u64)
                                                    as i32,
                                            ),
                                        );
                                    }
                                    // Add labeled_edge for processing later
                                    let labeled_edge_storage =
                                        std::pin::pin!(Storage::<48>::new(None));
                                    let labeled_edge = labeled_edge_storage.create(|dst| {
                                        ffi::init_labeled_edge(dst);
                                    });
                                    *labeled_edge.add(LABELED_EDGE_POINTS).cast::<i32>() =
                                        (view::elements::<104>(triangle_points).len())
                                            .wrapping_sub(2i32 as u64)
                                            as i32;
                                    *labeled_edge
                                        .add(LABELED_EDGE_POINTS)
                                        .wrapping_add(4)
                                        .cast::<i32>() = (view::elements::<104>(triangle_points)
                                        .len())
                                    .wrapping_sub(1i32 as u64)
                                        as i32;
                                    *labeled_edge
                                        .add(LABELED_EDGE_POINTS)
                                        .wrapping_add(8)
                                        .cast::<i32>() = 1i32.wrapping_neg();
                                    if *labeled_edge.add(LABELED_EDGE_POINTS).cast::<i32>()
                                        > *labeled_edge
                                            .add(LABELED_EDGE_POINTS)
                                            .wrapping_add(4)
                                            .cast::<i32>()
                                    {
                                        ffi::std_swap(
                                            labeled_edge.add(LABELED_EDGE_POINTS),
                                            labeled_edge.add(LABELED_EDGE_POINTS).wrapping_add(4),
                                        );
                                    }
                                    *labeled_edge.add(LABELED_EDGE_SIDE).cast::<u32>() = EDGE;
                                    // Get vertices of intersected triangle
                                    let other_tri_vert_storage =
                                        std::pin::pin!(Storage::<72>::new(None));
                                    let other_tri_vert = other_tri_vert_storage
                                        .create(|dst| ffi::init_array_vec3d_3(dst));
                                    let other_tri_index: i32 = (*(array_element::<4>(
                                        (view::elements::<80>(tri_intersect_info).get(j_3 as u64))
                                            .add(TRI_INTERSECT_INFO_TRIS),
                                        1i32.wrapping_sub(which) as isize,
                                    ))
                                    .cast::<i32>())
                                    .wrapping_mul(3i32);
                                    {
                                        let mut j_4: i32 = 0i32;
                                        while j_4 < 3i32 {
                                            {
                                                let vert_index_2: i32 = (*(view::elements::<4>(
                                                    (array_element::<496>(shape, which as isize))
                                                        .add(TRI_INTERSECTION_SHAPE_FACES),
                                                )
                                                .get(other_tri_index.wrapping_add(j_4) as u64))
                                                .cast::<i32>())
                                                .wrapping_mul(3i32);
                                                {
                                                    let mut k_3: i32 = 0i32;
                                                    while k_3 < 3i32 {
                                                        {
                                                            *(ffi::vec3d_at_2(array_element::<24>(other_tri_vert, j_4 as isize), k_3)).cast::<f64>() = *(view::elements::<8>(
                                                                (array_element::<496>(shape, which as isize)).add(TRI_INTERSECTION_SHAPE_VERTICES)
                                                            ).get(vert_index_2.wrapping_add(k_3) as u64)).cast::<f64>();
                                                        }
                                                        k_3 = k_3.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                            j_4 = j_4.wrapping_add(1i32);
                                        }
                                    }
                                    // Label the edge with the normal of the other triangle
                                    {
                                        let tmp_19 = std::pin::pin!(Storage::<24>::new(None));
                                        let tmp_20 = std::pin::pin!(Storage::<24>::new(None));
                                        let tmp_21 = std::pin::pin!(Storage::<24>::new(None));
                                        let tmp_22 = std::pin::pin!(Storage::<24>::new(None));
                                        ffi::vec3d_assign(
                                            labeled_edge.add(LABELED_EDGE_NORM),
                                            tmp_22.create(|dst| {
                                                ffi::anonymous_namespace_normalize(
                                                    dst,
                                                    tmp_21.create(|dst| {
                                                        ffi::anonymous_namespace_cross(
                                                            dst,
                                                            tmp_19.create(|dst| {
                                                                ffi::anonymous_namespace_sub(
                                                                    dst,
                                                                    other_tri_vert.wrapping_add(24),
                                                                    other_tri_vert,
                                                                );
                                                            }),
                                                            tmp_20.create(|dst| {
                                                                ffi::anonymous_namespace_sub(
                                                                    dst,
                                                                    other_tri_vert.wrapping_add(48),
                                                                    other_tri_vert,
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                    ffi::vector_push_back_8(labeled_edges, labeled_edge);
                                }
                                j_3 = j_3.wrapping_add(1i32);
                            }
                        }
                        // Calculate the angle from the center of the tri to each edge tri
                        let edge_angle_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                        let edge_angle = edge_angle_storage.create(|dst| {
                            ffi::init_vector_9(dst);
                        });
                        ffi::vector_reserve_4(edge_angle, view::elements::<4>(on_edge).len());
                        let mid_point_storage = std::pin::pin!(Storage::<16>::new(None));
                        let mid_point = mid_point_storage.create(|dst| {
                            zero_bytes(dst, 16);
                        });
                        {
                            let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::vec2d_assign(
                                mid_point,
                                tmp_25.create(|dst| {
                                    ffi::anonymous_namespace_star_2(
                                        dst,
                                        tmp_24.create(|dst| {
                                            ffi::anonymous_namespace_add_2(
                                                dst,
                                                tmp_23.create(|dst| {
                                                    ffi::anonymous_namespace_add_2(
                                                        dst,
                                                        (view::elements::<104>(triangle_points)
                                                            .get(0i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD),
                                                        (view::elements::<104>(triangle_points)
                                                            .get(1i32 as u64))
                                                        .add(TRIANGLE_POINT_FLAT_COORD),
                                                    );
                                                }),
                                                (view::elements::<104>(triangle_points)
                                                    .get(2i32 as u64))
                                                .add(TRIANGLE_POINT_FLAT_COORD),
                                            );
                                        }),
                                        1.0f64 / 3.0f64,
                                    );
                                }),
                            );
                        }
                        {
                            let range3: Ptr = on_edge;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let j_5: i32 = *view::cursor(begin3).cast::<i32>();
                                    {
                                        let eas_storage = std::pin::pin!(Storage::<16>::new(None));
                                        let eas = eas_storage.create(|dst| {
                                            ffi::init_pair_2(dst);
                                        });
                                        *eas.add(PAIR_SECOND_2).cast::<i32>() = j_5;
                                        let offset_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let offset = offset_storage.create(|dst| {
                                            ffi::anonymous_namespace_sub_2(
                                                dst,
                                                (view::elements::<104>(triangle_points)
                                                    .get(j_5 as u64))
                                                .add(TRIANGLE_POINT_FLAT_COORD),
                                                mid_point,
                                            );
                                        });
                                        *eas.add(PAIR_FIRST_2).cast::<f64>() = ffi::atan2(
                                            *ffi::vec2d_at_2(offset, 1i32).cast::<f64>(),
                                            *ffi::vec2d_at_2(offset, 0i32).cast::<f64>(),
                                        );
                                        ffi::vector_push_back_9(edge_angle, eas);
                                    }
                                }
                                view::advance_cursor(begin3, 4);
                            }
                        }
                        // Add edges sorted by angle
                        {
                            let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_sort_5(
                                tmp_26.create(|dst| {
                                    view::set_pointer(dst, view::elements::<16>(edge_angle).first);
                                }),
                                tmp_27.create(|dst| {
                                    view::set_pointer(dst, view::elements::<16>(edge_angle).last);
                                }),
                            );
                        }
                        {
                            let mut j_6: i32 = 0i32;
                            let len_2: i32 = view::elements::<16>(edge_angle).len() as i32;
                            while j_6 < len_2 {
                                {
                                    ffi::vector_push_back_6(
                                        edges,
                                        (view::elements::<16>(edge_angle).get(j_6 as u64))
                                            .add(PAIR_SECOND_2),
                                    );
                                    ffi::vector_push_back_6(
                                        edges,
                                        (view::elements::<16>(edge_angle).get(
                                            j_6.wrapping_add(1i32).wrapping_rem(len_2) as u64,
                                        ))
                                        .add(PAIR_SECOND_2),
                                    );
                                }
                                j_6 = j_6.wrapping_add(1i32);
                            }
                        }
                        // Get positions of each triangle corner on edge loop
                        let edge_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let edge_pos = edge_pos_storage.zeroed();
                        {
                            let mut j_7: i32 = 0i32;
                            let len_3: i32 = view::elements::<16>(edge_angle).len() as i32;
                            while j_7 < len_3 {
                                {
                                    {
                                        let mut k_4: i32 = 0i32;
                                        while k_4 < 3i32 {
                                            {
                                                if *((view::elements::<16>(edge_angle)
                                                    .get(j_7 as u64))
                                                .add(PAIR_SECOND_2))
                                                .cast::<i32>()
                                                    == k_4
                                                {
                                                    *(array_element::<4>(edge_pos, k_4 as isize))
                                                        .cast::<i32>() = j_7;
                                                }
                                            }
                                            k_4 = k_4.wrapping_add(1i32);
                                        }
                                    }
                                }
                                j_7 = j_7.wrapping_add(1i32);
                            }
                        }
                        // Mark which edge each non-corner edge vertex is on
                        {
                            let mut k_5: i32 = 0i32;
                            while k_5 < 3i32 {
                                {
                                    {
                                        let mut j_8: i32 =
                                            (*(array_element::<4>(edge_pos, k_5 as isize))
                                                .cast::<i32>())
                                            .wrapping_add(1i32);
                                        'cycle_15: loop {
                                            {
                                                if j_8
                                                    >= (view::elements::<16>(edge_angle).len()
                                                        as i32)
                                                {
                                                    j_8 = 0i32;
                                                }
                                                if j_8
                                                    == *(array_element::<4>(
                                                        edge_pos,
                                                        k_5.wrapping_add(1i32).wrapping_rem(3i32)
                                                            as isize,
                                                    ))
                                                    .cast::<i32>()
                                                {
                                                    break 'cycle_15;
                                                }
                                                *(array_element::<1>(
                                                    (view::elements::<104>(triangle_points).get(
                                                        *((view::elements::<16>(edge_angle)
                                                            .get(j_8 as u64))
                                                        .add(PAIR_SECOND_2))
                                                        .cast::<i32>()
                                                            as u64,
                                                    ))
                                                    .add(TRIANGLE_POINT_ON_EDGE),
                                                    k_5 as isize,
                                                ))
                                                .cast::<bool>() = true;
                                            }
                                            j_8 = j_8.wrapping_add(1i32);
                                        }
                                    }
                                }
                                k_5 = k_5.wrapping_add(1i32);
                            }
                        }
                        // Remove duplicate points
                        let triangle_point_remap_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let triangle_point_remap = {
                            let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                            triangle_point_remap_storage.create(|dst| {
                                ffi::init_vector_2(
                                    dst,
                                    view::elements::<104>(triangle_points).len(),
                                    tmp_28.put(0i32),
                                );
                            })
                        };
                        {
                            let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_sort_6(
                                tmp_29.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<104>(triangle_points).first,
                                    );
                                }),
                                tmp_30.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<104>(triangle_points).last,
                                    );
                                }),
                            );
                        }
                        if !(view::elements::<104>(triangle_points).is_empty()) {
                            *(view::elements::<4>(triangle_point_remap).get(
                                *((view::elements::<104>(triangle_points).get(0i32 as u64))
                                    .add(TRIANGLE_POINT_ID))
                                .cast::<i32>() as u64,
                            ))
                            .cast::<i32>() = 0i32;
                            let mut index: i32 = 0i32;
                            {
                                let mut i: i32 = 1i32;
                                let len_4: i32 =
                                    view::elements::<104>(triangle_points).len() as i32;
                                while i < len_4 {
                                    {
                                        if ffi::anonymous_namespace_distance_squared(
                                            (view::elements::<104>(triangle_points).get(i as u64))
                                                .add(TRIANGLE_POINT_FLAT_COORD),
                                            (view::elements::<104>(triangle_points)
                                                .get(i.wrapping_sub(1i32) as u64))
                                            .add(TRIANGLE_POINT_FLAT_COORD),
                                        ) > 1E-7_f64
                                        {
                                            index = index.wrapping_add(1i32);
                                            *(view::elements::<4>(triangle_point_remap).get(
                                                *((view::elements::<104>(triangle_points)
                                                    .get(i as u64))
                                                .add(TRIANGLE_POINT_ID))
                                                .cast::<i32>()
                                                    as u64,
                                            ))
                                            .cast::<i32>() = index;
                                            ffi::triangle_point_assign(
                                                view::elements::<104>(triangle_points)
                                                    .get(index as u64),
                                                view::elements::<104>(triangle_points)
                                                    .get(i as u64),
                                            );
                                        } else {
                                            *(view::elements::<4>(triangle_point_remap).get(
                                                *((view::elements::<104>(triangle_points)
                                                    .get(i as u64))
                                                .add(TRIANGLE_POINT_ID))
                                                .cast::<i32>()
                                                    as u64,
                                            ))
                                            .cast::<i32>() = index;
                                        }
                                    }
                                    i = i.wrapping_add(1i32);
                                }
                            }
                            ffi::vector_resize_5(triangle_points, index.wrapping_add(1i32) as u64);
                        }
                        // Remap edges to new points
                        {
                            let range3_2: Ptr = edges;
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_2).first);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_2).last);
                            });
                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                {
                                    let edge: Ptr = view::cursor(begin3_2);
                                    {
                                        *edge.cast::<i32>() =
                                            *(view::elements::<4>(triangle_point_remap)
                                                .get(*edge.cast::<i32>() as u64))
                                            .cast::<i32>();
                                    }
                                }
                                view::advance_cursor(begin3_2, 4);
                            }
                        }
                        {
                            let range3_3: Ptr = labeled_edges;
                            let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_3 = begin3_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3_3).first);
                            });
                            let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_3 = end3_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3_3).last);
                            });
                            while view::cursor(begin3_3) != view::cursor(end3_3) {
                                {
                                    let labeled_edge_2: Ptr = view::cursor(begin3_3);
                                    {
                                        *labeled_edge_2.add(LABELED_EDGE_POINTS).cast::<i32>() =
                                            *(view::elements::<4>(triangle_point_remap).get(
                                                *labeled_edge_2
                                                    .add(LABELED_EDGE_POINTS)
                                                    .cast::<i32>()
                                                    as u64,
                                            ))
                                            .cast::<i32>();
                                        *labeled_edge_2
                                            .add(LABELED_EDGE_POINTS)
                                            .wrapping_add(4)
                                            .cast::<i32>() =
                                            *(view::elements::<4>(triangle_point_remap).get(
                                                *labeled_edge_2
                                                    .add(LABELED_EDGE_POINTS)
                                                    .wrapping_add(4)
                                                    .cast::<i32>()
                                                    as u64,
                                            ))
                                            .cast::<i32>();
                                        if *labeled_edge_2.add(LABELED_EDGE_POINTS).cast::<i32>()
                                            > *labeled_edge_2
                                                .add(LABELED_EDGE_POINTS)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                        {
                                            ffi::std_swap(
                                                labeled_edge_2.add(LABELED_EDGE_POINTS),
                                                labeled_edge_2
                                                    .add(LABELED_EDGE_POINTS)
                                                    .wrapping_add(4),
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_3, 48);
                            }
                        }
                        // Get points to input to triangulation
                        let points_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                        let points = points_storage.create(|dst| {
                            ffi::init_vector_10(dst);
                        });
                        {
                            let range3_4: Ptr = triangle_points;
                            let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_4 = begin3_4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<104>(range3_4).first);
                            });
                            let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_4 = end3_4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<104>(range3_4).last);
                            });
                            while view::cursor(begin3_4) != view::cursor(end3_4) {
                                {
                                    let triangle_point: Ptr = view::cursor(begin3_4);
                                    {
                                        {
                                            let mut j_9: i32 = 0i32;
                                            while j_9 < 2i32 {
                                                {
                                                    {
                                                        let tmp_31 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        ffi::vector_push_back_5(
                                                            points,
                                                            tmp_31.put(
                                                                *(ffi::vec2d_at_2(
                                                                    triangle_point.add(
                                                                        TRIANGLE_POINT_FLAT_COORD,
                                                                    ),
                                                                    j_9,
                                                                ))
                                                                .cast::<f64>()
                                                                    as f32,
                                                            ),
                                                        );
                                                    }
                                                }
                                                j_9 = j_9.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_4, 104);
                            }
                        }
                        // Triangulate
                        let faces_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
                        let faces = faces_storage.create(|dst| {
                            ffi::init_vector_11(dst);
                        });
                        ffi::anonymous_namespace_triangulate_wrapper(points, edges, faces);
                        // Add new vertices
                        let vert_start: i32 = (view::elements::<8>(
                            *output_2.add(TRI_INTERSECT_OUTPUT_NEW_BARY).cast::<Ptr>(),
                        )
                        .len())
                        .wrapping_div(3i32 as u64)
                            as i32;
                        {
                            let range3_5: Ptr = triangle_points;
                            let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_5 = begin3_5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<104>(range3_5).first);
                            });
                            let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_5 = end3_5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<104>(range3_5).last);
                            });
                            while view::cursor(begin3_5) != view::cursor(end3_5) {
                                {
                                    let triangle_point_2: Ptr = view::cursor(begin3_5);
                                    {
                                        {
                                            let mut k_6: i32 = 0i32;
                                            while k_6 < 3i32 {
                                                {
                                                    ffi::vector_push_back_3(
                                                        *output_2
                                                            .add(TRI_INTERSECT_OUTPUT_NEW_VERTICES)
                                                            .cast::<Ptr>(),
                                                        ffi::vec3d_at_2(
                                                            triangle_point_2
                                                                .add(TRIANGLE_POINT_COORD),
                                                            k_6,
                                                        ),
                                                    );
                                                    ffi::vector_push_back_3(
                                                        *output_2
                                                            .add(TRI_INTERSECT_OUTPUT_NEW_BARY)
                                                            .cast::<Ptr>(),
                                                        ffi::vec3d_at_2(
                                                            triangle_point_2
                                                                .add(TRIANGLE_POINT_BARY),
                                                            k_6,
                                                        ),
                                                    );
                                                    ffi::vector_push_back_6(
                                                        *output_2.add(TRI_INTERSECT_OUTPUT_NEW_VERT_TRI_POINTS).cast::<Ptr>(),
                                                         array_element::<4>(tri_vert_id, k_6 as isize)
                                                    );
                                                }
                                                k_6 = k_6.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_5, 104);
                            }
                        }
                        // Remove triangles that are all on same edge
                        let mut face_index: i32 = 0i32;
                        {
                            let mut j_10: i32 = 0i32;
                            let len_5: i32 = view::elements::<4>(faces).len() as i32;
                            while j_10 < len_5 {
                                {
                                    let mut includes_bad_vert: bool = false;
                                    {
                                        let mut k_7: i32 = 0i32;
                                        while k_7 < 3i32 {
                                            {
                                                if (*(array_element::<1>(
                                                    (view::elements::<104>(triangle_points).get(
                                                        *(view::elements::<4>(faces)
                                                            .get(j_10.wrapping_add(0i32) as u64))
                                                        .cast::<u32>()
                                                            as u64,
                                                    ))
                                                    .add(TRIANGLE_POINT_ON_EDGE),
                                                    k_7 as isize,
                                                ))
                                                .cast::<bool>()
                                                    && *(array_element::<1>(
                                                        (view::elements::<104>(triangle_points)
                                                            .get(
                                                                *(view::elements::<4>(faces).get(
                                                                    j_10.wrapping_add(1i32)
                                                                        as u64,
                                                                ))
                                                                .cast::<u32>()
                                                                    as u64,
                                                            ))
                                                        .add(TRIANGLE_POINT_ON_EDGE),
                                                        k_7 as isize,
                                                    ))
                                                    .cast::<bool>())
                                                    && *(array_element::<1>(
                                                        (view::elements::<104>(triangle_points)
                                                            .get(
                                                                *(view::elements::<4>(faces).get(
                                                                    j_10.wrapping_add(2i32)
                                                                        as u64,
                                                                ))
                                                                .cast::<u32>()
                                                                    as u64,
                                                            ))
                                                        .add(TRIANGLE_POINT_ON_EDGE),
                                                        k_7 as isize,
                                                    ))
                                                    .cast::<bool>()
                                                {
                                                    includes_bad_vert = true;
                                                }
                                            }
                                            k_7 = k_7.wrapping_add(1i32);
                                        }
                                    }
                                    if !includes_bad_vert {
                                        {
                                            let mut k_8: i32 = 0i32;
                                            while k_8 < 3i32 {
                                                {
                                                    *(view::elements::<4>(faces).get(
                                                        face_index.wrapping_add(k_8) as u64,
                                                    ))
                                                    .cast::<u32>() = *(view::elements::<4>(faces)
                                                        .get(j_10.wrapping_add(k_8) as u64))
                                                    .cast::<u32>();
                                                }
                                                k_8 = k_8.wrapping_add(1i32);
                                            }
                                        }
                                        face_index = face_index.wrapping_add(3i32);
                                    }
                                }
                                j_10 = j_10.wrapping_add(3i32);
                            }
                        }
                        ffi::vector_resize_2(faces, face_index as u64);
                        // Make sure faces all face the proper direction
                        {
                            let mut j_11: i32 = 0i32;
                            let len_6: i32 = view::elements::<4>(faces).len() as i32;
                            while j_11 < len_6 {
                                {
                                    let vert_storage = std::pin::pin!(Storage::<72>::new(None));
                                    let vert =
                                        vert_storage.create(|dst| ffi::init_array_vec3d_3(dst));
                                    {
                                        let mut k_9: i32 = 0i32;
                                        while k_9 < 3i32 {
                                            {
                                                let vert_index_3: i32 =
                                                    *(view::elements::<4>(faces)
                                                        .get(j_11.wrapping_add(k_9) as u64))
                                                    .cast::<u32>()
                                                        as i32;
                                                ffi::vec3d_assign_2(
                                                    array_element::<24>(vert, k_9 as isize),
                                                    (view::elements::<104>(triangle_points)
                                                        .get(vert_index_3 as u64))
                                                    .add(TRIANGLE_POINT_COORD),
                                                );
                                            }
                                            k_9 = k_9.wrapping_add(1i32);
                                        }
                                    }
                                    let new_norm_storage = std::pin::pin!(Storage::<24>::new(None));
                                    let new_norm = {
                                        let tmp_32 = std::pin::pin!(Storage::<24>::new(None));
                                        let tmp_33 = std::pin::pin!(Storage::<24>::new(None));
                                        let tmp_34 = std::pin::pin!(Storage::<24>::new(None));
                                        new_norm_storage.create(|dst| {
                                            ffi::anonymous_namespace_normalize(
                                                dst,
                                                tmp_34.create(|dst| {
                                                    ffi::anonymous_namespace_cross(
                                                        dst,
                                                        tmp_32.create(|dst| {
                                                            ffi::anonymous_namespace_sub(
                                                                dst,
                                                                vert.wrapping_add(24),
                                                                vert,
                                                            );
                                                        }),
                                                        tmp_33.create(|dst| {
                                                            ffi::anonymous_namespace_sub(
                                                                dst,
                                                                vert.wrapping_add(48),
                                                                vert,
                                                            );
                                                        }),
                                                    );
                                                }),
                                            );
                                        })
                                    };
                                    if ffi::anonymous_namespace_dot(new_norm, norm)
                                        < (0.0f32 as f64)
                                    {
                                        ffi::std_swap_3(
                                            view::elements::<4>(faces)
                                                .get(j_11.wrapping_add(1i32) as u64),
                                            view::elements::<4>(faces)
                                                .get(j_11.wrapping_add(2i32) as u64),
                                        );
                                    }
                                }
                                j_11 = j_11.wrapping_add(3i32);
                            }
                        }
                        // Create unknown edge for each triangle side
                        {
                            let mut i_2: i32 = 0i32;
                            let len_7: i32 = view::elements::<4>(faces).len() as i32;
                            while i_2 < len_7 {
                                {
                                    {
                                        let mut j_12: i32 = 0i32;
                                        while j_12 < 3i32 {
                                            {
                                                let labeled_edge_3_storage =
                                                    std::pin::pin!(Storage::<48>::new(None));
                                                let labeled_edge_3 =
                                                    labeled_edge_3_storage.create(|dst| {
                                                        ffi::init_labeled_edge(dst);
                                                    });
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_TRI)
                                                    .cast::<i32>() = i_2.wrapping_div(3i32);
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_POINTS)
                                                    .cast::<i32>() = *(view::elements::<4>(faces)
                                                    .get(i_2.wrapping_add(j_12) as u64))
                                                .cast::<u32>()
                                                    as i32;
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_POINTS)
                                                    .wrapping_add(4)
                                                    .cast::<i32>() = *(view::elements::<4>(faces)
                                                    .get(i_2.wrapping_add(
                                                        j_12.wrapping_add(1i32).wrapping_rem(3i32),
                                                    )
                                                        as u64))
                                                .cast::<u32>()
                                                    as i32;
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_POINTS)
                                                    .wrapping_add(8)
                                                    .cast::<i32>() = *(view::elements::<4>(faces)
                                                    .get(i_2.wrapping_add(
                                                        j_12.wrapping_add(2i32).wrapping_rem(3i32),
                                                    )
                                                        as u64))
                                                .cast::<u32>()
                                                    as i32;
                                                if *labeled_edge_3
                                                    .add(LABELED_EDGE_POINTS)
                                                    .cast::<i32>()
                                                    > *labeled_edge_3
                                                        .add(LABELED_EDGE_POINTS)
                                                        .wrapping_add(4)
                                                        .cast::<i32>()
                                                {
                                                    ffi::std_swap(
                                                        labeled_edge_3.add(LABELED_EDGE_POINTS),
                                                        labeled_edge_3
                                                            .add(LABELED_EDGE_POINTS)
                                                            .wrapping_add(4),
                                                    );
                                                }
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_ID)
                                                    .cast::<i32>() =
                                                    view::elements::<48>(labeled_edges).len()
                                                        as i32;
                                                *labeled_edge_3
                                                    .add(LABELED_EDGE_SIDE)
                                                    .cast::<u32>() = UNKNOWN;
                                                ffi::vector_push_back_8(
                                                    labeled_edges,
                                                    labeled_edge_3,
                                                );
                                            }
                                            j_12 = j_12.wrapping_add(1i32);
                                        }
                                    }
                                }
                                i_2 = i_2.wrapping_add(3i32);
                            }
                        }
                        let tri_neighbors_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
                        let tri_neighbors = tri_neighbors_storage.create(|dst| {
                            ffi::init_vector_12(dst);
                        });
                        // Propagate edge info
                        {
                            let sorted_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let sorted = sorted_storage.create(|dst| {
                                ffi::init_vector_13(dst, labeled_edges);
                            });
                            {
                                let tmp_35 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_sort_7(
                                    tmp_35.create(|dst| {
                                        view::set_pointer(dst, view::elements::<48>(sorted).first);
                                    }),
                                    tmp_36.create(|dst| {
                                        view::set_pointer(dst, view::elements::<48>(sorted).last);
                                    }),
                                );
                            }
                            let mut old_index_2: i32 = 0i32;
                            {
                                let mut i_3: i32 = 1i32;
                                let len_8: i32 = view::elements::<48>(sorted).len() as i32;
                                while i_3 <= len_8 {
                                    {
                                        if ((i_3 == len_8)
                                            || (*((view::elements::<48>(sorted).get(i_3 as u64))
                                                .add(LABELED_EDGE_POINTS))
                                            .cast::<i32>()
                                                != *((view::elements::<48>(sorted)
                                                    .get(old_index_2 as u64))
                                                .add(LABELED_EDGE_POINTS))
                                                .cast::<i32>()))
                                            || (*(((view::elements::<48>(sorted).get(i_3 as u64))
                                                .add(LABELED_EDGE_POINTS))
                                            .wrapping_add(4))
                                            .cast::<i32>()
                                                != *(((view::elements::<48>(sorted)
                                                    .get(old_index_2 as u64))
                                                .add(LABELED_EDGE_POINTS))
                                                .wrapping_add(4))
                                                .cast::<i32>())
                                        {
                                            let mut edge_2: bool = false;
                                            let norm_2_storage =
                                                std::pin::pin!(Storage::<24>::new(None));
                                            let norm_2 = norm_2_storage.create(|dst| {
                                                ffi::init_vec3d(dst);
                                            });
                                            {
                                                let mut j_13: i32 = old_index_2;
                                                while j_13 < i_3 {
                                                    {
                                                        if (*((view::elements::<48>(sorted)
                                                            .get(j_13 as u64))
                                                        .add(LABELED_EDGE_SIDE))
                                                        .cast::<u32>()
                                                            as i32)
                                                            == (EDGE as i32)
                                                        {
                                                            edge_2 = true;
                                                            ffi::vec3d_assign_2(
                                                                norm_2,
                                                                (view::elements::<48>(sorted)
                                                                    .get(j_13 as u64))
                                                                .add(LABELED_EDGE_NORM),
                                                            );
                                                        }
                                                    }
                                                    j_13 = j_13.wrapping_add(1i32);
                                                }
                                            }
                                            if edge_2 {
                                                {
                                                    let mut j_14: i32 = old_index_2;
                                                    while j_14 < i_3 {
                                                        {
                                                            if ((*((view::elements::<48>(sorted)
                                                                .get(j_14 as u64))
                                                            .add(LABELED_EDGE_SIDE))
                                                            .cast::<u32>()
                                                                as i32)
                                                                != (EDGE as i32))
                                                                && (*(((view::elements::<48>(
                                                                    sorted,
                                                                )
                                                                .get(j_14 as u64))
                                                                .add(LABELED_EDGE_POINTS))
                                                                .wrapping_add(8))
                                                                .cast::<i32>()
                                                                    != 1i32.wrapping_neg())
                                                            {
                                                                let index_2: i32 =
                                                                    *((view::elements::<48>(
                                                                        sorted,
                                                                    )
                                                                    .get(j_14 as u64))
                                                                    .add(LABELED_EDGE_ID))
                                                                    .cast::<i32>();
                                                                *((view::elements::<48>(
                                                                    labeled_edges,
                                                                )
                                                                .get(index_2 as u64))
                                                                .add(LABELED_EDGE_SIDE))
                                                                .cast::<u32>() = EDGE;
                                                                ffi::vec3d_assign_2(
                                                                    (view::elements::<48>(
                                                                        labeled_edges,
                                                                    )
                                                                    .get(index_2 as u64))
                                                                    .add(LABELED_EDGE_NORM),
                                                                    norm_2,
                                                                );
                                                            }
                                                        }
                                                        j_14 = j_14.wrapping_add(1i32);
                                                    }
                                                }
                                            } else {
                                                {
                                                    let mut j_15: i32 = old_index_2;
                                                    while j_15 < i_3 {
                                                        'body_33: {
                                                            if *(((view::elements::<48>(sorted)
                                                                .get(j_15 as u64))
                                                            .add(LABELED_EDGE_POINTS))
                                                            .wrapping_add(8))
                                                            .cast::<i32>()
                                                                == 1i32.wrapping_neg()
                                                            {
                                                                break 'body_33;
                                                            }
                                                            {
                                                                let mut k_10: i32 = old_index_2;
                                                                while k_10 < i_3 {
                                                                    'body_34: {
                                                                        if (j_15 == k_10) || (*(((view::elements::<48>(sorted).get(k_10 as u64)).add(LABELED_EDGE_POINTS)).wrapping_add(8)).cast::<i32>() == 1i32.wrapping_neg()) {break 'body_34;}
                                                                        {
                                                                            let tmp_37 = std::pin::pin!(
                                                                                Storage::<8>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            ffi::vector_push_back_10(
                                                                                tri_neighbors,
                                                                                 tmp_37.create(|dst|{
                                                                                    ffi::init_pair_3(
                                                                                        dst,
                                                                                         (view::elements::<48>(sorted).get(j_15 as u64)).add(LABELED_EDGE_TRI),
                                                                                         (view::elements::<48>(sorted).get(k_10 as u64)).add(LABELED_EDGE_TRI)
                                                                                    );
                                                                                })
                                                                            );
                                                                        }
                                                                    }
                                                                    k_10 = k_10.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                        j_15 = j_15.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                            old_index_2 = i_3;
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1i32);
                                }
                            }
                        }
                        let triangle_side_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                        let triangle_side = {
                            let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                            triangle_side_storage.create(|dst| {
                                ffi::init_vector_14(
                                    dst,
                                    (view::elements::<4>(faces).len()).wrapping_div(3i32 as u64),
                                    tmp_38.put(UNKNOWN),
                                );
                            })
                        };
                        // Get outside/inside of edges neighboring edge
                        {
                            let range3_6: Ptr = labeled_edges;
                            let begin3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_6 = begin3_6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3_6).first);
                            });
                            let end3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_6 = end3_6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3_6).last);
                            });
                            while view::cursor(begin3_6) != view::cursor(end3_6) {
                                'body_35: {
                                    let edge_3: Ptr = view::cursor(begin3_6);
                                    {
                                        if ((*edge_3.add(LABELED_EDGE_SIDE).cast::<u32>() as i32)
                                            == (EDGE as i32))
                                            && (*edge_3
                                                .add(LABELED_EDGE_POINTS)
                                                .wrapping_add(8)
                                                .cast::<i32>()
                                                != 1i32.wrapping_neg())
                                        {
                                            let opposite_vert_storage =
                                                std::pin::pin!(Storage::<24>::new(None));
                                            let opposite_vert =
                                                opposite_vert_storage.create(|dst| {
                                                    copy_bytes(
                                                        (view::elements::<104>(triangle_points)
                                                            .get(
                                                                *edge_3
                                                                    .add(LABELED_EDGE_POINTS)
                                                                    .wrapping_add(8)
                                                                    .cast::<i32>()
                                                                    as u64,
                                                            ))
                                                        .add(TRIANGLE_POINT_COORD),
                                                        dst,
                                                        24,
                                                    );
                                                });
                                            let mid_point_2_storage =
                                                std::pin::pin!(Storage::<24>::new(None));
                                            let mid_point_2 = {
                                                let tmp_39 =
                                                    std::pin::pin!(Storage::<24>::new(None));
                                                mid_point_2_storage.create(|dst| {
                                                    ffi::anonymous_namespace_star(
                                                        dst,
                                                        tmp_39.create(|dst| {
                                                            ffi::anonymous_namespace_add(
                                                                dst,
                                                                (view::elements::<104>(
                                                                    triangle_points,
                                                                )
                                                                .get(
                                                                    *edge_3
                                                                        .add(LABELED_EDGE_POINTS)
                                                                        .cast::<i32>()
                                                                        as u64,
                                                                ))
                                                                .add(TRIANGLE_POINT_COORD),
                                                                (view::elements::<104>(
                                                                    triangle_points,
                                                                )
                                                                .get(
                                                                    *edge_3
                                                                        .add(LABELED_EDGE_POINTS)
                                                                        .wrapping_add(4)
                                                                        .cast::<i32>()
                                                                        as u64,
                                                                ))
                                                                .add(TRIANGLE_POINT_COORD),
                                                            );
                                                        }),
                                                        0.5f32 as f64,
                                                    );
                                                })
                                            };
                                            let dir_storage =
                                                std::pin::pin!(Storage::<24>::new(None));
                                            let dir = dir_storage.create(|dst| {
                                                ffi::anonymous_namespace_sub(
                                                    dst,
                                                    opposite_vert,
                                                    mid_point_2,
                                                );
                                            });
                                            if ffi::anonymous_namespace_dot(
                                                dir,
                                                edge_3.add(LABELED_EDGE_NORM),
                                            ) > (0.0f32 as f64)
                                            {
                                                *(view::elements::<4>(triangle_side).get(
                                                    *edge_3.add(LABELED_EDGE_TRI).cast::<i32>()
                                                        as u64,
                                                ))
                                                .cast::<u32>() = OUTSIDE;
                                            } else {
                                                *(view::elements::<4>(triangle_side).get(
                                                    *edge_3.add(LABELED_EDGE_TRI).cast::<i32>()
                                                        as u64,
                                                ))
                                                .cast::<u32>() = INSIDE;
                                            }
                                            break 'body_35;
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_6, 48);
                            }
                        }
                        // Propagate triangle side
                        {
                            let tmp_40 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_41 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_sort_2(
                                tmp_40.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(tri_neighbors).first,
                                    );
                                }),
                                tmp_41.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(tri_neighbors).last);
                                }),
                            );
                        }
                        let num_tri_neighbors_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let num_tri_neighbors = {
                            let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                            num_tri_neighbors_storage.create(|dst| {
                                ffi::init_vector_2(
                                    dst,
                                    view::elements::<4>(triangle_side).len(),
                                    tmp_42.put(0i32),
                                );
                            })
                        };
                        let tri_neighbor_index_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let tri_neighbor_index = {
                            let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                            tri_neighbor_index_storage.create(|dst| {
                                ffi::init_vector_2(
                                    dst,
                                    view::elements::<4>(triangle_side).len(),
                                    tmp_43.put(1i32.wrapping_neg()),
                                );
                            })
                        };
                        {
                            let mut i_4: i32 = 0i32;
                            let len_9: i32 = view::elements::<8>(tri_neighbors).len() as i32;
                            while i_4 < len_9 {
                                {
                                    if *(view::elements::<4>(tri_neighbor_index).get(
                                        *((view::elements::<8>(tri_neighbors).get(i_4 as u64))
                                            .add(PAIR_FIRST))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .cast::<i32>()
                                        == 1i32.wrapping_neg()
                                    {
                                        *(view::elements::<4>(tri_neighbor_index).get(
                                            *((view::elements::<8>(tri_neighbors).get(i_4 as u64))
                                                .add(PAIR_FIRST))
                                            .cast::<i32>()
                                                as u64,
                                        ))
                                        .cast::<i32>() = i_4;
                                    }
                                    {
                                        let place = view::elements::<4>(num_tri_neighbors).get(
                                            *((view::elements::<8>(tri_neighbors).get(i_4 as u64))
                                                .add(PAIR_FIRST))
                                            .cast::<i32>()
                                                as u64,
                                        );
                                        *place.cast::<i32>() =
                                            (*place.cast::<i32>()).wrapping_add(1i32);
                                    };
                                }
                                i_4 = i_4.wrapping_add(1i32);
                            }
                        }
                        let tri_queue_storage =
                            std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
                        let tri_queue = tri_queue_storage.create(|dst| {
                            ffi::init_queue(dst);
                        });
                        {
                            let mut i_5: i32 = 0i32;
                            let len_10: i32 = view::elements::<4>(triangle_side).len() as i32;
                            while i_5 < len_10 {
                                {
                                    if (*(view::elements::<4>(triangle_side).get(i_5 as u64))
                                        .cast::<u32>()
                                        as i32)
                                        != (UNKNOWN as i32)
                                    {
                                        ffi::queue_push(tri_queue, (&raw mut i_5).cast::<u8>());
                                    }
                                }
                                i_5 = i_5.wrapping_add(1i32);
                            }
                        }
                        while !ffi::queue_empty(tri_queue) {
                            let tri: i32 = *ffi::queue_front(tri_queue).cast::<i32>();
                            {
                                let mut i_6: i32 = 0i32;
                                while i_6
                                    < *(view::elements::<4>(num_tri_neighbors).get(tri as u64))
                                        .cast::<i32>()
                                {
                                    {
                                        let mut neighbor: i32 =
                                            *((view::elements::<8>(tri_neighbors).get(
                                                (*(view::elements::<4>(tri_neighbor_index)
                                                    .get(tri as u64))
                                                .cast::<i32>())
                                                .wrapping_add(i_6)
                                                    as u64,
                                            ))
                                            .add(PAIR_SECOND))
                                            .cast::<i32>();
                                        if (*(view::elements::<4>(triangle_side)
                                            .get(neighbor as u64))
                                        .cast::<u32>()
                                            as i32)
                                            == (UNKNOWN as i32)
                                        {
                                            *(view::elements::<4>(triangle_side)
                                                .get(neighbor as u64))
                                            .cast::<u32>() = *(view::elements::<4>(triangle_side)
                                                .get(tri as u64))
                                            .cast::<u32>();
                                            ffi::queue_push(
                                                tri_queue,
                                                (&raw mut neighbor).cast::<u8>(),
                                            );
                                        }
                                    }
                                    i_6 = i_6.wrapping_add(1i32);
                                }
                            }
                            ffi::queue_pop(tri_queue);
                        }
                        {
                            let range3_7: Ptr = faces;
                            let begin3_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_7 = begin3_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_7).first);
                            });
                            let end3_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_7 = end3_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_7).last);
                            });
                            while view::cursor(begin3_7) != view::cursor(end3_7) {
                                {
                                    let face: u32 = *view::cursor(begin3_7).cast::<u32>();
                                    {
                                        {
                                            let tmp_44 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::vector_push_back_4(
                                                *output_2
                                                    .add(TRI_INTERSECT_OUTPUT_NEW_FACES)
                                                    .cast::<Ptr>(),
                                                tmp_44.put(
                                                    face.wrapping_add(vert_start as u32) as i32
                                                ),
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_7, 4);
                            }
                        }
                        {
                            let range3_8: Ptr = triangle_side;
                            let begin3_8_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_8 = begin3_8_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_8).first);
                            });
                            let end3_8_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_8 = end3_8_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_8).last);
                            });
                            while view::cursor(begin3_8) != view::cursor(end3_8) {
                                {
                                    let j_16: Ptr = view::cursor(begin3_8);
                                    {
                                        ffi::vector_push_back_11(
                                            *output_2
                                                .add(TRI_INTERSECT_OUTPUT_NEW_TRIANGLE_SIDES)
                                                .cast::<Ptr>(),
                                            j_16,
                                        );
                                    }
                                }
                                view::advance_cursor(begin3_8, 4);
                            }
                        }
                        old_index = new_index;
                    }
                }
                new_index = new_index.wrapping_add(1i32);
            }
        }
    }
}

// (anonymous namespace)::operator<
pub(crate) unsafe extern "C" fn anonymous_namespace_less_3(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *a.add(MERGE_DIST_POINT).cast::<i32>() == *b.add(MERGE_DIST_POINT).cast::<i32>() {
            *a.add(MERGE_DIST_POINT).wrapping_add(4).cast::<i32>()
                < *b.add(MERGE_DIST_POINT).wrapping_add(4).cast::<i32>()
        } else {
            *a.add(MERGE_DIST_POINT).cast::<i32>() < *b.add(MERGE_DIST_POINT).cast::<i32>()
        }
    }
}

// (anonymous namespace)::MergeTriIntersects
pub(crate) unsafe extern "C" fn anonymous_namespace_merge_tri_intersects(tri_intersect_info: Ptr) {
    unsafe {
        let test_points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let test_points = test_points_storage.create(|dst| {
            ffi::init_vector_15(dst);
        });
        let test_point_distances_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_13)));
        let test_point_distances = test_point_distances_storage.create(|dst| {
            ffi::init_vector_16(dst);
        });
        {
            let range1: Ptr = tri_intersect_info;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<80>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<80>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let tii: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back_12(
                            test_points,
                            tii.add(TRI_INTERSECT_INFO_TRI_INTERSECT)
                                .add(TRI_INTERSECT_TRUE_INTERSECT),
                        );
                        ffi::vector_push_back_12(
                            test_points,
                            tii.add(TRI_INTERSECT_INFO_TRI_INTERSECT)
                                .add(TRI_INTERSECT_TRUE_INTERSECT)
                                .wrapping_add(24),
                        );
                    }
                }
                view::advance_cursor(begin1, 80);
            }
        }
        let merge_squared_threshold: f64 = 1.0E-10f64;
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<24>(test_points).len() as i32;
            while i < len {
                {
                    {
                        let mut j: i32 = i.wrapping_add(1i32);
                        let len_2: i32 = view::elements::<24>(test_points).len() as i32;
                        while j < len_2 {
                            {
                                let rel_storage = std::pin::pin!(Storage::<24>::new(None));
                                let rel = rel_storage.create(|dst| {
                                    ffi::anonymous_namespace_sub(
                                        dst,
                                        view::elements::<24>(test_points).get(i as u64),
                                        view::elements::<24>(test_points).get(j as u64),
                                    );
                                });
                                let md_storage = std::pin::pin!(Storage::<16>::new(None));
                                let md = md_storage.create(|dst| {
                                    zero_bytes(dst, 16);
                                });
                                *md.add(MERGE_DIST_DIST).cast::<f64>() =
                                    ffi::anonymous_namespace_dot(rel, rel);
                                *md.add(MERGE_DIST_POINT).cast::<i32>() = i;
                                *md.add(MERGE_DIST_POINT).wrapping_add(4).cast::<i32>() = j;
                                if *md.add(MERGE_DIST_POINT).cast::<i32>()
                                    > *md.add(MERGE_DIST_POINT).wrapping_add(4).cast::<i32>()
                                {
                                    ffi::std_swap(
                                        md.add(MERGE_DIST_POINT),
                                        md.add(MERGE_DIST_POINT).wrapping_add(4),
                                    );
                                }
                                if *md.add(MERGE_DIST_DIST).cast::<f64>() < merge_squared_threshold
                                {
                                    ffi::vector_push_back_13(test_point_distances, md);
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_8(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(test_point_distances).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(test_point_distances).last);
                }),
            );
        }
        {
            let range1_2: Ptr = test_point_distances;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let tpd: Ptr = view::cursor(begin1_2);
                    {
                        ffi::vec3d_assign_2(
                            view::elements::<24>(test_points).get(
                                *tpd.add(MERGE_DIST_POINT).wrapping_add(4).cast::<i32>() as u64,
                            ),
                            view::elements::<24>(test_points)
                                .get(*tpd.add(MERGE_DIST_POINT).cast::<i32>() as u64),
                        );
                    }
                }
                view::advance_cursor(begin1_2, 16);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            let mut index: i32 = 0i32;
            let len_3: i32 = view::elements::<80>(tri_intersect_info).len() as i32;
            while i_2 < len_3 {
                {
                    let tii_2: Ptr = view::elements::<80>(tri_intersect_info).get(i_2 as u64);
                    ffi::vec3d_assign_2(
                        tii_2
                            .add(TRI_INTERSECT_INFO_TRI_INTERSECT)
                            .add(TRI_INTERSECT_TRUE_INTERSECT),
                        view::elements::<24>(test_points).get(index.wrapping_add(0i32) as u64),
                    );
                    ffi::vec3d_assign_2(
                        tii_2
                            .add(TRI_INTERSECT_INFO_TRI_INTERSECT)
                            .add(TRI_INTERSECT_TRUE_INTERSECT)
                            .wrapping_add(24),
                        view::elements::<24>(test_points).get(index.wrapping_add(1i32) as u64),
                    );
                }
                {
                    {
                        i_2 = i_2.wrapping_add(1i32);
                        i_2
                    };
                    {
                        index = index.wrapping_add(2i32);
                        index
                    }
                };
            }
        }
    }
}

// CheckShapeValid
pub(crate) unsafe extern "C" fn check_shape_valid(faces: Ptr, vertices: Ptr) -> bool {
    unsafe {
        let merged_faces_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let merged_faces = merged_faces_storage.create(|dst| {
            ffi::init_vector_4(dst, faces);
        });
        ffi::anonymous_namespace_merge_double_verts(vertices, merged_faces, true);
        let tri_neighbor_info_storage =
            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_tri_neighbor_info)));
        let tri_neighbor_info = tri_neighbor_info_storage.create(|dst| {
            ffi::init_tri_neighbor_info(dst);
        });
        ffi::anonymous_namespace_get_tri_neighbors(merged_faces, vertices, tri_neighbor_info, true);
        let mut non_three_neighbor: bool = false;
        {
            let range1: Ptr = tri_neighbor_info.add(TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let num_tri_neighbor: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        if num_tri_neighbor != 3i32 {
                            non_three_neighbor = true;
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        !non_three_neighbor
    }
}

// AddCSGResult
pub(crate) unsafe extern "C" fn add_csg_result(
    result_2: Ptr,
    csg_model: Ptr,
    model: Ptr,
    flip: bool,
) {
    unsafe {
        ffi::vector_reserve_2(
            csg_model.add(CSG_MODEL_INFO_FACES),
            (view::elements::<4>(csg_model.add(CSG_MODEL_INFO_FACES)).len())
                .wrapping_add(view::elements::<4>(result_2.add(CSG_RESULT_INDICES)).len()),
        );
        let old_faces: i32 = (view::elements::<8>(csg_model.add(CSG_MODEL_INFO_VERTS)).len())
            .wrapping_div(3i32 as u64) as i32;
        if !flip {
            {
                let range2: Ptr = result_2.add(CSG_RESULT_INDICES);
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
                        let index: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_4(
                                    csg_model.add(CSG_MODEL_INFO_FACES),
                                    tmp.put(index.wrapping_add(old_faces)),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        } else {
            {
                let mut i: i32 = 0i32;
                let len: i32 = view::elements::<4>(result_2.add(CSG_RESULT_INDICES)).len() as i32;
                while i < len {
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_4(
                                csg_model.add(CSG_MODEL_INFO_FACES),
                                tmp_2.put(
                                    (*(view::elements::<4>(result_2.add(CSG_RESULT_INDICES))
                                        .get(i.wrapping_add(0i32) as u64))
                                    .cast::<i32>())
                                    .wrapping_add(old_faces),
                                ),
                            );
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_4(
                                csg_model.add(CSG_MODEL_INFO_FACES),
                                tmp_3.put(
                                    (*(view::elements::<4>(result_2.add(CSG_RESULT_INDICES))
                                        .get(i.wrapping_add(2i32) as u64))
                                    .cast::<i32>())
                                    .wrapping_add(old_faces),
                                ),
                            );
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_4(
                                csg_model.add(CSG_MODEL_INFO_FACES),
                                tmp_4.put(
                                    (*(view::elements::<4>(result_2.add(CSG_RESULT_INDICES))
                                        .get(i.wrapping_add(1i32) as u64))
                                    .cast::<i32>())
                                    .wrapping_add(old_faces),
                                ),
                            );
                        }
                    }
                    i = i.wrapping_add(3i32);
                }
            }
        }
        ffi::vector_reserve_5(
            csg_model.add(CSG_MODEL_INFO_VERTS),
            (view::elements::<8>(csg_model.add(CSG_MODEL_INFO_VERTS)).len())
                .wrapping_add(view::elements::<8>(result_2.add(CSG_RESULT_VERTS)).len()),
        );
        ffi::vector_reserve_3(
            csg_model.add(CSG_MODEL_INFO_TEX_COORDS),
            (view::elements::<8>(csg_model.add(CSG_MODEL_INFO_VERTS)).len()).wrapping_add(
                ((view::elements::<8>(result_2.add(CSG_RESULT_VERTS)).len())
                    .wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64),
            ),
        );
        ffi::vector_reserve_3(
            csg_model.add(CSG_MODEL_INFO_TEX_COORDS2),
            (view::elements::<8>(csg_model.add(CSG_MODEL_INFO_VERTS)).len()).wrapping_add(
                ((view::elements::<8>(result_2.add(CSG_RESULT_VERTS)).len())
                    .wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64),
            ),
        );
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 = view::elements::<8>(result_2.add(CSG_RESULT_BARY)).len() as i32;
            while i_2 < len_2 {
                {
                    let bary: Ptr =
                        view::elements::<8>(result_2.add(CSG_RESULT_BARY)).get(i_2 as u64);
                    let result_vert: Ptr =
                        view::elements::<8>(result_2.add(CSG_RESULT_VERTS)).get(i_2 as u64);
                    let vert_id: Ptr =
                        view::elements::<4>(result_2.add(CSG_RESULT_VERT_ID)).get(i_2 as u64);
                    let vert_storage = std::pin::pin!(Storage::<24>::new(None));
                    let vert = vert_storage.create(|dst| {
                        ffi::init_vec3d(dst);
                    });
                    {
                        let mut j: i32 = 0i32;
                        while j < 3i32 {
                            {
                                *ffi::vec3d_at_2(vert, j).cast::<f64>() =
                                    *(array_element::<8>(result_vert, j as isize)).cast::<f64>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    ffi::vector_push_back_3(
                        csg_model.add(CSG_MODEL_INFO_VERTS),
                        ffi::vec3d_at_2(vert, 0i32),
                    );
                    ffi::vector_push_back_3(
                        csg_model.add(CSG_MODEL_INFO_VERTS),
                        ffi::vec3d_at_2(vert, 1i32),
                    );
                    ffi::vector_push_back_3(
                        csg_model.add(CSG_MODEL_INFO_VERTS),
                        ffi::vec3d_at_2(vert, 2i32),
                    );
                    let tex_coord_storage = std::pin::pin!(Storage::<8>::new(None));
                    let tex_coord = tex_coord_storage.create(|dst| {
                        (view::Components::<2>::splat(0.0)).store(dst);
                    });
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 3i32 {
                            {
                                let tri_tex_coord_storage = std::pin::pin!(Storage::<8>::new(None));
                                let tri_tex_coord = tri_tex_coord_storage.create(|dst| {
                                    (view::Components::<2>::splat(0.0)).store(dst);
                                });
                                let vert_index: i32 =
                                    (*(array_element::<4>(vert_id, j_2 as isize)).cast::<i32>())
                                        .wrapping_mul(2i32);
                                {
                                    let mut k: i32 = 0i32;
                                    while k < 2i32 {
                                        {
                                            *(tri_tex_coord
                                                .wrapping_offset((k as isize).wrapping_mul(4)))
                                            .cast::<f32>() =
                                                *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                    .get(vert_index.wrapping_add(k) as u64))
                                                .cast::<f32>();
                                        }
                                        k = k.wrapping_add(1i32);
                                    }
                                }
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    {
                                        let target = tex_coord;
                                        view::Components::<2>::load(target)
                                            .add(view::Components::<2>::load(tmp_5.create(|dst| {
                                                view::Components::<2>::load(tri_tex_coord)
                                                    .mul(view::Components::<2>::splat(
                                                        *(array_element::<8>(bary, j_2 as isize))
                                                            .cast::<f64>()
                                                            as f32,
                                                    ))
                                                    .store(dst);
                                            })))
                                            .store(target)
                                    };
                                }
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    ffi::vector_push_back_14(
                        csg_model.add(CSG_MODEL_INFO_TEX_COORDS),
                        tex_coord.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    );
                    ffi::vector_push_back_14(
                        csg_model.add(CSG_MODEL_INFO_TEX_COORDS),
                        tex_coord.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                    );
                    {
                        let mut j_3: i32 = 0i32;
                        while j_3 < 3i32 {
                            {
                                let tri_tex_coord_2_storage =
                                    std::pin::pin!(Storage::<8>::new(None));
                                let tri_tex_coord_2 = tri_tex_coord_2_storage.create(|dst| {
                                    (view::Components::<2>::splat(0.0)).store(dst);
                                });
                                let vert_index_2: i32 =
                                    (*(array_element::<4>(vert_id, j_3 as isize)).cast::<i32>())
                                        .wrapping_mul(2i32);
                                {
                                    let mut k_2: i32 = 0i32;
                                    while k_2 < 2i32 {
                                        {
                                            *(tri_tex_coord_2
                                                .wrapping_offset((k_2 as isize).wrapping_mul(4)))
                                            .cast::<f32>() = *(view::elements::<4>(
                                                model.add(MODEL_TEX_COORDS2),
                                            )
                                            .get(vert_index_2.wrapping_add(k_2) as u64))
                                            .cast::<f32>();
                                        }
                                        k_2 = k_2.wrapping_add(1i32);
                                    }
                                }
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                    {
                                        let target = tex_coord;
                                        view::Components::<2>::load(target)
                                            .add(view::Components::<2>::load(tmp_6.create(|dst| {
                                                view::Components::<2>::load(tri_tex_coord_2)
                                                    .mul(view::Components::<2>::splat(
                                                        *(array_element::<8>(bary, j_3 as isize))
                                                            .cast::<f64>()
                                                            as f32,
                                                    ))
                                                    .store(dst);
                                            })))
                                            .store(target)
                                    };
                                }
                            }
                            j_3 = j_3.wrapping_add(1i32);
                        }
                    }
                    ffi::vector_push_back_14(
                        csg_model.add(CSG_MODEL_INFO_TEX_COORDS2),
                        tex_coord.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    );
                    ffi::vector_push_back_14(
                        csg_model.add(CSG_MODEL_INFO_TEX_COORDS2),
                        tex_coord.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                    );
                }
                i_2 = i_2.wrapping_add(3i32);
            }
        }
    }
}

// ModelFromCSGModelInfo
pub(crate) unsafe extern "C" fn model_from_csg_model_info(model_info: Ptr) -> i32 {
    unsafe {
        let model_id: i32 = ffi::models_add_model(ffi::models_instance());
        let model: Ptr = ffi::models_get_model(ffi::models_instance(), model_id);
        ffi::vector_resize_6(
            model.add(MODEL_VERTICES),
            view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len(),
        );
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len() as i32;
            while i < len {
                {
                    *(view::elements::<4>(model.add(MODEL_VERTICES)).get(i as u64)).cast::<f32>() =
                        *(view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).get(i as u64))
                            .cast::<f64>() as f32;
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_7(
                model.add(MODEL_TEX_COORDS),
                ((view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len())
                    .wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64),
                tmp.put(0.0f32),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_7(
                model.add(MODEL_TEX_COORDS2),
                ((view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len())
                    .wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64),
                tmp_2.put(0.0f32),
            );
        }
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 =
                view::elements::<4>(model_info.add(CSG_MODEL_INFO_TEX_COORDS)).len() as i32;
            while i_2 < len_2 {
                {
                    *(view::elements::<4>(model.add(MODEL_TEX_COORDS)).get(i_2 as u64))
                        .cast::<f32>() =
                        *(view::elements::<4>(model_info.add(CSG_MODEL_INFO_TEX_COORDS))
                            .get(i_2 as u64))
                        .cast::<f32>();
                    *(view::elements::<4>(model.add(MODEL_TEX_COORDS2)).get(i_2 as u64))
                        .cast::<f32>() =
                        *(view::elements::<4>(model_info.add(CSG_MODEL_INFO_TEX_COORDS2))
                            .get(i_2 as u64))
                        .cast::<f32>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_8(
                model.add(MODEL_FACES),
                view::elements::<4>(model_info.add(CSG_MODEL_INFO_FACES)).len(),
                tmp_3.put(0i32 as u32),
            );
        }
        {
            let mut i_3: i32 = 0i32;
            let len_3: i32 = view::elements::<4>(model_info.add(CSG_MODEL_INFO_FACES)).len() as i32;
            while i_3 < len_3 {
                {
                    *(view::elements::<4>(model.add(MODEL_FACES)).get(i_3 as u64)).cast::<u32>() =
                        *(view::elements::<4>(model_info.add(CSG_MODEL_INFO_FACES)).get(i_3 as u64))
                            .cast::<i32>() as u32;
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        ffi::vector_resize_6(
            model.add(MODEL_NORMALS),
            view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len(),
        );
        ffi::vector_resize_6(
            model.add(MODEL_TANGENTS),
            view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len(),
        );
        ffi::vector_resize_6(
            model.add(MODEL_BITANGENTS),
            view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS)).len(),
        );
        ffi::vector_resize_9(
            model.add(MODEL_FACE_NORMALS),
            (view::elements::<4>(model_info.add(CSG_MODEL_INFO_FACES)).len())
                .wrapping_div(3i32 as u64),
        );
        ffi::model_calc_normals(model);
        ffi::model_calc_tangents(model);
        model_id
    }
}

// CollideObjects
pub(crate) unsafe extern "C" fn collide_objects(
    bw: Ptr,
    model_a: Ptr,
    transform_a: Ptr,
    model_b: Ptr,
    transform_b: Ptr,
    results: Ptr,
) -> bool {
    unsafe {
        // Get transformed and merged meshes
        let shape_storage = std::pin::pin!(Storage::<992>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { drop_shape(base.add(i * 496)) }
                }
            }
            Some(destroy_values)
        }));
        let shape = shape_storage.create(|dst| init_shapes(dst));
        ffi::anonymous_namespace_fill_tri_intersection_shape(model_a, transform_a, shape);
        ffi::anonymous_namespace_fill_tri_intersection_shape(
            model_b,
            transform_b,
            shape.wrapping_add(496),
        );
        // Check triangle neighbors
        if !(ffi::check_shape_valid(
            shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_FACES),
            shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_VERTICES),
        )) {
            {
                crate::logging::Line::new(ERROR, b"__", b"csg.cpp", 1143)
                    .bytes(b"Model is invalid")
                    .newline();
            }
            return false;
        }
        // Use Bullet GIMPACT collision to get candidate triangle pairs
        let cb_storage =
            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_mesh_collision_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_mesh_collision_callback(dst);
        });
        ffi::bullet_world_get_pair_collisions(
            bw,
            shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_COL_OBJ),
            shape.add(TRI_INTERSECTION_SHAPE_COL_OBJ),
            cb,
        );
        // Process triangle intersections to eliminate false positives and get precise intersection segments
        let tri_intersect_info_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
        let tri_intersect_info = tri_intersect_info_storage.create(|dst| {
            ffi::init_vector_17(dst);
        });
        {
            let range1: Ptr = cb.add(MESH_COLLISION_CALLBACK_TRI_PAIRS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::set_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::set_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let tri_pair: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        // Get triangle vertices
                        let tri_storage = std::pin::pin!(Storage::<144>::new(None));
                        let tri = tri_storage.create(|dst| ffi::init_array_vec3d_3_2(dst));
                        let mut tri_index: i32 =
                            (*tri_pair.add(PAIR_FIRST).cast::<i32>()).wrapping_mul(3i32);
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    let vert_index: i32 = (*(view::elements::<4>(
                                        shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_FACES),
                                    )
                                    .get(tri_index.wrapping_add(j) as u64))
                                    .cast::<i32>())
                                    .wrapping_mul(3i32);
                                    {
                                        let mut k: i32 = 0i32;
                                        while k < 3i32 {
                                            {
                                                *(ffi::vec3d_at_2(
                                                    array_element::<24>(tri, j as isize),
                                                    k,
                                                ))
                                                .cast::<f64>() = *(view::elements::<8>(
                                                    shape
                                                        .wrapping_add(496)
                                                        .add(TRI_INTERSECTION_SHAPE_VERTICES),
                                                )
                                                .get(vert_index.wrapping_add(k) as u64))
                                                .cast::<f64>();
                                            }
                                            k = k.wrapping_add(1i32);
                                        }
                                    }
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        tri_index = (*tri_pair.add(PAIR_SECOND).cast::<i32>()).wrapping_mul(3i32);
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 3i32 {
                                {
                                    let vert_index_2: i32 = (*(view::elements::<4>(
                                        shape.add(TRI_INTERSECTION_SHAPE_FACES),
                                    )
                                    .get(tri_index.wrapping_add(j_2) as u64))
                                    .cast::<i32>())
                                    .wrapping_mul(3i32);
                                    {
                                        let mut k_2: i32 = 0i32;
                                        while k_2 < 3i32 {
                                            {
                                                *(ffi::vec3d_at_2(
                                                    array_element::<24>(
                                                        tri.wrapping_add(72),
                                                        j_2 as isize,
                                                    ),
                                                    k_2,
                                                ))
                                                .cast::<f64>() = *(view::elements::<8>(
                                                    shape.add(TRI_INTERSECTION_SHAPE_VERTICES),
                                                )
                                                .get(vert_index_2.wrapping_add(k_2) as u64))
                                                .cast::<f64>();
                                            }
                                            k_2 = k_2.wrapping_add(1i32);
                                        }
                                    }
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                        // Get intersection line
                        let tri_intersect_storage = std::pin::pin!(Storage::<72>::new(None));
                        let tri_intersect = tri_intersect_storage.create(|dst| {
                            ffi::init_tri_intersect(dst);
                        });
                        ffi::anonymous_namespace_get_tri_intersection(tri, tri_intersect);
                        // Add to list
                        if *tri_intersect.add(TRI_INTERSECT_VALID).cast::<bool>() {
                            let info_storage = std::pin::pin!(Storage::<80>::new(None));
                            let info = info_storage.create(|dst| {
                                ffi::init_tri_intersect_info(dst);
                            });
                            ffi::tri_intersect_assign(
                                info.add(TRI_INTERSECT_INFO_TRI_INTERSECT),
                                tri_intersect,
                            );
                            *info.add(TRI_INTERSECT_INFO_TRIS).cast::<i32>() =
                                *tri_pair.add(PAIR_FIRST).cast::<i32>();
                            *info
                                .add(TRI_INTERSECT_INFO_TRIS)
                                .wrapping_add(4)
                                .cast::<i32>() = *tri_pair.add(PAIR_SECOND).cast::<i32>();
                            ffi::vector_push_back_15(tri_intersect_info, info);
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        ffi::anonymous_namespace_merge_tri_intersects(tri_intersect_info);
        let new_faces_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_2(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let new_faces = new_faces_storage.create(|dst| ffi::init_array_vector(dst));
        let new_vertices_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_3(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let new_vertices = new_vertices_storage.create(|dst| ffi::init_array_vector_2(dst));
        let faces_to_remove_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_2(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let faces_to_remove = faces_to_remove_storage.create(|dst| ffi::init_array_vector(dst));
        let new_bary_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_3(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let new_bary = new_bary_storage.create(|dst| ffi::init_array_vector_2(dst));
        let new_vert_tri_points_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_2(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let new_vert_tri_points =
            new_vert_tri_points_storage.create(|dst| ffi::init_array_vector(dst));
        let new_triangle_sides_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_11(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let new_triangle_sides =
            new_triangle_sides_storage.create(|dst| ffi::init_array_vector_3(dst));
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    let output_2_storage = std::pin::pin!(Storage::<48>::new(None));
                    let output_2 = output_2_storage.create(|dst| {
                        zero_bytes(dst, 48);
                    });
                    *output_2
                        .add(TRI_INTERSECT_OUTPUT_FACES_TO_REMOVE)
                        .cast::<Ptr>() = array_element::<24>(faces_to_remove, i as isize);
                    *output_2.add(TRI_INTERSECT_OUTPUT_NEW_FACES).cast::<Ptr>() =
                        array_element::<24>(new_faces, i as isize);
                    *output_2
                        .add(TRI_INTERSECT_OUTPUT_NEW_TRIANGLE_SIDES)
                        .cast::<Ptr>() = array_element::<24>(new_triangle_sides, i as isize);
                    *output_2.add(TRI_INTERSECT_OUTPUT_NEW_BARY).cast::<Ptr>() =
                        array_element::<24>(new_bary, i as isize);
                    *output_2
                        .add(TRI_INTERSECT_OUTPUT_NEW_VERT_TRI_POINTS)
                        .cast::<Ptr>() = array_element::<24>(new_vert_tri_points, i as isize);
                    *output_2
                        .add(TRI_INTERSECT_OUTPUT_NEW_VERTICES)
                        .cast::<Ptr>() = array_element::<24>(new_vertices, i as isize);
                    ffi::anonymous_namespace_get_new_tris(i, tri_intersect_info, shape, output_2);
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Get old faces minus removed ones
        let old_faces_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_2(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let old_faces = old_faces_storage.create(|dst| ffi::init_array_vector(dst));
        let old_vertices_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_3(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let old_vertices = old_vertices_storage.create(|dst| ffi::init_array_vector_2(dst));
        let old_bary_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_3(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let old_bary = old_bary_storage.create(|dst| ffi::init_array_vector_2(dst));
        let old_vert_id_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_2(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let old_vert_id = old_vert_id_storage.create(|dst| ffi::init_array_vector(dst));
        let merge_triangle_sides_storage = std::pin::pin!(Storage::<48>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_vector_11(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let merge_triangle_sides =
            merge_triangle_sides_storage.create(|dst| ffi::init_array_vector_3(dst));
        {
            let mut l: i32 = 0i32;
            while l < 2i32 {
                {
                    ffi::vector_resize_4(
                        array_element::<24>(old_faces, l as isize),
                        view::elements::<4>(
                            (array_element::<496>(shape, l as isize))
                                .add(TRI_INTERSECTION_SHAPE_FACES),
                        )
                        .len(),
                    );
                    {
                        let mut i_2: i32 = 0i32;
                        let len: i32 = view::elements::<4>(
                            (array_element::<496>(shape, l as isize))
                                .add(TRI_INTERSECTION_SHAPE_FACES),
                        )
                        .len() as i32;
                        while i_2 < len {
                            {
                                *(view::elements::<4>(array_element::<24>(
                                    old_faces, l as isize,
                                ))
                                .get(i_2 as u64))
                                .cast::<i32>() = *(view::elements::<4>(
                                    (array_element::<496>(shape, l as isize))
                                        .add(TRI_INTERSECTION_SHAPE_FACES),
                                )
                                .get(i_2 as u64))
                                .cast::<i32>();
                            }
                            i_2 = i_2.wrapping_add(1i32);
                        }
                    }
                    // Remove old intersecting faces
                    {
                        let mut i_3: i32 = (view::elements::<4>(array_element::<24>(
                            faces_to_remove,
                            1i32.wrapping_sub(l) as isize,
                        ))
                        .len())
                        .wrapping_sub(1i32 as u64)
                            as i32;
                        while i_3 >= 0i32 {
                            {
                                let index: i32 = (*(view::elements::<4>(array_element::<24>(
                                    faces_to_remove,
                                    1i32.wrapping_sub(l) as isize,
                                ))
                                .get(i_3 as u64))
                                .cast::<i32>())
                                .wrapping_mul(3i32);
                                let last_index: i32 = (view::elements::<4>(array_element::<24>(
                                    old_faces, l as isize,
                                ))
                                .len())
                                .wrapping_sub(3i32 as u64)
                                    as i32;
                                {
                                    let mut j_3: i32 = 0i32;
                                    while j_3 < 3i32 {
                                        {
                                            *(view::elements::<4>(array_element::<24>(
                                                old_faces, l as isize,
                                            ))
                                            .get(index.wrapping_add(j_3) as u64))
                                            .cast::<i32>() = *(view::elements::<4>(
                                                array_element::<24>(old_faces, l as isize),
                                            )
                                            .get(last_index.wrapping_add(j_3) as u64))
                                            .cast::<i32>();
                                        }
                                        j_3 = j_3.wrapping_add(1i32);
                                    }
                                }
                                ffi::vector_resize_4(
                                    array_element::<24>(old_faces, l as isize),
                                    (view::elements::<4>(array_element::<24>(
                                        old_faces, l as isize,
                                    ))
                                    .len())
                                    .wrapping_sub(3i32 as u64),
                                );
                            }
                            i_3 = i_3.wrapping_sub(1i32);
                        }
                    }
                    ffi::vector_assign(
                        array_element::<24>(old_vertices, l as isize),
                        (array_element::<496>(shape, l as isize))
                            .add(TRI_INTERSECTION_SHAPE_VERTICES),
                    );
                    {
                        let mut i_4: i32 = 0i32;
                        let len_2: i32 = view::elements::<8>(array_element::<24>(
                            old_vertices,
                            l as isize,
                        ))
                        .len() as i32;
                        while i_4 < len_2 {
                            {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        array_element::<24>(old_vert_id, l as isize),
                                        tmp_2.put(i_4.wrapping_div(3i32)),
                                    );
                                }
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        array_element::<24>(old_vert_id, l as isize),
                                        tmp_3.put(i_4.wrapping_div(3i32)),
                                    );
                                }
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        array_element::<24>(old_vert_id, l as isize),
                                        tmp_4.put(i_4.wrapping_div(3i32)),
                                    );
                                }
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::vector_push_back_16(
                                        array_element::<24>(old_bary, l as isize),
                                        tmp_5.put(1.0f64),
                                    );
                                }
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::vector_push_back_16(
                                        array_element::<24>(old_bary, l as isize),
                                        tmp_6.put(0.0f64),
                                    );
                                }
                                {
                                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::vector_push_back_16(
                                        array_element::<24>(old_bary, l as isize),
                                        tmp_7.put(0.0f64),
                                    );
                                }
                            }
                            i_4 = i_4.wrapping_add(3i32);
                        }
                    }
                    // Add new faces and vertices
                    {
                        let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_resize_10(
                            array_element::<24>(merge_triangle_sides, l as isize),
                            (view::elements::<4>(array_element::<24>(old_faces, l as isize)).len())
                                .wrapping_div(3i32 as u64),
                            tmp_8.put(UNKNOWN),
                        );
                    }
                    {
                        let mut i_5: i32 = 0i32;
                        let len_3: i32 = view::elements::<4>(array_element::<24>(
                            new_faces,
                            1i32.wrapping_sub(l) as isize,
                        ))
                        .len() as i32;
                        while i_5 < len_3 {
                            {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        array_element::<24>(old_faces, l as isize),
                                        tmp_9.put(
                                            (*(view::elements::<4>(array_element::<24>(
                                                new_faces,
                                                1i32.wrapping_sub(l) as isize,
                                            ))
                                            .get(i_5 as u64))
                                            .cast::<i32>()
                                                as u64)
                                                .wrapping_add(
                                                    (view::elements::<8>(array_element::<24>(
                                                        old_vertices,
                                                        l as isize,
                                                    ))
                                                    .len())
                                                    .wrapping_div(3i32 as u64),
                                                )
                                                as i32,
                                        ),
                                    );
                                }
                            }
                            i_5 = i_5.wrapping_add(1i32);
                        }
                    }
                    {
                        let mut i_6: i32 = 0i32;
                        let len_4: i32 = view::elements::<4>(array_element::<24>(
                            new_triangle_sides,
                            1i32.wrapping_sub(l) as isize,
                        ))
                        .len() as i32;
                        while i_6 < len_4 {
                            {
                                ffi::vector_push_back_11(
                                    array_element::<24>(merge_triangle_sides, l as isize),
                                    view::elements::<4>(array_element::<24>(
                                        new_triangle_sides,
                                        1i32.wrapping_sub(l) as isize,
                                    ))
                                    .get(i_6 as u64),
                                );
                            }
                            i_6 = i_6.wrapping_add(1i32);
                        }
                    }
                    {
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_14.create(|dst| {
                            ffi::vector_insert(
                                dst,
                                array_element::<24>(old_vertices, l as isize),
                                tmp_11.create(|dst| {
                                    ffi::init_normal_iterator(
                                        dst,
                                        tmp_10.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(array_element::<24>(
                                                    old_vertices,
                                                    l as isize,
                                                ))
                                                .last,
                                            );
                                        }),
                                    );
                                }),
                                tmp_12.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(array_element::<24>(
                                            new_vertices,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .first,
                                    );
                                }),
                                tmp_13.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(array_element::<24>(
                                            new_vertices,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .last,
                                    );
                                }),
                            );
                        });
                    }
                    {
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_19.create(|dst| {
                            ffi::vector_insert(
                                dst,
                                array_element::<24>(old_bary, l as isize),
                                tmp_16.create(|dst| {
                                    ffi::init_normal_iterator(
                                        dst,
                                        tmp_15.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(array_element::<24>(
                                                    old_bary, l as isize,
                                                ))
                                                .last,
                                            );
                                        }),
                                    );
                                }),
                                tmp_17.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(array_element::<24>(
                                            new_bary,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .first,
                                    );
                                }),
                                tmp_18.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(array_element::<24>(
                                            new_bary,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .last,
                                    );
                                }),
                            );
                        });
                    }
                    {
                        let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_24.create(|dst| {
                            ffi::vector_insert_2(
                                dst,
                                array_element::<24>(old_vert_id, l as isize),
                                tmp_21.create(|dst| {
                                    ffi::init_normal_iterator_2(
                                        dst,
                                        tmp_20.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(array_element::<24>(
                                                    old_vert_id,
                                                    l as isize,
                                                ))
                                                .last,
                                            );
                                        }),
                                    );
                                }),
                                tmp_22.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(array_element::<24>(
                                            new_vert_tri_points,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .first,
                                    );
                                }),
                                tmp_23.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(array_element::<24>(
                                            new_vert_tri_points,
                                            1i32.wrapping_sub(l) as isize,
                                        ))
                                        .last,
                                    );
                                }),
                            );
                        });
                    }
                    // Flood fill triangle sides
                    // -- merge overlapping verts
                    let merged_faces_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let merged_faces = merged_faces_storage.create(|dst| {
                        ffi::init_vector_4(dst, array_element::<24>(old_faces, l as isize));
                    });
                    ffi::anonymous_namespace_merge_double_verts(
                        array_element::<24>(old_vertices, l as isize),
                        merged_faces,
                        false,
                    );
                    let tri_neighbor_info_storage =
                        std::pin::pin!(Storage::<72>::new(Some(ffi::drop_tri_neighbor_info)));
                    let tri_neighbor_info = tri_neighbor_info_storage.create(|dst| {
                        ffi::init_tri_neighbor_info(dst);
                    });
                    ffi::anonymous_namespace_get_tri_neighbors(
                        merged_faces,
                        (array_element::<496>(shape, l as isize))
                            .add(TRI_INTERSECTION_SHAPE_VERTICES),
                        tri_neighbor_info,
                        false,
                    );
                    let tri_queue_storage =
                        std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
                    let tri_queue = tri_queue_storage.create(|dst| {
                        ffi::init_queue(dst);
                    });
                    {
                        let mut i_7: i32 = 0i32;
                        let len_5: i32 = view::elements::<4>(array_element::<24>(
                            merge_triangle_sides,
                            l as isize,
                        ))
                        .len() as i32;
                        while i_7 < len_5 {
                            {
                                if (*(view::elements::<4>(array_element::<24>(
                                    merge_triangle_sides,
                                    l as isize,
                                ))
                                .get(i_7 as u64))
                                .cast::<u32>() as i32)
                                    != (UNKNOWN as i32)
                                {
                                    ffi::queue_push(tri_queue, (&raw mut i_7).cast::<u8>());
                                }
                            }
                            i_7 = i_7.wrapping_add(1i32);
                        }
                    }
                    while !ffi::queue_empty(tri_queue) {
                        let tri_2: i32 = *ffi::queue_front(tri_queue).cast::<i32>();
                        {
                            let mut i_8: i32 = 0i32;
                            while i_8
                                < *(view::elements::<4>(
                                    tri_neighbor_info.add(TRI_NEIGHBOR_INFO_NUM_TRI_NEIGHBORS),
                                )
                                .get(tri_2 as u64))
                                .cast::<i32>()
                            {
                                {
                                    let mut neighbor: i32 = *((view::elements::<8>(
                                        tri_neighbor_info.add(TRI_NEIGHBOR_INFO_TRI_NEIGHBORS),
                                    )
                                    .get(
                                        (*(view::elements::<4>(
                                            tri_neighbor_info
                                                .add(TRI_NEIGHBOR_INFO_TRI_NEIGHBOR_INDEX),
                                        )
                                        .get(tri_2 as u64))
                                        .cast::<i32>())
                                        .wrapping_add(i_8)
                                            as u64,
                                    ))
                                    .add(PAIR_SECOND))
                                    .cast::<i32>();
                                    if (*(view::elements::<4>(array_element::<24>(
                                        merge_triangle_sides,
                                        l as isize,
                                    ))
                                    .get(neighbor as u64))
                                    .cast::<u32>() as i32)
                                        == (UNKNOWN as i32)
                                    {
                                        *(view::elements::<4>(array_element::<24>(
                                            merge_triangle_sides,
                                            l as isize,
                                        ))
                                        .get(neighbor as u64))
                                        .cast::<u32>() = *(view::elements::<4>(
                                            array_element::<24>(merge_triangle_sides, l as isize),
                                        )
                                        .get(tri_2 as u64))
                                        .cast::<u32>();
                                        ffi::queue_push(
                                            tri_queue,
                                            (&raw mut neighbor).cast::<u8>(),
                                        );
                                    }
                                }
                                i_8 = i_8.wrapping_add(1i32);
                            }
                        }
                        ffi::queue_pop(tri_queue);
                    }
                }
                l = l.wrapping_add(1i32);
            }
        }
        if !(ffi::check_shape_valid(
            shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_FACES),
            shape.wrapping_add(496).add(TRI_INTERSECTION_SHAPE_VERTICES),
        )) {
            {
                crate::logging::Line::new(ERROR, b"__", b"csg.cpp", 1268)
                    .bytes(b"Model is invalid")
                    .newline();
            }
            return false;
        }
        {
            let mut which_model: i32 = 0i32;
            while which_model < 2i32 {
                {
                    {
                        let mut which_side: i32 = 0i32;
                        while which_side < 2i32 {
                            {
                                let mut side: u32 = 0u32;
                                {
                                    match which_side {
                                        0i32 => {
                                            side = INSIDE;
                                        }
                                        1i32 => {
                                            side = OUTSIDE;
                                        }
                                        _ => {
                                            unreachable!("unhandled CSG side");
                                        }
                                    }
                                }
                                let sides: Ptr =
                                    array_element::<24>(merge_triangle_sides, which_model as isize);
                                let vertices_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                                let vertices = vertices_storage.create(|dst| {
                                    ffi::init_vector_18(dst);
                                });
                                let indices_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                let indices = indices_storage.create(|dst| {
                                    ffi::init_vector_8(dst);
                                });
                                let bary_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                                let bary = bary_storage.create(|dst| {
                                    ffi::init_vector_18(dst);
                                });
                                let vert_id_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                let vert_id = vert_id_storage.create(|dst| {
                                    ffi::init_vector_8(dst);
                                });
                                {
                                    let mut i_9: i32 = 0i32;
                                    let mut side_index: i32 = 0i32;
                                    let len_6: i32 = view::elements::<4>(array_element::<24>(
                                        old_faces,
                                        which_model as isize,
                                    ))
                                    .len()
                                        as i32;
                                    while i_9 < len_6 {
                                        {
                                            if (*(view::elements::<4>(sides).get(side_index as u64))
                                                .cast::<u32>()
                                                as i32)
                                                == (side as i32)
                                            {
                                                {
                                                    let mut j_4: i32 = 0i32;
                                                    while j_4 < 3i32 {
                                                        {
                                                            let vert_index_3:i32=(*(view::elements::<4>(array_element::<24>(old_faces, which_model as isize)).get(i_9.wrapping_add(j_4) as u64)).cast::<i32>()).wrapping_mul(3i32);
                                                            {
                                                                let tmp_26 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                ffi::vector_push_back_4(
                                                                    indices,
                                                                    tmp_26.put(
                                                                        (view::elements::<8>(
                                                                            vertices,
                                                                        )
                                                                        .len())
                                                                        .wrapping_div(3i32 as u64)
                                                                            as i32,
                                                                    ),
                                                                );
                                                            }
                                                            {
                                                                let mut j_5: i32 = 0i32;
                                                                while j_5 < 3i32 {
                                                                    {
                                                                        ffi::vector_push_back_3(
                                                                            vertices,
                                                                            view::elements::<8>(
                                                                                array_element::<24>(
                                                                                    old_vertices,
                                                                                    which_model
                                                                                        as isize,
                                                                                ),
                                                                            )
                                                                            .get(
                                                                                vert_index_3
                                                                                    .wrapping_add(
                                                                                        j_5,
                                                                                    )
                                                                                    as u64,
                                                                            ),
                                                                        );
                                                                        ffi::vector_push_back_3(
                                                                            bary,
                                                                            view::elements::<8>(
                                                                                array_element::<24>(
                                                                                    old_bary,
                                                                                    which_model
                                                                                        as isize,
                                                                                ),
                                                                            )
                                                                            .get(
                                                                                vert_index_3
                                                                                    .wrapping_add(
                                                                                        j_5,
                                                                                    )
                                                                                    as u64,
                                                                            ),
                                                                        );
                                                                        ffi::vector_push_back_6(
                                                                            vert_id,
                                                                            view::elements::<4>(
                                                                                array_element::<24>(
                                                                                    old_vert_id,
                                                                                    which_model
                                                                                        as isize,
                                                                                ),
                                                                            )
                                                                            .get(
                                                                                vert_index_3
                                                                                    .wrapping_add(
                                                                                        j_5,
                                                                                    )
                                                                                    as u64,
                                                                            ),
                                                                        );
                                                                    }
                                                                    j_5 = j_5.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                        j_4 = j_4.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            {
                                                i_9 = i_9.wrapping_add(3i32);
                                                i_9
                                            };
                                            {
                                                side_index = side_index.wrapping_add(1i32);
                                                side_index
                                            }
                                        };
                                    }
                                }
                                ffi::vector_assign(
                                    (array_element::<96>(
                                        array_element::<192>(
                                            results.add(CSG_RESULT_COMBINED_RESULT),
                                            which_model as isize,
                                        ),
                                        which_side as isize,
                                    ))
                                    .add(CSG_RESULT_VERTS),
                                    vertices,
                                );
                                ffi::vector_assign(
                                    (array_element::<96>(
                                        array_element::<192>(
                                            results.add(CSG_RESULT_COMBINED_RESULT),
                                            which_model as isize,
                                        ),
                                        which_side as isize,
                                    ))
                                    .add(CSG_RESULT_BARY),
                                    bary,
                                );
                                ffi::vector_assign_2(
                                    (array_element::<96>(
                                        array_element::<192>(
                                            results.add(CSG_RESULT_COMBINED_RESULT),
                                            which_model as isize,
                                        ),
                                        which_side as isize,
                                    ))
                                    .add(CSG_RESULT_VERT_ID),
                                    vert_id,
                                );
                                ffi::vector_assign_2(
                                    (array_element::<96>(
                                        array_element::<192>(
                                            results.add(CSG_RESULT_COMBINED_RESULT),
                                            which_model as isize,
                                        ),
                                        which_side as isize,
                                    ))
                                    .add(CSG_RESULT_INDICES),
                                    indices,
                                );
                            }
                            which_side = which_side.wrapping_add(1i32);
                        }
                    }
                }
                which_model = which_model.wrapping_add(1i32);
            }
        }
        true
    }
}

// MultiplyMat4Vec3D
pub(crate) unsafe extern "C" fn multiply_mat4_vec3_d(mat: Ptr, vec: Ptr) {
    unsafe {
        let new_vec_storage = std::pin::pin!(Storage::<24>::new(None));
        let new_vec = new_vec_storage.zeroed();
        let mat_e: Ptr = mat.add(MAT4_ENTRIES);
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    *(array_element::<8>(new_vec, i as isize)).cast::<f64>() =
                        ((((*(array_element::<4>(mat_e, 0i32.wrapping_add(i) as isize))
                            .cast::<f32>() as f64)
                            * *vec.cast::<f64>())
                            + ((*(array_element::<4>(mat_e, 4i32.wrapping_add(i) as isize))
                                .cast::<f32>() as f64)
                                * *vec.wrapping_add(8).cast::<f64>()))
                            + ((*(array_element::<4>(mat_e, 8i32.wrapping_add(i) as isize))
                                .cast::<f32>() as f64)
                                * *vec.wrapping_add(16).cast::<f64>()))
                            + (*(array_element::<4>(mat_e, 12i32.wrapping_add(i) as isize))
                                .cast::<f32>() as f64);
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 3i32 {
                {
                    *(array_element::<8>(vec, i_2 as isize)).cast::<f64>() =
                        *(array_element::<8>(new_vec, i_2 as isize)).cast::<f64>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
    }
}

pub(crate) unsafe fn swap_coordinates(left: Ptr, right: Ptr) {
    unsafe {
        std::ptr::swap(left.cast::<f64>(), right.cast::<f64>());
    }
}
