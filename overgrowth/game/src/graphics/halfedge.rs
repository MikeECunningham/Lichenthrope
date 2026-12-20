//! Graphics/halfedge from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: halfedge.cpp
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
#[path = "bindings/halfedge.rs"]
mod ffi;
pub(crate) mod cost;
use crate::{Ptr, Storage, array_element, copy_bytes, view, zero_bytes};

const HALF_EDGE_NODE_EDGE: usize = 0;
const HALF_EDGE_ERR: usize = 16;
const HALF_EDGE_VERT: usize = 0;
const HALF_EDGE_VALID: usize = 52;
const HALF_EDGE_HANDLE: usize = 56;
const HALF_EDGE_NEXT: usize = 32;
const HALF_EDGE_TWIN: usize = 24;
const HALF_EDGE_PREV: usize = 40;
const HALF_EDGE_TEX: usize = 8;
const PARENT_RECORD_WEIGHT: usize = 4;
const HALF_EDGE_POS: usize = 20;
const SIMPLIFY_MODEL_VERT_INDICES: usize = 48;
const SIMPLIFY_MODEL_TEX_INDICES: usize = 72;
const HALF_EDGE_ID: usize = 48;
const EDGE_SORTABLE_VERTS: usize = 0;
const VERT_SORTABLE_VERT: usize = 0;

// operator<
pub(crate) unsafe extern "C" fn less(a: Ptr, b: Ptr) -> bool {
    unsafe {
        *((*a.add(HALF_EDGE_NODE_EDGE).cast::<Ptr>()).add(HALF_EDGE_ERR)).cast::<f32>()
            < *((*b.add(HALF_EDGE_NODE_EDGE).cast::<Ptr>()).add(HALF_EDGE_ERR)).cast::<f32>()
    }
}

// HalfEdgePairFind

// Sort half edges with sorted vert lists, so pairs end up next to one another
// Warning: This might not swap the contents fully enough for general use.
pub(crate) unsafe extern "C" fn half_edge_pair_find(a: Ptr, b: Ptr) -> bool {
    unsafe {
        let vert_a_storage = std::pin::pin!(Storage::<8>::new(None));
        let vert_a = vert_a_storage.zeroed();
        let vert_b_storage = std::pin::pin!(Storage::<8>::new(None));
        let vert_b = vert_b_storage.zeroed();
        *vert_a.cast::<i32>() = *a.add(HALF_EDGE_VERT).cast::<i32>();
        *vert_a.wrapping_add(4).cast::<i32>() =
            *a.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>();
        *vert_b.cast::<i32>() = *b.add(HALF_EDGE_VERT).cast::<i32>();
        *vert_b.wrapping_add(4).cast::<i32>() =
            *b.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>();
        if *vert_a.cast::<i32>() > *vert_a.wrapping_add(4).cast::<i32>() {
            ffi::std_swap(vert_a, vert_a.wrapping_add(4));
        }
        if *vert_b.cast::<i32>() > *vert_b.wrapping_add(4).cast::<i32>() {
            ffi::std_swap(vert_b, vert_b.wrapping_add(4));
        }
        if *vert_a.cast::<i32>() == *vert_b.cast::<i32>() {
            *vert_a.wrapping_add(4).cast::<i32>() < *vert_b.wrapping_add(4).cast::<i32>()
        } else {
            *vert_a.cast::<i32>() < *vert_b.cast::<i32>()
        }
    }
}

// CollapseHalfEdge
pub(crate) unsafe extern "C" fn collapse_half_edge(heap: Ptr, edge: Ptr) {
    unsafe {
        *edge.add(HALF_EDGE_VALID).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            tmp_2.create(|dst| {
                ffi::multiset_erase(
                    dst,
                    heap,
                    tmp.create(|dst| {
                        copy_bytes(edge.add(HALF_EDGE_HANDLE), dst, 8);
                    }),
                );
            });
        }
        *((*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_VALID)).cast::<bool>() = false;
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            tmp_4.create(|dst| {
                ffi::multiset_erase(
                    dst,
                    heap,
                    tmp_3.create(|dst| {
                        copy_bytes(
                            (*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_HANDLE),
                            dst,
                            8,
                        );
                    }),
                );
            });
        }
        if !(*((*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>())
            .is_null()
        {
            *((*((*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>())
                .add(HALF_EDGE_TWIN))
            .cast::<Ptr>() =
                *((*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>();
        }
        *((*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_VALID)).cast::<bool>() = false;
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            tmp_6.create(|dst| {
                ffi::multiset_erase(
                    dst,
                    heap,
                    tmp_5.create(|dst| {
                        copy_bytes(
                            (*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_HANDLE),
                            dst,
                            8,
                        );
                    }),
                );
            });
        }
        if !(*((*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>())
            .is_null()
        {
            *((*((*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>())
                .add(HALF_EDGE_TWIN))
            .cast::<Ptr>() =
                *((*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_TWIN)).cast::<Ptr>();
        }
    }
}

// CollapseVertPositions
pub(crate) unsafe extern "C" fn collapse_vert_positions(verts: Ptr, edge: Ptr, pos: f32) {
    unsafe {
        let vert_index_storage = std::pin::pin!(Storage::<8>::new(None));
        let vert_index = vert_index_storage.zeroed();
        {
            let mut j: i32 = 0i32;
            while j < 2i32 {
                {
                    *(array_element::<4>(vert_index, j as isize)).cast::<i32>() =
                        (*(array_element::<4>(edge, j as isize)).cast::<i32>()).wrapping_mul(3i32);
                }
                j = j.wrapping_add(1i32);
            }
        }
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    let mid: f32 = (*(view::elements::<4>(verts)
                        .get((*vert_index.cast::<i32>()).wrapping_add(i) as u64))
                    .cast::<f32>()
                        * (1.0f32 - pos))
                        + (*(view::elements::<4>(verts).get(
                            (*vert_index.wrapping_add(4).cast::<i32>()).wrapping_add(i) as u64,
                        ))
                        .cast::<f32>()
                            * pos);
                    *(view::elements::<4>(verts)
                        .get((*vert_index.cast::<i32>()).wrapping_add(i) as u64))
                    .cast::<f32>() = mid;
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// CollapseTexPositions
pub(crate) unsafe extern "C" fn collapse_tex_positions(tex: Ptr, edge: Ptr, pos: f32) {
    unsafe {
        let tex_index_storage = std::pin::pin!(Storage::<8>::new(None));
        let tex_index = tex_index_storage.zeroed();
        {
            let mut j: i32 = 0i32;
            while j < 2i32 {
                {
                    *(array_element::<4>(tex_index, j as isize)).cast::<i32>() =
                        (*(array_element::<4>(edge, j as isize)).cast::<i32>()).wrapping_mul(2i32);
                }
                j = j.wrapping_add(1i32);
            }
        }
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    let mid: f32 = (*(view::elements::<4>(tex)
                        .get((*tex_index.cast::<i32>()).wrapping_add(i) as u64))
                    .cast::<f32>()
                        * (1.0f32 - pos))
                        + (*(view::elements::<4>(tex).get(
                            (*tex_index.wrapping_add(4).cast::<i32>()).wrapping_add(i) as u64,
                        ))
                        .cast::<f32>()
                            * pos);
                    *(view::elements::<4>(tex)
                        .get((*tex_index.cast::<i32>()).wrapping_add(i) as u64))
                    .cast::<f32>() = mid;
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// GetNumTexCoords
pub(crate) unsafe extern "C" fn get_num_tex_coords(edge: Ptr, which: i32) -> i32 {
    unsafe {
        let tex_ids_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let tex_ids = tex_ids_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let mut spin_edge: Ptr = edge;
        if which == 0i32 {
            'cycle_1: loop {
                {
                    let tmp = std::pin::pin!(Storage::<16>::new(None));
                    tmp.create(|dst| {
                        ffi::set_insert(dst, tex_ids, spin_edge.add(HALF_EDGE_TEX));
                    });
                }
                spin_edge = *spin_edge.add(HALF_EDGE_PREV).cast::<Ptr>();
                if (*spin_edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).is_null() {
                    break 'cycle_1;
                }
                spin_edge = *spin_edge.add(HALF_EDGE_TWIN).cast::<Ptr>();
                if spin_edge == edge {
                    break 'cycle_1;
                }
            }
        } else {
            'cycle_2: loop {
                {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_2.create(|dst| {
                        ffi::set_insert(dst, tex_ids, spin_edge.add(HALF_EDGE_TEX).wrapping_add(4));
                    });
                }
                spin_edge = *spin_edge.add(HALF_EDGE_NEXT).cast::<Ptr>();
                if (*spin_edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).is_null() {
                    break 'cycle_2;
                }
                spin_edge = *spin_edge.add(HALF_EDGE_TWIN).cast::<Ptr>();
                if spin_edge == edge {
                    break 'cycle_2;
                }
            }
        }
        ffi::set_size(tex_ids) as i32
    }
}

// CollapseParentRecord
pub(crate) unsafe extern "C" fn collapse_parent_record(a: Ptr, b: Ptr, weight: f32) {
    unsafe {
        if a == b {
            return;
        }
        {
            let range1: Ptr = a;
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
                    let pr: Ptr = ffi::list_iterator_star(begin1);
                    {
                        {
                            let place = pr.add(PARENT_RECORD_WEIGHT);
                            *place.cast::<f32>() = *place.cast::<f32>() * (1.0f32 - weight);
                        };
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        {
            let range1_2: Ptr = b;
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
                    let pr_2: Ptr = ffi::list_iterator_star(begin1_2);
                    {
                        {
                            let place = pr_2.add(PARENT_RECORD_WEIGHT);
                            *place.cast::<f32>() = *place.cast::<f32>() * weight;
                        };
                    }
                }
                ffi::list_iterator_next(begin1_2);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::list_splice(
                a,
                tmp_2.create(|dst| {
                    ffi::init_list_const_iterator(
                        dst,
                        tmp.create(|dst| {
                            ffi::list_end(dst, a);
                        }),
                    );
                }),
                b,
            );
        }
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, a);
            });
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_3.create(|dst| {
                        ffi::list_end(dst, a);
                    }),
                )
            } {
                {}
                ffi::list_iterator_next(iter);
            }
        }
    }
}

// CollapseEdge
pub(crate) unsafe extern "C" fn collapse_edge(
    heap: Ptr,
    edge: Ptr,
    vertices: Ptr,
    tex_coords: Ptr,
    quadrics: Ptr,
    vert_parents: Ptr,
    tex_parents: Ptr,
    vert_edges: Ptr,
    tex_edges: Ptr,
    include_tex: bool,
) {
    unsafe {
        ffi::tmat4x4_add_assign(
            view::elements::<64>(quadrics).get(*edge.add(HALF_EDGE_VERT).cast::<i32>() as u64),
            view::elements::<64>(quadrics)
                .get(*edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>() as u64),
        );
        let _c: i32 = 0i32;
        ffi::collapse_parent_record(
            view::elements::<24>(vert_parents).get(*edge.add(HALF_EDGE_VERT).cast::<i32>() as u64),
            view::elements::<24>(vert_parents)
                .get(*edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>() as u64),
            *edge.add(HALF_EDGE_POS).cast::<f32>(),
        );
        ffi::collapse_vert_positions(
            vertices,
            edge.add(HALF_EDGE_VERT),
            *edge.add(HALF_EDGE_POS).cast::<f32>(),
        );
        let vert_edge_set_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let vert_edge_set = vert_edge_set_storage.create(|dst| {
            ffi::init_set_2(
                dst,
                view::elements::<48>(vert_edges)
                    .get(*edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>() as u64),
            );
        });
        {
            let range1: Ptr = vert_edge_set;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::set_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::set_end(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                'body_1: {
                    let mut change_edge: Ptr =
                        *ffi::rb_tree_const_iterator_star(begin1).cast::<Ptr>();
                    {
                        if (change_edge == edge)
                            || !(*change_edge.add(HALF_EDGE_VALID).cast::<bool>())
                        {
                            break 'body_1;
                        }
                        if *change_edge.add(HALF_EDGE_VERT).cast::<i32>()
                            == *edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>()
                        {
                            *change_edge.add(HALF_EDGE_VERT).cast::<i32>() =
                                *edge.add(HALF_EDGE_VERT).cast::<i32>();
                        }
                        if *change_edge
                            .add(HALF_EDGE_VERT)
                            .wrapping_add(4)
                            .cast::<i32>()
                            == *edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>()
                        {
                            *change_edge
                                .add(HALF_EDGE_VERT)
                                .wrapping_add(4)
                                .cast::<i32>() = *edge.add(HALF_EDGE_VERT).cast::<i32>();
                        }
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            tmp.create(|dst| {
                                ffi::set_insert_2(
                                    dst,
                                    view::elements::<48>(vert_edges)
                                        .get(*edge.add(HALF_EDGE_VERT).cast::<i32>() as u64),
                                    (&raw mut change_edge).cast::<u8>(),
                                );
                            });
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        ffi::set_clear(vert_edge_set);
        if include_tex {
            ffi::collapse_parent_record(
                view::elements::<24>(tex_parents)
                    .get(*edge.add(HALF_EDGE_TEX).cast::<i32>() as u64),
                view::elements::<24>(tex_parents)
                    .get(*edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>() as u64),
                *edge.add(HALF_EDGE_POS).cast::<f32>(),
            );
            ffi::collapse_tex_positions(
                tex_coords,
                edge.add(HALF_EDGE_TEX),
                *edge.add(HALF_EDGE_POS).cast::<f32>(),
            );
            let tex_edge_set_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
            let tex_edge_set = tex_edge_set_storage.create(|dst| {
                ffi::init_set_2(
                    dst,
                    view::elements::<48>(tex_edges)
                        .get(*edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>() as u64),
                );
            });
            {
                let range2: Ptr = tex_edge_set;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::set_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::set_end(dst, range2);
                });
                while ffi::std_different_2(begin2, end2) {
                    'body_2: {
                        let mut change_edge_2: Ptr =
                            *ffi::rb_tree_const_iterator_star(begin2).cast::<Ptr>();
                        {
                            if (change_edge_2 == edge)
                                || !(*change_edge_2.add(HALF_EDGE_VALID).cast::<bool>())
                            {
                                break 'body_2;
                            }
                            if *change_edge_2.add(HALF_EDGE_TEX).cast::<i32>()
                                == *edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>()
                            {
                                *change_edge_2.add(HALF_EDGE_TEX).cast::<i32>() =
                                    *edge.add(HALF_EDGE_TEX).cast::<i32>();
                            }
                            if *change_edge_2
                                .add(HALF_EDGE_TEX)
                                .wrapping_add(4)
                                .cast::<i32>()
                                == *edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>()
                            {
                                *change_edge_2
                                    .add(HALF_EDGE_TEX)
                                    .wrapping_add(4)
                                    .cast::<i32>() = *edge.add(HALF_EDGE_TEX).cast::<i32>();
                            }
                            {
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::set_insert_2(
                                        dst,
                                        view::elements::<48>(tex_edges)
                                            .get(*edge.add(HALF_EDGE_TEX).cast::<i32>() as u64),
                                        (&raw mut change_edge_2).cast::<u8>(),
                                    );
                                });
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next(begin2);
                }
            }
            ffi::set_clear(tex_edge_set);
            if !(*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).is_null()
                && ((*edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>()
                    != *((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_TEX))
                        .cast::<i32>())
                    && (*edge.add(HALF_EDGE_TEX).cast::<i32>()
                        != *(((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_TEX))
                            .wrapping_add(4))
                        .cast::<i32>()))
            {
                let rev_tex_storage = std::pin::pin!(Storage::<8>::new(None));
                let rev_tex = rev_tex_storage.zeroed();
                *rev_tex.cast::<i32>() = *(((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>())
                    .add(HALF_EDGE_TEX))
                .wrapping_add(4))
                .cast::<i32>();
                *rev_tex.wrapping_add(4).cast::<i32>() =
                    *((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_TEX)).cast::<i32>();
                ffi::collapse_tex_positions(
                    tex_coords,
                    rev_tex,
                    *edge.add(HALF_EDGE_POS).cast::<f32>(),
                );
                ffi::collapse_parent_record(
                    view::elements::<24>(tex_parents).get(*rev_tex.cast::<i32>() as u64),
                    view::elements::<24>(tex_parents)
                        .get(*rev_tex.wrapping_add(4).cast::<i32>() as u64),
                    *edge.add(HALF_EDGE_POS).cast::<f32>(),
                );
                let tex_edge_set_2_storage =
                    std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
                let tex_edge_set_2 = tex_edge_set_2_storage.create(|dst| {
                    ffi::init_set_2(
                        dst,
                        view::elements::<48>(tex_edges)
                            .get(*rev_tex.wrapping_add(4).cast::<i32>() as u64),
                    );
                });
                {
                    let range3: Ptr = tex_edge_set_2;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::set_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::set_end(dst, range3);
                    });
                    while ffi::std_different_2(begin3, end3) {
                        'body_3: {
                            let mut change_edge_3: Ptr =
                                *ffi::rb_tree_const_iterator_star(begin3).cast::<Ptr>();
                            {
                                if (change_edge_3 == edge)
                                    || !(*change_edge_3.add(HALF_EDGE_VALID).cast::<bool>())
                                {
                                    break 'body_3;
                                }
                                if *change_edge_3.add(HALF_EDGE_TEX).cast::<i32>()
                                    == *rev_tex.wrapping_add(4).cast::<i32>()
                                {
                                    *change_edge_3.add(HALF_EDGE_TEX).cast::<i32>() =
                                        *rev_tex.cast::<i32>();
                                }
                                if *change_edge_3
                                    .add(HALF_EDGE_TEX)
                                    .wrapping_add(4)
                                    .cast::<i32>()
                                    == *rev_tex.wrapping_add(4).cast::<i32>()
                                {
                                    *change_edge_3
                                        .add(HALF_EDGE_TEX)
                                        .wrapping_add(4)
                                        .cast::<i32>() = *rev_tex.cast::<i32>();
                                }
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_3.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            view::elements::<48>(tex_edges)
                                                .get(*rev_tex.cast::<i32>() as u64),
                                            (&raw mut change_edge_3).cast::<u8>(),
                                        );
                                    });
                                }
                            }
                        }
                        ffi::rb_tree_const_iterator_next(begin3);
                    }
                }
                ffi::set_clear(tex_edge_set_2);
            }
        }
        let affected_edges: Ptr =
            view::elements::<48>(vert_edges).get(*edge.add(HALF_EDGE_VERT).cast::<i32>() as u64);
        // Remove deleted edges
        ffi::collapse_half_edge(heap, edge);
        if !(*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).is_null() {
            ffi::collapse_half_edge(heap, *edge.add(HALF_EDGE_TWIN).cast::<Ptr>());
        }
        // Recalc err and update heap
        {
            let range1_2: Ptr = affected_edges;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::set_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::set_end(dst, range1_2);
            });
            while ffi::std_different_2(begin1_2, end1_2) {
                'body_4: {
                    let affected_edge: Ptr =
                        *ffi::rb_tree_const_iterator_star(begin1_2).cast::<Ptr>();
                    {
                        if !(*affected_edge.add(HALF_EDGE_VALID).cast::<bool>()) {
                            break 'body_4;
                        }
                        let edge_tc_storage = std::pin::pin!(Storage::<8>::new(None));
                        let edge_tc = edge_tc_storage.zeroed();
                        if include_tex {
                            *edge_tc.cast::<i32>() = ffi::get_num_tex_coords(affected_edge, 0i32);
                            *edge_tc.wrapping_add(4).cast::<i32>() =
                                ffi::get_num_tex_coords(affected_edge, 1i32);
                        } else {
                            *edge_tc.cast::<i32>() = 0i32;
                            *edge_tc.wrapping_add(4).cast::<i32>() = 0i32;
                        }
                        *affected_edge.add(HALF_EDGE_ERR).cast::<f32>() =
                            ffi::wolfire_simplify_calculate_error(
                                affected_edge.add(HALF_EDGE_POS),
                                affected_edge.add(HALF_EDGE_VERT),
                                vertices,
                                quadrics,
                                edge_tc,
                            );
                        let node_storage = std::pin::pin!(Storage::<8>::new(None));
                        let node = node_storage.create(|dst| {
                            zero_bytes(dst, 8);
                        });
                        *node.add(HALF_EDGE_NODE_EDGE).cast::<Ptr>() = affected_edge;
                        let new_handle_storage = std::pin::pin!(Storage::<8>::new(None));
                        let new_handle = new_handle_storage.create(|dst| {
                            ffi::multiset_insert(dst, heap, node);
                        });
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_5.create(|dst| {
                                ffi::multiset_erase(
                                    dst,
                                    heap,
                                    tmp_4.create(|dst| {
                                        copy_bytes(affected_edge.add(HALF_EDGE_HANDLE), dst, 8);
                                    }),
                                );
                            });
                        }
                        ffi::rb_tree_const_iterator_assign(
                            affected_edge.add(HALF_EDGE_HANDLE),
                            new_handle,
                        );
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1_2);
            }
        }
    }
}

// ReconstructModel
pub(crate) unsafe extern "C" fn reconstruct_model(half_edges: Ptr, model: Ptr, include_tex: bool) {
    unsafe {
        // Collapse vert edges
        let added_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let added = {
            let tmp = std::pin::pin!(Storage::<1>::new(None));
            added_storage.create(|dst| {
                ffi::init_vector(
                    dst,
                    view::elements::<64>(half_edges).len(),
                    tmp.put(0i32 as i8),
                );
            })
        };
        ffi::vector_clear(model.add(SIMPLIFY_MODEL_VERT_INDICES));
        ffi::vector_clear(model.add(SIMPLIFY_MODEL_TEX_INDICES));
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<64>(half_edges).len() as i32;
            while i < len {
                {
                    let edge: Ptr = view::elements::<64>(half_edges).get(i as u64);
                    if !(*(view::elements::<1>(added).get(i as u64)).cast::<i8>() != 0i8)
                        && *edge.add(HALF_EDGE_VALID).cast::<bool>()
                    {
                        ffi::vector_push_back(
                            model.add(SIMPLIFY_MODEL_VERT_INDICES),
                            edge.add(HALF_EDGE_VERT),
                        );
                        ffi::vector_push_back(
                            model.add(SIMPLIFY_MODEL_VERT_INDICES),
                            (*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_VERT),
                        );
                        ffi::vector_push_back(
                            model.add(SIMPLIFY_MODEL_VERT_INDICES),
                            (*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_VERT),
                        );
                        if include_tex {
                            ffi::vector_push_back(
                                model.add(SIMPLIFY_MODEL_TEX_INDICES),
                                edge.add(HALF_EDGE_TEX),
                            );
                            ffi::vector_push_back(
                                model.add(SIMPLIFY_MODEL_TEX_INDICES),
                                (*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_TEX),
                            );
                            ffi::vector_push_back(
                                model.add(SIMPLIFY_MODEL_TEX_INDICES),
                                (*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_TEX),
                            );
                        }
                        *(view::elements::<1>(added)
                            .get(*edge.add(HALF_EDGE_ID).cast::<i32>() as u64))
                        .cast::<i8>() = 1i32 as i8;
                        *(view::elements::<1>(added).get(
                            *((*edge.add(HALF_EDGE_NEXT).cast::<Ptr>()).add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                        ))
                        .cast::<i8>() = 1i32 as i8;
                        *(view::elements::<1>(added).get(
                            *((*edge.add(HALF_EDGE_PREV).cast::<Ptr>()).add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                        ))
                        .cast::<i8>() = 1i32 as i8;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// SortEdgeSortable
pub(crate) unsafe extern "C" fn sort_edge_sortable(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *a.add(EDGE_SORTABLE_VERTS).cast::<i32>() < *b.add(EDGE_SORTABLE_VERTS).cast::<i32>() {
            false
        } else {
            if *a.add(EDGE_SORTABLE_VERTS).cast::<i32>() > *b.add(EDGE_SORTABLE_VERTS).cast::<i32>()
            {
                true
            } else {
                *a.add(EDGE_SORTABLE_VERTS).wrapping_add(4).cast::<i32>()
                    >= *b.add(EDGE_SORTABLE_VERTS).wrapping_add(4).cast::<i32>()
            }
        }
    }
}

// SortVertSortable
pub(crate) unsafe extern "C" fn sort_vert_sortable(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *(a
            .add(VERT_SORTABLE_VERT)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            == *(b
                .add(VERT_SORTABLE_VERT)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
        {
            if *(a
                .add(VERT_SORTABLE_VERT)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                == *(b
                    .add(VERT_SORTABLE_VERT)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
            {
                *(a.add(VERT_SORTABLE_VERT)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    < *(b
                        .add(VERT_SORTABLE_VERT)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
            } else {
                *(a.add(VERT_SORTABLE_VERT)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    < *(b
                        .add(VERT_SORTABLE_VERT)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
            }
        } else {
            *(a.add(VERT_SORTABLE_VERT)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                < *(b
                    .add(VERT_SORTABLE_VERT)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
        }
    }
}
