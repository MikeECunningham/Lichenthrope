//! Graphics/simplify from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: simplify.cpp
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
#[path = "bindings/simplify.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, view, zero_bytes};

const VERT_TRIS_NUM_VERT_TRIS: usize = 0;
const VERT_TRIS_VERT_TRIS_INDEX: usize = 48;
const VERT_TRIS_VERT_TRIS: usize = 24;
const TEX_SORT_COORD: usize = 0;
const VERT_SORT_COORD: usize = 0;
const SIMPLIFY_MODEL_VERTICES: usize = 0;
const SIMPLIFY_MODEL_VERT_INDICES: usize = 48;
const SIMPLIFY_MODEL_TEX_INDICES: usize = 72;
const SIMPLIFY_MODEL_INPUT_VERTICES: usize = 0;
const SIMPLIFY_MODEL_INPUT_TEX_COORDS: usize = 24;
const VERT_SORT_OLD_INDEX: usize = 12;
const SIMPLIFY_MODEL_INPUT_OLD_VERT_ID: usize = 48;
const VERT_SORT_OLD_ID: usize = 16;
const TEX_SORT_OLD_INDEX: usize = 8;
const SIMPLIFY_MODEL_INPUT_OLD_TEX_ID: usize = 72;
const TEX_SORT_OLD_ID: usize = 12;
const SIMPLIFY_MODEL_OLD_VERT_ID: usize = 96;
const SIMPLIFY_MODEL_TEX_COORDS: usize = 24;
const SIMPLIFY_MODEL_OLD_TEX_ID: usize = 120;
const HALF_EDGE_VERT: usize = 0;
const HALF_EDGE_TEX: usize = 8;
const HALF_EDGE_NEXT: usize = 32;
const HALF_EDGE_PREV: usize = 40;
const HALF_EDGE_TWIN: usize = 24;
const HALF_EDGE_ERR: usize = 16;
const HALF_EDGE_ID: usize = 48;
const HALF_EDGE_VALID: usize = 52;
const HALF_EDGE_POS: usize = 20;
const HALF_EDGE_NODE_EDGE: usize = 0;
const HALF_EDGE_HANDLE: usize = 56;
const PARENT_RECORD_ID: usize = 0;
const PARENT_RECORD_WEIGHT: usize = 4;
const MODEL_VERTICES: usize = 8;
const MODEL_TEX_COORDS: usize = 128;
const MODEL_FACES: usize = 200;
const MORPH_MODEL_MODEL: usize = 0;
const MORPH_MODEL_VERT_TARGET: usize = 144;
const MORPH_MODEL_TEX_TARGET: usize = 168;
const INFO: u32 = 4u32;

// (anonymous namespace)::VertTris::Initialize
pub(crate) unsafe extern "C" fn vert_tris_initialize(this: Ptr, vertices: Ptr, vert_indices: Ptr) {
    unsafe {
        // Make space to store the number of triangles connected to each vertex
        let num_verts: u32 = (view::elements::<4>(vertices).len()).wrapping_div(3i32 as u64) as u32;
        ffi::vector_clear(this.add(VERT_TRIS_NUM_VERT_TRIS));
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize(
                this.add(VERT_TRIS_NUM_VERT_TRIS),
                num_verts as u64,
                tmp.put(0i32),
            );
        }
        // Loop through vertex indices and increment triangle count for each vertex
        let num_vert_indices: u32 = view::elements::<4>(vert_indices).len() as u32;
        {
            let mut i: u32 = 0i32 as u32;
            while i < num_vert_indices {
                {
                    {
                        let place = view::elements::<4>(this.add(VERT_TRIS_NUM_VERT_TRIS)).get(
                            *(view::elements::<4>(vert_indices).get(i as u64)).cast::<i32>() as u64,
                        );
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Index list of vertex triangles for fast lookup
        let mut index: i32 = 0i32;
        ffi::vector_clear(this.add(VERT_TRIS_VERT_TRIS_INDEX));
        ffi::vector_resize_2(this.add(VERT_TRIS_VERT_TRIS_INDEX), num_verts as u64);
        {
            let mut i_2: u32 = 0i32 as u32;
            while i_2 < num_verts {
                {
                    *(view::elements::<4>(this.add(VERT_TRIS_VERT_TRIS_INDEX)).get(i_2 as u64))
                        .cast::<i32>() = index;
                    index = index.wrapping_add(
                        *(view::elements::<4>(this.add(VERT_TRIS_NUM_VERT_TRIS)).get(i_2 as u64))
                            .cast::<i32>(),
                    );
                    *(view::elements::<4>(this.add(VERT_TRIS_NUM_VERT_TRIS)).get(i_2 as u64))
                        .cast::<i32>() = 0i32;
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        // Fill list of triangles for each vertex
        ffi::vector_clear(this.add(VERT_TRIS_VERT_TRIS));
        ffi::vector_resize_2(this.add(VERT_TRIS_VERT_TRIS), num_vert_indices as u64);
        {
            let mut i_3: u32 = 0i32 as u32;
            while i_3 < num_vert_indices {
                {
                    let vert: i32 =
                        *(view::elements::<4>(vert_indices).get(i_3 as u64)).cast::<i32>();
                    let nvt: Ptr =
                        view::elements::<4>(this.add(VERT_TRIS_NUM_VERT_TRIS)).get(vert as u64);
                    *(view::elements::<4>(this.add(VERT_TRIS_VERT_TRIS)).get(
                        (*(view::elements::<4>(this.add(VERT_TRIS_VERT_TRIS_INDEX))
                            .get(vert as u64))
                        .cast::<i32>())
                        .wrapping_add(*nvt.cast::<i32>()) as u64,
                    ))
                    .cast::<i32>() = i_3 as i32;
                    {
                        let place = nvt;
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
    }
}

// (anonymous namespace)::VertTris::NumTrisConnectedToVert

// Get number of tris that include vertex
pub(crate) unsafe extern "C" fn vert_tris_num_tris_connected_to_vert(this: Ptr, i: i32) -> i32 {
    unsafe { *(view::elements::<4>(this.add(VERT_TRIS_NUM_VERT_TRIS)).get(i as u64)).cast::<i32>() }
}

// (anonymous namespace)::VertTris::GetTrisConnectedToVert

// Get array of tris that include vertex
// The int is the index of vert_indices, so the tri
// id is really vert_tris[i]%3
pub(crate) unsafe extern "C" fn vert_tris_get_tris_connected_to_vert(this: Ptr, i: i32) -> Ptr {
    unsafe {
        view::elements::<4>(this.add(VERT_TRIS_VERT_TRIS)).get(
            *(view::elements::<4>(this.add(VERT_TRIS_VERT_TRIS_INDEX)).get(i as u64)).cast::<i32>()
                as u64,
        )
    }
}

// (anonymous namespace)::operator<
pub(crate) unsafe extern "C" fn anonymous_namespace_less(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *(ffi::tvec2_at(a.add(TEX_SORT_COORD), 0i32 as u64)).cast::<f32>()
            == *(ffi::tvec2_at(b.add(TEX_SORT_COORD), 0i32 as u64)).cast::<f32>()
        {
            *(ffi::tvec2_at(a.add(TEX_SORT_COORD), 1i32 as u64)).cast::<f32>()
                < *(ffi::tvec2_at(b.add(TEX_SORT_COORD), 1i32 as u64)).cast::<f32>()
        } else {
            *(ffi::tvec2_at(a.add(TEX_SORT_COORD), 0i32 as u64)).cast::<f32>()
                < *(ffi::tvec2_at(b.add(TEX_SORT_COORD), 0i32 as u64)).cast::<f32>()
        }
    }
}

// (anonymous namespace)::operator<
pub(crate) unsafe extern "C" fn anonymous_namespace_less_2(a: Ptr, b: Ptr) -> bool {
    unsafe {
        if *(ffi::tvec3_at(a.add(VERT_SORT_COORD), 0i32 as u64)).cast::<f32>()
            == *(ffi::tvec3_at(b.add(VERT_SORT_COORD), 0i32 as u64)).cast::<f32>()
        {
            if *(ffi::tvec3_at(a.add(VERT_SORT_COORD), 1i32 as u64)).cast::<f32>()
                == *(ffi::tvec3_at(b.add(VERT_SORT_COORD), 1i32 as u64)).cast::<f32>()
            {
                *(ffi::tvec3_at(a.add(VERT_SORT_COORD), 2i32 as u64)).cast::<f32>()
                    < *(ffi::tvec3_at(b.add(VERT_SORT_COORD), 2i32 as u64)).cast::<f32>()
            } else {
                *(ffi::tvec3_at(a.add(VERT_SORT_COORD), 1i32 as u64)).cast::<f32>()
                    < *(ffi::tvec3_at(b.add(VERT_SORT_COORD), 1i32 as u64)).cast::<f32>()
            }
        } else {
            *(ffi::tvec3_at(a.add(VERT_SORT_COORD), 0i32 as u64)).cast::<f32>()
                < *(ffi::tvec3_at(b.add(VERT_SORT_COORD), 0i32 as u64)).cast::<f32>()
        }
    }
}

// ProcessModel
pub(crate) unsafe extern "C" fn process_model(
    smi: Ptr,
    model: Ptr,
    merge_threshold: f32,
    include_tex: bool,
) {
    unsafe {
        // Create sorted list of vertices
        let num_indices: i32 = (view::elements::<4>(smi.add(SIMPLIFY_MODEL_INPUT_VERTICES)).len())
            .wrapping_div(3i32 as u64) as i32;
        let sorted_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let sorted_verts = sorted_verts_storage.create(|dst| {
            ffi::init_vector_3(dst, num_indices as u64);
        });
        let sorted_tex_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let sorted_tex = sorted_tex_storage.create(|dst| {
            ffi::init_vector_4(dst, num_indices as u64);
        });
        {
            let mut i: i32 = 0i32;
            let mut vci: i32 = 0i32;
            let mut tci: i32 = 0i32;
            while i < num_indices {
                {
                    {
                        let mut k: i32 = 0i32;
                        while k < 3i32 {
                            {
                                *(ffi::tvec3_at_2(
                                    (view::elements::<20>(sorted_verts).get(i as u64))
                                        .add(VERT_SORT_COORD),
                                    k as u64,
                                ))
                                .cast::<f32>() =
                                    *(view::elements::<4>(smi.add(SIMPLIFY_MODEL_INPUT_VERTICES))
                                        .get(vci.wrapping_add(k) as u64))
                                    .cast::<f32>();
                            }
                            k = k.wrapping_add(1i32);
                        }
                    }
                    if include_tex {
                        {
                            let mut k_2: i32 = 0i32;
                            while k_2 < 2i32 {
                                {
                                    *(ffi::tvec2_at_2(
                                        (view::elements::<16>(sorted_tex).get(i as u64))
                                            .add(TEX_SORT_COORD),
                                        k_2 as u64,
                                    ))
                                    .cast::<f32>() = *(view::elements::<4>(
                                        smi.add(SIMPLIFY_MODEL_INPUT_TEX_COORDS),
                                    )
                                    .get(tci.wrapping_add(k_2) as u64))
                                    .cast::<f32>();
                                }
                                k_2 = k_2.wrapping_add(1i32);
                            }
                        }
                    }
                    *((view::elements::<20>(sorted_verts).get(i as u64))
                        .add(VERT_SORT_OLD_INDEX))
                    .cast::<i32>() = i;
                    *((view::elements::<20>(sorted_verts).get(i as u64)).add(VERT_SORT_OLD_ID))
                        .cast::<i32>() =
                        *(view::elements::<4>(smi.add(SIMPLIFY_MODEL_INPUT_OLD_VERT_ID))
                            .get(i as u64))
                        .cast::<i32>();
                    if include_tex {
                        *((view::elements::<16>(sorted_tex).get(i as u64))
                            .add(TEX_SORT_OLD_INDEX))
                        .cast::<i32>() = i;
                        *((view::elements::<16>(sorted_tex).get(i as u64)).add(TEX_SORT_OLD_ID))
                            .cast::<i32>() =
                            *(view::elements::<4>(smi.add(SIMPLIFY_MODEL_INPUT_OLD_TEX_ID))
                                .get(i as u64))
                            .cast::<i32>();
                    }
                }
                {
                    {
                        {
                            i = i.wrapping_add(1i32);
                            i
                        };
                        {
                            vci = vci.wrapping_add(3i32);
                            vci
                        }
                    };
                    {
                        tci = tci.wrapping_add(2i32);
                        tci
                    }
                };
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_2(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(sorted_verts).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(sorted_verts).last);
                }),
            );
        }
        if include_tex {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_3(
                    tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<16>(sorted_tex).first);
                    }),
                    tmp_4.create(|dst| {
                        view::set_pointer(dst, view::elements::<16>(sorted_tex).last);
                    }),
                );
            }
        }
        // Remove duplicate vertices and form vertex index list
        let vert_indices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let vert_indices = vert_indices_storage.create(|dst| {
            ffi::init_vector_2(dst, num_indices as u64);
        });
        if !(view::elements::<20>(sorted_verts).is_empty()) {
            *(view::elements::<4>(vert_indices).get(
                *((view::elements::<20>(sorted_verts).get(0i32 as u64)).add(VERT_SORT_OLD_INDEX))
                    .cast::<i32>() as u64,
            ))
            .cast::<i32>() = 0i32;
            let mut index: i32 = 1i32;
            {
                let mut i_2: i32 = 1i32;
                let len: i32 = view::elements::<20>(sorted_verts).len() as i32;
                while i_2 < len {
                    {
                        // Check if squared distance between vertices is greater than merge_threshold
                        let vec_storage = std::pin::pin!(Storage::<12>::new(None));
                        let vec = vec_storage.create(|dst| {
                            ffi::glm_detail_sub(
                                dst,
                                (view::elements::<20>(sorted_verts).get(i_2 as u64))
                                    .add(VERT_SORT_COORD),
                                (view::elements::<20>(sorted_verts)
                                    .get(i_2.wrapping_sub(1i32) as u64))
                                .add(VERT_SORT_COORD),
                            );
                        });
                        if ffi::glm_dot(vec, vec) > merge_threshold {
                            ffi::tvec3_assign(
                                (view::elements::<20>(sorted_verts).get(index as u64))
                                    .add(VERT_SORT_COORD),
                                (view::elements::<20>(sorted_verts).get(i_2 as u64))
                                    .add(VERT_SORT_COORD),
                            );
                            *((view::elements::<20>(sorted_verts).get(index as u64))
                                .add(VERT_SORT_OLD_ID))
                            .cast::<i32>() = *((view::elements::<20>(sorted_verts)
                                .get(i_2 as u64))
                            .add(VERT_SORT_OLD_ID))
                            .cast::<i32>();
                            index = index.wrapping_add(1i32);
                        }
                        *(view::elements::<4>(vert_indices).get(
                            *((view::elements::<20>(sorted_verts).get(i_2 as u64))
                                .add(VERT_SORT_OLD_INDEX))
                            .cast::<i32>() as u64,
                        ))
                        .cast::<i32>() = index.wrapping_sub(1i32);
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            ffi::vector_resize_3(sorted_verts, index as u64);
        }
        // Remove duplicate tex coords and form tex index list
        let tex_indices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let tex_indices = tex_indices_storage.create(|dst| {
            ffi::init_vector_2(dst, num_indices as u64);
        });
        if include_tex {
            if !(view::elements::<16>(sorted_tex).is_empty()) {
                *(view::elements::<4>(tex_indices).get(
                    *((view::elements::<16>(sorted_tex).get(0i32 as u64)).add(TEX_SORT_OLD_INDEX))
                        .cast::<i32>() as u64,
                ))
                .cast::<i32>() = 0i32;
                let mut index_2: i32 = 1i32;
                {
                    let mut i_3: i32 = 1i32;
                    let len_2: i32 = view::elements::<16>(sorted_tex).len() as i32;
                    while i_3 < len_2 {
                        {
                            if ffi::glm_detail_different(
                                (view::elements::<16>(sorted_tex).get(i_3 as u64))
                                    .add(TEX_SORT_COORD),
                                (view::elements::<16>(sorted_tex)
                                    .get(i_3.wrapping_sub(1i32) as u64))
                                .add(TEX_SORT_COORD),
                            ) {
                                ffi::tvec2_assign(
                                    (view::elements::<16>(sorted_tex).get(index_2 as u64))
                                        .add(TEX_SORT_COORD),
                                    (view::elements::<16>(sorted_tex).get(i_3 as u64))
                                        .add(TEX_SORT_COORD),
                                );
                                *((view::elements::<16>(sorted_tex).get(index_2 as u64))
                                    .add(TEX_SORT_OLD_ID))
                                .cast::<i32>() = *((view::elements::<16>(sorted_tex)
                                    .get(i_3 as u64))
                                .add(TEX_SORT_OLD_ID))
                                .cast::<i32>();
                                index_2 = index_2.wrapping_add(1i32);
                            }
                            *(view::elements::<4>(tex_indices).get(
                                *((view::elements::<16>(sorted_tex).get(i_3 as u64))
                                    .add(TEX_SORT_OLD_INDEX))
                                .cast::<i32>() as u64,
                            ))
                            .cast::<i32>() = index_2.wrapping_sub(1i32);
                        }
                        i_3 = i_3.wrapping_add(1i32);
                    }
                }
                ffi::vector_resize_4(sorted_tex, index_2 as u64);
            }
        }
        // Remove degenerate triangles
        let mut garbage_index: i32 = num_indices;
        {
            let mut i_4: i32 = 0i32;
            while i_4 < garbage_index {
                {
                    while (i_4 <= garbage_index)
                        && (((*(view::elements::<4>(vert_indices)
                            .get(i_4.wrapping_add(0i32) as u64))
                        .cast::<i32>()
                            == *(view::elements::<4>(vert_indices)
                                .get(i_4.wrapping_add(1i32) as u64))
                            .cast::<i32>())
                            || (*(view::elements::<4>(vert_indices)
                                .get(i_4.wrapping_add(1i32) as u64))
                            .cast::<i32>()
                                == *(view::elements::<4>(vert_indices)
                                    .get(i_4.wrapping_add(2i32) as u64))
                                .cast::<i32>()))
                            || (*(view::elements::<4>(vert_indices)
                                .get(i_4.wrapping_add(2i32) as u64))
                            .cast::<i32>()
                                == *(view::elements::<4>(vert_indices)
                                    .get(i_4.wrapping_add(0i32) as u64))
                                .cast::<i32>()))
                    {
                        garbage_index = garbage_index.wrapping_sub(3i32);
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    *(view::elements::<4>(vert_indices)
                                        .get(i_4.wrapping_add(j) as u64))
                                    .cast::<i32>() = *(view::elements::<4>(vert_indices)
                                        .get(garbage_index.wrapping_add(j) as u64))
                                    .cast::<i32>();
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        if include_tex {
                            {
                                let mut j_2: i32 = 0i32;
                                while j_2 < 3i32 {
                                    {
                                        *(view::elements::<4>(tex_indices)
                                            .get(i_4.wrapping_add(j_2) as u64))
                                        .cast::<i32>() = *(view::elements::<4>(tex_indices)
                                            .get(garbage_index.wrapping_add(j_2) as u64))
                                        .cast::<i32>();
                                    }
                                    j_2 = j_2.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                }
                i_4 = i_4.wrapping_add(3i32);
            }
        }
        ffi::vector_resize_2(vert_indices, garbage_index as u64);
        if include_tex {
            ffi::vector_resize_2(tex_indices, garbage_index as u64);
        }
        // Copy processed info into SimplifyModel
        if include_tex {
            ffi::vector_assign(model.add(SIMPLIFY_MODEL_TEX_INDICES), tex_indices);
        }
        ffi::vector_assign(model.add(SIMPLIFY_MODEL_VERT_INDICES), vert_indices);
        ffi::vector_resize_5(
            model.add(SIMPLIFY_MODEL_VERTICES),
            (view::elements::<20>(sorted_verts).len()).wrapping_mul(3i32 as u64),
        );
        ffi::vector_resize_2(
            model.add(SIMPLIFY_MODEL_OLD_VERT_ID),
            view::elements::<20>(sorted_verts).len(),
        );
        {
            let mut i_5: i32 = 0i32;
            let len_3: i32 = view::elements::<20>(sorted_verts).len() as i32;
            let mut index_3: i32 = 0i32;
            while i_5 < len_3 {
                {
                    {
                        let mut j_3: i32 = 0i32;
                        while j_3 < 3i32 {
                            {
                                *(view::elements::<4>(model.add(SIMPLIFY_MODEL_VERTICES))
                                    .get(index_3.wrapping_add(j_3) as u64))
                                .cast::<f32>() = *(ffi::tvec3_at_2(
                                    (view::elements::<20>(sorted_verts).get(i_5 as u64))
                                        .add(VERT_SORT_COORD),
                                    j_3 as u64,
                                ))
                                .cast::<f32>();
                            }
                            j_3 = j_3.wrapping_add(1i32);
                        }
                    }
                    *(view::elements::<4>(model.add(SIMPLIFY_MODEL_OLD_VERT_ID)).get(i_5 as u64))
                        .cast::<i32>() = *((view::elements::<20>(sorted_verts).get(i_5 as u64))
                        .add(VERT_SORT_OLD_ID))
                    .cast::<i32>();
                }
                {
                    {
                        i_5 = i_5.wrapping_add(1i32);
                        i_5
                    };
                    {
                        index_3 = index_3.wrapping_add(3i32);
                        index_3
                    }
                };
            }
        }
        if include_tex {
            ffi::vector_resize_5(
                model.add(SIMPLIFY_MODEL_TEX_COORDS),
                (view::elements::<16>(sorted_tex).len()).wrapping_mul(2i32 as u64),
            );
            ffi::vector_resize_2(
                model.add(SIMPLIFY_MODEL_OLD_TEX_ID),
                view::elements::<16>(sorted_tex).len(),
            );
            {
                let mut i_6: i32 = 0i32;
                let len_4: i32 = view::elements::<16>(sorted_tex).len() as i32;
                let mut index_4: i32 = 0i32;
                while i_6 < len_4 {
                    {
                        {
                            let mut j_4: i32 = 0i32;
                            while j_4 < 2i32 {
                                {
                                    *(view::elements::<4>(model.add(SIMPLIFY_MODEL_TEX_COORDS))
                                        .get(index_4.wrapping_add(j_4) as u64))
                                    .cast::<f32>() = *(ffi::tvec2_at_2(
                                        (view::elements::<16>(sorted_tex).get(i_6 as u64))
                                            .add(TEX_SORT_COORD),
                                        j_4 as u64,
                                    ))
                                    .cast::<f32>();
                                }
                                j_4 = j_4.wrapping_add(1i32);
                            }
                        }
                        *(view::elements::<4>(model.add(SIMPLIFY_MODEL_OLD_TEX_ID))
                            .get(i_6 as u64))
                        .cast::<i32>() = *((view::elements::<16>(sorted_tex).get(i_6 as u64))
                            .add(TEX_SORT_OLD_ID))
                        .cast::<i32>();
                    }
                    {
                        {
                            i_6 = i_6.wrapping_add(1i32);
                            i_6
                        };
                        {
                            index_4 = index_4.wrapping_add(2i32);
                            index_4
                        }
                    };
                }
            }
        }
    }
}

// GenerateEdgePairs
pub(crate) unsafe extern "C" fn generate_edge_pairs(
    processed_model: Ptr,
    half_edges: Ptr,
    include_tex: bool,
) -> bool {
    unsafe {
        ffi::vector_resize_6(
            half_edges,
            view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERT_INDICES)).len(),
        );
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 299)
                .bytes(b"Setting up half-edges...")
                .newline();
        }
        // Set up edges
        {
            let mut edge_index: i32 = 0i32;
            {
                let mut i: u64 = 0i32 as u64;
                let len: u64 =
                    view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERT_INDICES)).len();
                while i < len {
                    {
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    let he_storage = std::pin::pin!(Storage::<64>::new(None));
                                    let he = he_storage.create(|dst| {
                                        ffi::init_half_edge(dst);
                                    });
                                    *he.add(HALF_EDGE_VERT).cast::<i32>() = *(view::elements::<4>(
                                        processed_model.add(SIMPLIFY_MODEL_VERT_INDICES),
                                    )
                                    .get(i.wrapping_add(j as u64)))
                                    .cast::<i32>();
                                    *he.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>() =
                                        *(view::elements::<4>(
                                            processed_model.add(SIMPLIFY_MODEL_VERT_INDICES),
                                        )
                                        .get(
                                            i.wrapping_add(
                                                j.wrapping_add(1i32).wrapping_rem(3i32) as u64
                                            ),
                                        ))
                                        .cast::<i32>();
                                    if include_tex {
                                        *he.add(HALF_EDGE_TEX).cast::<i32>() =
                                            *(view::elements::<4>(
                                                processed_model.add(SIMPLIFY_MODEL_TEX_INDICES),
                                            )
                                            .get(i.wrapping_add(j as u64)))
                                            .cast::<i32>();
                                        *he.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>() =
                                            *(view::elements::<4>(
                                                processed_model.add(SIMPLIFY_MODEL_TEX_INDICES),
                                            )
                                            .get(
                                                i.wrapping_add(
                                                    j.wrapping_add(1i32).wrapping_rem(3i32) as u64,
                                                ),
                                            ))
                                            .cast::<i32>();
                                    }
                                    *he.add(HALF_EDGE_NEXT).cast::<Ptr>() =
                                        view::elements::<64>(half_edges).get(
                                            edge_index.wrapping_add(
                                                j.wrapping_add(1i32).wrapping_rem(3i32),
                                            ) as u64,
                                        );
                                    *he.add(HALF_EDGE_PREV).cast::<Ptr>() =
                                        view::elements::<64>(half_edges).get(
                                            edge_index.wrapping_add(
                                                j.wrapping_add(2i32).wrapping_rem(3i32),
                                            ) as u64,
                                        );
                                    *he.add(HALF_EDGE_TWIN).cast::<Ptr>() = NULL;
                                    *he.add(HALF_EDGE_ERR).cast::<f32>() = UNDEFINED_ERROR;
                                    *he.add(HALF_EDGE_ID).cast::<i32>() =
                                        edge_index.wrapping_add(j);
                                    *he.add(HALF_EDGE_VALID).cast::<bool>() = true;
                                    ffi::half_edge_assign(
                                        view::elements::<64>(half_edges)
                                            .get(edge_index.wrapping_add(j) as u64),
                                        he,
                                    );
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        edge_index = edge_index.wrapping_add(3i32);
                    }
                    i = i.wrapping_add(3i32 as u64);
                }
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 323)
                .bytes(b"Finding edge pairs...")
                .newline();
        }
        // Find pairs
        {
            let half_edge_pairs_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let half_edge_pairs = half_edge_pairs_storage.create(|dst| {
                ffi::init_vector_5(dst, half_edges);
            });
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_4(
                    tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<64>(half_edge_pairs).first);
                    }),
                    tmp_4.create(|dst| {
                        view::set_pointer(dst, view::elements::<64>(half_edge_pairs).last);
                    }),
                    crate::graphics::halfedge::half_edge_pair_find as *const () as Ptr,
                );
            }
            {
                let mut i_2: u64 = 1i32 as u64;
                let len_2: u64 = view::elements::<64>(half_edge_pairs).len();
                while i_2 < len_2 {
                    {
                        if (*((view::elements::<64>(half_edge_pairs).get(i_2)).add(HALF_EDGE_VERT))
                            .cast::<i32>()
                            == *(((view::elements::<64>(half_edge_pairs)
                                .get(i_2.wrapping_sub(1i32 as u64)))
                            .add(HALF_EDGE_VERT))
                            .wrapping_add(4))
                            .cast::<i32>())
                            && (*(((view::elements::<64>(half_edge_pairs).get(i_2))
                                .add(HALF_EDGE_VERT))
                            .wrapping_add(4))
                            .cast::<i32>()
                                == *((view::elements::<64>(half_edge_pairs)
                                    .get(i_2.wrapping_sub(1i32 as u64)))
                                .add(HALF_EDGE_VERT))
                                .cast::<i32>())
                        {
                            *((view::elements::<64>(half_edges).get(
                                *((view::elements::<64>(half_edge_pairs).get(i_2))
                                    .add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                            ))
                            .add(HALF_EDGE_TWIN))
                            .cast::<Ptr>() = view::elements::<64>(half_edges).get(
                                *((view::elements::<64>(half_edge_pairs)
                                    .get(i_2.wrapping_sub(1i32 as u64)))
                                .add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                            );
                            *((view::elements::<64>(half_edges).get(
                                *((view::elements::<64>(half_edge_pairs)
                                    .get(i_2.wrapping_sub(1i32 as u64)))
                                .add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                            ))
                            .add(HALF_EDGE_TWIN))
                            .cast::<Ptr>() = view::elements::<64>(half_edges).get(
                                *((view::elements::<64>(half_edge_pairs).get(i_2))
                                    .add(HALF_EDGE_ID))
                                .cast::<i32>() as u64,
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1u64);
                }
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 337)
                .bytes(b"Validating edge pairs.")
                .newline();
        }
        let mut missing_pair: bool = false;
        let mut invalid_pair: bool = false;
        {
            let range1: Ptr = half_edges;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let half_edge: Ptr = view::cursor(begin1);
                    {
                        if *half_edge.add(HALF_EDGE_TWIN).cast::<Ptr>() == NULL {
                            missing_pair = true;
                        } else {
                            if (*((*half_edge.add(HALF_EDGE_TWIN).cast::<Ptr>())
                                .add(HALF_EDGE_TWIN))
                            .cast::<Ptr>()
                                == NULL)
                                || (*((*half_edge.add(HALF_EDGE_TWIN).cast::<Ptr>())
                                    .add(HALF_EDGE_TWIN))
                                .cast::<Ptr>()
                                    != half_edge)
                            {
                                invalid_pair = true;
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
        if !missing_pair && !invalid_pair {
            {
                crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 348)
                    .bytes(b"All edge pairs are valid!")
                    .newline();
            }
        } else {
            if missing_pair && !invalid_pair {
                {
                    crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 350)
                        .bytes(b"All edge pairs are valid but some are missing.")
                        .newline();
                }
            } else {
                if !missing_pair && invalid_pair {
                    {
                        crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 352)
                            .bytes(b"No edge pairs are missing but some are INVALID.")
                            .newline();
                    }
                } else {
                    if missing_pair && invalid_pair {
                        {
                            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 354)
                                .bytes(b"MISSING AND INVALID EDGE PAIRS.")
                                .newline();
                        }
                    }
                }
            }
        }
        if invalid_pair {
            {
                crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 357)
                    .bytes(b"Aborting simplification due to invalid edge pairs")
                    .newline();
            }
            return false;
        }
        true
    }
}

// CalculateEdgeErrors
pub(crate) unsafe extern "C" fn calculate_edge_errors(
    half_edges: Ptr,
    processed_model: Ptr,
    quadrics: Ptr,
    include_tex: bool,
) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 364)
                .bytes(b"Calculating edge error...")
                .newline();
        }
        {
            let range1: Ptr = half_edges;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let edge: Ptr = view::cursor(begin1);
                    {
                        if *edge.add(HALF_EDGE_ERR).cast::<f32>() == UNDEFINED_ERROR {
                            let edge_tc_storage = std::pin::pin!(Storage::<8>::new(None));
                            let edge_tc = edge_tc_storage.zeroed();
                            if include_tex {
                                *edge_tc.cast::<i32>() = ffi::get_num_tex_coords(edge, 0i32);
                                *edge_tc.wrapping_add(4).cast::<i32>() =
                                    ffi::get_num_tex_coords(edge, 1i32);
                            } else {
                                *edge_tc.cast::<i32>() = 0i32;
                                *edge_tc.wrapping_add(4).cast::<i32>() = 0i32;
                            }
                            *edge.add(HALF_EDGE_ERR).cast::<f32>() =
                                ffi::wolfire_simplify_calculate_error(
                                    edge.add(HALF_EDGE_POS),
                                    edge.add(HALF_EDGE_VERT),
                                    processed_model.add(SIMPLIFY_MODEL_VERTICES),
                                    quadrics,
                                    edge_tc,
                                );
                            if !(*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).is_null() {
                                *((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_ERR))
                                    .cast::<f32>() = *edge.add(HALF_EDGE_ERR).cast::<f32>();
                                *((*edge.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_POS))
                                    .cast::<f32>() =
                                    1.0f32 - *edge.add(HALF_EDGE_POS).cast::<f32>();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
    }
}

// InitHeap
pub(crate) unsafe extern "C" fn init_heap(
    half_edges: Ptr,
    heap: Ptr,
    vert_edges: Ptr,
    tex_edges: Ptr,
    include_tex: bool,
) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 385)
                .bytes(b"Adding edges to heap...")
                .newline();
        }
        {
            let range1: Ptr = half_edges;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let half_edge: Ptr = view::cursor(begin1);
                    {
                        let node_storage = std::pin::pin!(Storage::<8>::new(None));
                        let node = node_storage.create(|dst| {
                            zero_bytes(dst, 8);
                        });
                        *node.add(HALF_EDGE_NODE_EDGE).cast::<Ptr>() = half_edge;
                        {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_const_iterator_assign(
                                half_edge.add(HALF_EDGE_HANDLE),
                                tmp_2.create(|dst| {
                                    ffi::multiset_insert(dst, heap, node);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 64);
            }
        }
        {
            let range1_2: Ptr = half_edges;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let half_edge_2: Ptr = view::cursor(begin1_2);
                    {
                        let mut edge: Ptr = half_edge_2;
                        {
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_3.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    view::elements::<48>(vert_edges)
                                        .get(*edge.add(HALF_EDGE_VERT).cast::<i32>() as u64),
                                    (&raw mut edge).cast::<u8>(),
                                );
                            });
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_4.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    view::elements::<48>(vert_edges).get(
                                        *edge.add(HALF_EDGE_VERT).wrapping_add(4).cast::<i32>()
                                            as u64,
                                    ),
                                    (&raw mut edge).cast::<u8>(),
                                );
                            });
                        }
                        if include_tex {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        view::elements::<48>(tex_edges)
                                            .get(*edge.add(HALF_EDGE_TEX).cast::<i32>() as u64),
                                        (&raw mut edge).cast::<u8>(),
                                    );
                                });
                            }
                            {
                                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_6.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        view::elements::<48>(tex_edges).get(
                                            *edge.add(HALF_EDGE_TEX).wrapping_add(4).cast::<i32>()
                                                as u64,
                                        ),
                                        (&raw mut edge).cast::<u8>(),
                                    );
                                });
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 64);
            }
        }
    }
}

// InitParents
pub(crate) unsafe extern "C" fn init_parents(
    vert_parents: Ptr,
    tex_parents: Ptr,
    include_tex: bool,
) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<24>(vert_parents).len() as i32;
            while i < len {
                {
                    let pr_storage = std::pin::pin!(Storage::<8>::new(None));
                    let pr = pr_storage.create(|dst| {
                        zero_bytes(dst, 8);
                    });
                    *pr.add(PARENT_RECORD_ID).cast::<i32>() = i;
                    *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>() = 1.0f32;
                    ffi::list_push_back(view::elements::<24>(vert_parents).get(i as u64), pr);
                }
                i = i.wrapping_add(1i32);
            }
        }
        if include_tex {
            {
                let mut i_2: i32 = 0i32;
                let len_2: i32 = view::elements::<24>(tex_parents).len() as i32;
                while i_2 < len_2 {
                    {
                        let pr_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let pr_2 = pr_2_storage.create(|dst| {
                            zero_bytes(dst, 8);
                        });
                        *pr_2.add(PARENT_RECORD_ID).cast::<i32>() = i_2;
                        *pr_2.add(PARENT_RECORD_WEIGHT).cast::<f32>() = 1.0f32;
                        ffi::list_push_back(
                            view::elements::<24>(tex_parents).get(i_2 as u64),
                            pr_2,
                        );
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
    }
}

// WOLFIRE_SIMPLIFY::CalculateError
pub(crate) unsafe extern "C" fn wolfire_simplify_calculate_error(
    pos: Ptr,
    edge: Ptr,
    vertices: Ptr,
    quadrics: Ptr,
    edge_tc: Ptr,
) -> f32 {
    unsafe {
        let vert_index_storage = std::pin::pin!(Storage::<8>::new(None));
        let vert_index = vert_index_storage.zeroed();
        *vert_index.cast::<i32>() = (*edge.cast::<i32>()).wrapping_mul(3i32);
        *vert_index.wrapping_add(4).cast::<i32>() =
            (*edge.wrapping_add(4).cast::<i32>()).wrapping_mul(3i32);
        let vert_vec_storage = std::pin::pin!(Storage::<32>::new(None));
        let vert_vec = vert_vec_storage.create(|dst| ffi::init_array_tvec4(dst));
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::tvec4_assign(
                vert_vec,
                tmp_2.create(|dst| {
                    ffi::init_tvec4(
                        dst,
                        view::elements::<4>(vertices)
                            .get((*vert_index.cast::<i32>()).wrapping_add(0i32) as u64),
                        view::elements::<4>(vertices)
                            .get((*vert_index.cast::<i32>()).wrapping_add(1i32) as u64),
                        view::elements::<4>(vertices)
                            .get((*vert_index.cast::<i32>()).wrapping_add(2i32) as u64),
                        tmp.put(1.0f32),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::tvec4_assign(
                vert_vec.wrapping_add(16),
                tmp_4.create(|dst| {
                    ffi::init_tvec4(
                        dst,
                        view::elements::<4>(vertices).get(
                            (*vert_index.wrapping_add(4).cast::<i32>()).wrapping_add(0i32) as u64,
                        ),
                        view::elements::<4>(vertices).get(
                            (*vert_index.wrapping_add(4).cast::<i32>()).wrapping_add(1i32) as u64,
                        ),
                        view::elements::<4>(vertices).get(
                            (*vert_index.wrapping_add(4).cast::<i32>()).wrapping_add(2i32) as u64,
                        ),
                        tmp_3.put(1.0f32),
                    );
                }),
            );
        }
        let mut quadric_error: f32 = 0i32 as f32;
        let total_quadric_storage = std::pin::pin!(Storage::<64>::new(None));
        let total_quadric = total_quadric_storage.create(|dst| {
            ffi::glm_detail_add(
                dst,
                view::elements::<64>(quadrics).get(*edge.cast::<i32>() as u64),
                view::elements::<64>(quadrics).get(*edge.wrapping_add(4).cast::<i32>() as u64),
            );
        });
        if *edge_tc.cast::<i32>() > *edge_tc.wrapping_add(4).cast::<i32>() {
            *pos.cast::<f32>() = 0.0f32;
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                quadric_error = ffi::glm_dot_2(
                    vert_vec,
                    tmp_5.create(|dst| {
                        ffi::glm_detail_star(dst, total_quadric, vert_vec);
                    }),
                );
            }
        } else {
            if *edge_tc.cast::<i32>() < *edge_tc.wrapping_add(4).cast::<i32>() {
                *pos.cast::<f32>() = 1.0f32;
                {
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    quadric_error = ffi::glm_dot_2(
                        vert_vec.wrapping_add(16),
                        tmp_6.create(|dst| {
                            ffi::glm_detail_star(dst, total_quadric, vert_vec.wrapping_add(16));
                        }),
                    );
                }
            } else {
                let mut best_err: f32 = 3.402_823_5E38_f32;
                {
                    let mut i: i32 = 0i32;
                    while i <= 10i32 {
                        {
                            let amount: f32 = (i as f32) * 0.1_f32;
                            let temp_vec_storage = std::pin::pin!(Storage::<16>::new(None));
                            let temp_vec = temp_vec_storage.create(|dst| {
                                ffi::init_tvec4_2(dst);
                            });
                            {
                                let mut j: i32 = 0i32;
                                while j < 3i32 {
                                    {
                                        *(ffi::tvec4_at(temp_vec, j as u64)).cast::<f32>() =
                                            (*(view::elements::<4>(vertices)
                                                .get((*vert_index.cast::<i32>()).wrapping_add(j)
                                                    as u64))
                                            .cast::<f32>()
                                                * (1.0f32 - amount))
                                                + (*(view::elements::<4>(vertices).get(
                                                    (*vert_index.wrapping_add(4).cast::<i32>())
                                                        .wrapping_add(j)
                                                        as u64,
                                                ))
                                                .cast::<f32>()
                                                    * amount);
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                            *(ffi::tvec4_at(temp_vec, 3i32 as u64)).cast::<f32>() = 1.0f32;
                            let err: f32 = {
                                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::glm_dot_2(
                                    temp_vec,
                                    tmp_7.create(|dst| {
                                        ffi::glm_detail_star(dst, total_quadric, temp_vec);
                                    }),
                                )
                            };
                            if (i == 0i32) || (err < best_err) {
                                best_err = err;
                                *pos.cast::<f32>() = amount;
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                quadric_error = best_err;
            }
        }
        quadric_error
    }
}

// WOLFIRE_SIMPLIFY::CalculateQuadrics
pub(crate) unsafe extern "C" fn wolfire_simplify_calculate_quadrics(
    quadrics: Ptr,
    vertices: Ptr,
    vert_indices: Ptr,
) {
    unsafe {
        let vert_tris_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_vert_tris)));
        let vert_tris = vert_tris_storage.create(|dst| {
            ffi::init_vert_tris(dst);
        });
        ffi::vert_tris_initialize(vert_tris, vertices, vert_indices);
        let num_verts: i32 = (view::elements::<4>(vertices).len()).wrapping_div(3i32 as u64) as i32;
        ffi::vector_clear_4(quadrics);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            ffi::vector_resize_7(
                quadrics,
                num_verts as u64,
                tmp_2.create(|dst| {
                    ffi::init_tmat4x4(dst, tmp.put(0.0f32));
                }),
            );
        }
        {
            let mut i: i32 = 0i32;
            let len: i32 = num_verts;
            while i < len {
                {
                    let num_tris: i32 = ffi::vert_tris_num_tris_connected_to_vert(vert_tris, i);
                    let tris: Ptr = ffi::vert_tris_get_tris_connected_to_vert(vert_tris, i);
                    {
                        let mut j: i32 = 0i32;
                        while j < num_tris {
                            {
                                let vec_storage = std::pin::pin!(Storage::<36>::new(None));
                                let vec = vec_storage.create(|dst| ffi::init_array_tvec3(dst));
                                let tri: i32 = (*(array_element::<4>(tris, j as isize))
                                    .cast::<i32>())
                                .wrapping_div(3i32);
                                {
                                    let mut k: i32 = 0i32;
                                    while k < 3i32 {
                                        {
                                            let vert_index: i32 =
                                                (*(view::elements::<4>(vert_indices)
                                                    .get(tri.wrapping_mul(3i32).wrapping_add(k)
                                                        as u64))
                                                .cast::<i32>())
                                                .wrapping_mul(3i32);
                                            {
                                                let tmp_3 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::tvec3_assign(
                                                    array_element::<12>(vec, k as isize),
                                                    tmp_3.create(|dst| {
                                                        ffi::init_tvec3(
                                                            dst,
                                                            view::elements::<4>(vertices)
                                                                .get(vert_index.wrapping_add(0i32)
                                                                    as u64),
                                                            view::elements::<4>(vertices)
                                                                .get(vert_index.wrapping_add(1i32)
                                                                    as u64),
                                                            view::elements::<4>(vertices)
                                                                .get(vert_index.wrapping_add(2i32)
                                                                    as u64),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        k = k.wrapping_add(1i32);
                                    }
                                }
                                let cross_prod_storage = std::pin::pin!(Storage::<12>::new(None));
                                let cross_prod = {
                                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                    cross_prod_storage.create(|dst| {
                                        ffi::glm_cross(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::glm_detail_sub(dst, vec.wrapping_add(24), vec);
                                            }),
                                            tmp_5.create(|dst| {
                                                ffi::glm_detail_sub(dst, vec.wrapping_add(12), vec);
                                            }),
                                        );
                                    })
                                };
                                let area: f32 = ffi::glm_length(cross_prod) * 0.5f32;
                                if area != 0.0f32 {
                                    let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let normal = normal_storage.create(|dst| {
                                        ffi::glm_normalize(dst, cross_prod);
                                    });
                                    let offset: f32 = ffi::glm_dot(normal, vec);
                                    let plane_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let plane = {
                                        let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                        plane_storage.create(|dst| {
                                            ffi::init_tvec4(
                                                dst,
                                                ffi::tvec3_at_2(normal, 0i32 as u64),
                                                ffi::tvec3_at_2(normal, 1i32 as u64),
                                                ffi::tvec3_at_2(normal, 2i32 as u64),
                                                tmp_6.put(offset * -1.0f32),
                                            );
                                        })
                                    };
                                    let quadric_storage = std::pin::pin!(Storage::<64>::new(None));
                                    let quadric = quadric_storage.create(|dst| {
                                        ffi::init_tmat4x4_2(dst);
                                    });
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        0i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 0i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 0i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        1i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 0i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 1i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 0i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 2i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 0i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 3i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        1i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 1i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 1i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 1i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 2i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 1i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 3i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 2i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 2i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 2i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 2i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 2i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 3i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 3i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(plane, 3i32 as u64))
                                        .cast::<f32>()
                                        * *(ffi::tvec4_at(plane, 3i32 as u64)).cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        0i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        1i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 2i32 as u64),
                                        0i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 2i32 as u64),
                                        1i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 3i32 as u64),
                                        0i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 0i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 3i32 as u64),
                                        1i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 1i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 3i32 as u64),
                                        2i32 as u64,
                                    ))
                                    .cast::<f32>() = *(ffi::tvec4_at(
                                        ffi::tmat4x4_at(quadric, 2i32 as u64),
                                        3i32 as u64,
                                    ))
                                    .cast::<f32>();
                                    {
                                        let mut a: i32 = 0i32;
                                        while a < 4i32 {
                                            {
                                                {
                                                    let mut b: i32 = 0i32;
                                                    while b < 4i32 {
                                                        {
                                                            {
                                                                let place = ffi::tvec4_at(
                                                                    ffi::tmat4x4_at(
                                                                        quadric, a as u64,
                                                                    ),
                                                                    b as u64,
                                                                );
                                                                *place.cast::<f32>() =
                                                                    *place.cast::<f32>() * area;
                                                            };
                                                        }
                                                        b = b.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                            a = a.wrapping_add(1i32);
                                        }
                                    }
                                    ffi::tmat4x4_add_assign(
                                        ffi::vector_at(quadrics, i as u64),
                                        quadric,
                                    );
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// WOLFIRE_SIMPLIFY::Process
pub(crate) unsafe extern "C" fn wolfire_simplify_process(
    model: Ptr,
    processed_model: Ptr,
    half_edges: Ptr,
    include_tex: bool,
) -> bool {
    unsafe {
        let model_input_storage =
            std::pin::pin!(Storage::<96>::new(Some(ffi::drop_simplify_model_input)));
        let model_input = model_input_storage.create(|dst| {
            ffi::init_simplify_model_input(dst);
        });
        // Prepare model to pass to simplify algorithm
        {
            let mut i: u64 = 0i32 as u64;
            let len: u64 = view::elements::<4>(model.add(MODEL_FACES)).len();
            while i < len {
                {
                    let vert_index: i32 = (*(view::elements::<4>(model.add(MODEL_FACES)).get(i))
                        .cast::<u32>())
                    .wrapping_mul(3i32 as u32) as i32;
                    {
                        let mut j: i32 = 0i32;
                        while j < 3i32 {
                            {
                                ffi::vector_push_back(
                                    model_input.add(SIMPLIFY_MODEL_INPUT_VERTICES),
                                    view::elements::<4>(model.add(MODEL_VERTICES))
                                        .get(vert_index.wrapping_add(j) as u64),
                                );
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    {
                        let tmp = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back_3(
                            model_input.add(SIMPLIFY_MODEL_INPUT_OLD_VERT_ID),
                            tmp.put(
                                *(view::elements::<4>(model.add(MODEL_FACES)).get(i)).cast::<u32>()
                                    as i32,
                            ),
                        );
                    }
                    if include_tex {
                        let tex_index: i32 =
                            (*(view::elements::<4>(model.add(MODEL_FACES)).get(i)).cast::<u32>())
                                .wrapping_mul(2i32 as u32) as i32;
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 2i32 {
                                {
                                    ffi::vector_push_back(
                                        model_input.add(SIMPLIFY_MODEL_INPUT_TEX_COORDS),
                                        view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                            .get(tex_index.wrapping_add(j_2) as u64),
                                    );
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_3(
                                model_input.add(SIMPLIFY_MODEL_INPUT_OLD_TEX_ID),
                                tmp_2.put(
                                    *(view::elements::<4>(model.add(MODEL_FACES)).get(i))
                                        .cast::<u32>() as i32,
                                ),
                            );
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 552)
                .bytes(b"Starting to simplify mesh...")
                .newline();
        }
        ffi::process_model(model_input, processed_model, 0.0f32, include_tex);
        ffi::generate_edge_pairs(processed_model, half_edges, include_tex)
    }
}

// WOLFIRE_SIMPLIFY::SimplifyMorphLOD
pub(crate) unsafe extern "C" fn wolfire_simplify_simplify_morph_lod(
    model_input: Ptr,
    lod: Ptr,
    vert_parent_vec: Ptr,
    tex_parent_vec: Ptr,
    lod_levels: i32,
) -> bool {
    unsafe {
        let include_tex: bool = true;
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 672)
                .bytes(b"Starting to simplify mesh...")
                .newline();
        }
        let processed_model_storage =
            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_simplify_model)));
        let processed_model = processed_model_storage.create(|dst| {
            ffi::init_simplify_model(dst);
        });
        let half_edges_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let half_edges = half_edges_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::process_model(model_input, processed_model, 0.0f32, include_tex);
        let edge_pair_res: bool =
            ffi::generate_edge_pairs(processed_model, half_edges, include_tex);
        if (edge_pair_res as i32) == (false as i32) {
            return false;
        }
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 681)
                .bytes(b"Calculating quadrics...")
                .newline();
        }
        // Calculate quadrics and edge error
        let quadrics_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let quadrics = quadrics_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        ffi::wolfire_simplify_calculate_quadrics(
            quadrics,
            processed_model.add(SIMPLIFY_MODEL_VERTICES),
            processed_model.add(SIMPLIFY_MODEL_VERT_INDICES),
        );
        ffi::calculate_edge_errors(half_edges, processed_model, quadrics, include_tex);
        // Add edges to heap
        let heap_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_multiset)));
        let heap = heap_storage.create(|dst| {
            ffi::init_multiset(dst);
        });
        let vert_edges_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let vert_edges = vert_edges_storage.create(|dst| {
            ffi::init_vector_8(
                dst,
                (view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let tex_edges_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let tex_edges = tex_edges_storage.create(|dst| {
            ffi::init_vector_8(
                dst,
                (view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_TEX_COORDS)).len())
                    .wrapping_div(2i32 as u64),
            );
        });
        ffi::init_heap(half_edges, heap, vert_edges, tex_edges, include_tex);
        // Get parents
        let vert_parents_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let vert_parents = vert_parents_storage.create(|dst| {
            ffi::init_vector_9(
                dst,
                (view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let tex_parents_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let tex_parents = tex_parents_storage.create(|dst| {
            ffi::init_vector_9(
                dst,
                (view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_TEX_COORDS)).len())
                    .wrapping_div(2i32 as u64),
            );
        });
        ffi::init_parents(vert_parents, tex_parents, include_tex);
        let mut curr_lod: i32 = 0i32;
        let mut tri_threshold: i32 = ffi::multiset_size(heap).wrapping_div(2i32 as u64) as i32;
        let last_lod_model_storage =
            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_simplify_model)));
        let last_lod_model = last_lod_model_storage.create(|dst| {
            ffi::init_simplify_model_2(dst, processed_model);
        });
        let working_model_storage =
            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_simplify_model)));
        let working_model = working_model_storage.create(|dst| {
            ffi::init_simplify_model_2(dst, processed_model);
        });
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 703)
                .bytes(b"Collapsing edges...")
                .newline();
        }
        while !ffi::multiset_empty(heap) {
            if (curr_lod < lod_levels) && ((ffi::multiset_size(heap) as i32) <= tri_threshold) {
                ffi::reconstruct_model(half_edges, working_model, include_tex);
                ffi::simplify_model_assign(
                    (array_element::<192>(lod, curr_lod as isize)).add(MORPH_MODEL_MODEL),
                    last_lod_model,
                );
                ffi::vector_resize_5(
                    (array_element::<192>(lod, curr_lod as isize)).add(MORPH_MODEL_VERT_TARGET),
                    view::elements::<4>(working_model.add(SIMPLIFY_MODEL_VERTICES)).len(),
                );
                let reverse_vert_parents_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let reverse_vert_parents = reverse_vert_parents_storage.create(|dst| {
                    ffi::init_vector_2(dst, view::elements::<24>(vert_parents).len());
                });
                let reverse_tex_parents_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let reverse_tex_parents = reverse_tex_parents_storage.create(|dst| {
                    ffi::init_vector_2(dst, view::elements::<24>(tex_parents).len());
                });
                {
                    let mut i: i32 = 0i32;
                    let len: i32 = view::elements::<24>(vert_parents).len() as i32;
                    while i < len {
                        {
                            {
                                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                                let iter = iter_storage.create(|dst| {
                                    ffi::list_begin(
                                        dst,
                                        view::elements::<24>(vert_parents).get(i as u64),
                                    );
                                });
                                while {
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::std_different(
                                        iter,
                                        tmp_4.create(|dst| {
                                            ffi::list_end(
                                                dst,
                                                view::elements::<24>(vert_parents).get(i as u64),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let pr: Ptr = ffi::list_iterator_star(iter);
                                        {
                                            let mut j: i32 = 0i32;
                                            while j < 3i32 {
                                                {
                                                    *(view::elements::<4>(
                                                        (array_element::<192>(
                                                            lod,
                                                            curr_lod as isize,
                                                        ))
                                                        .add(MORPH_MODEL_VERT_TARGET),
                                                    )
                                                    .get(
                                                        ((*pr.add(PARENT_RECORD_ID).cast::<i32>())
                                                            .wrapping_mul(3i32))
                                                        .wrapping_add(j)
                                                            as u64,
                                                    ))
                                                    .cast::<f32>() =
                                                        *(view::elements::<4>(
                                                            working_model
                                                                .add(SIMPLIFY_MODEL_VERTICES),
                                                        )
                                                        .get(i.wrapping_mul(3i32).wrapping_add(j)
                                                            as u64))
                                                        .cast::<f32>();
                                                }
                                                j = j.wrapping_add(1i32);
                                            }
                                        }
                                        *(view::elements::<4>(reverse_vert_parents)
                                            .get(*pr.add(PARENT_RECORD_ID).cast::<i32>() as u64))
                                        .cast::<i32>() = i;
                                    }
                                    ffi::list_iterator_next(iter);
                                }
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                ffi::vector_resize_5(
                    (array_element::<192>(lod, curr_lod as isize)).add(MORPH_MODEL_TEX_TARGET),
                    view::elements::<4>(working_model.add(SIMPLIFY_MODEL_TEX_COORDS)).len(),
                );
                {
                    let mut i_2: i32 = 0i32;
                    let len_2: i32 = view::elements::<24>(tex_parents).len() as i32;
                    while i_2 < len_2 {
                        {
                            {
                                let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let iter_2 = iter_2_storage.create(|dst| {
                                    ffi::list_begin(
                                        dst,
                                        view::elements::<24>(tex_parents).get(i_2 as u64),
                                    );
                                });
                                while {
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::std_different(
                                        iter_2,
                                        tmp_5.create(|dst| {
                                            ffi::list_end(
                                                dst,
                                                view::elements::<24>(tex_parents).get(i_2 as u64),
                                            );
                                        }),
                                    )
                                } {
                                    {
                                        let pr_2: Ptr = ffi::list_iterator_star(iter_2);
                                        {
                                            let mut j_2: i32 = 0i32;
                                            while j_2 < 2i32 {
                                                {
                                                    *(view::elements::<4>(
                                                        (array_element::<192>(
                                                            lod,
                                                            curr_lod as isize,
                                                        ))
                                                        .add(MORPH_MODEL_TEX_TARGET),
                                                    )
                                                    .get(
                                                        ((*pr_2
                                                            .add(PARENT_RECORD_ID)
                                                            .cast::<i32>())
                                                        .wrapping_mul(2i32))
                                                        .wrapping_add(j_2)
                                                            as u64,
                                                    ))
                                                    .cast::<f32>() = *(view::elements::<4>(
                                                        working_model
                                                            .add(SIMPLIFY_MODEL_TEX_COORDS),
                                                    )
                                                    .get(i_2.wrapping_mul(2i32).wrapping_add(j_2)
                                                        as u64))
                                                    .cast::<f32>();
                                                }
                                                j_2 = j_2.wrapping_add(1i32);
                                            }
                                        }
                                        *(view::elements::<4>(reverse_tex_parents).get(
                                            *pr_2.add(PARENT_RECORD_ID).cast::<i32>() as u64,
                                        ))
                                        .cast::<i32>() = i_2;
                                    }
                                    ffi::list_iterator_next(iter_2);
                                }
                            }
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                ffi::vector_assign_2(
                    array_element::<24>(vert_parent_vec, curr_lod as isize),
                    vert_parents,
                );
                ffi::vector_assign_2(
                    array_element::<24>(tex_parent_vec, curr_lod as isize),
                    tex_parents,
                );
                {
                    let range3: Ptr = working_model.add(SIMPLIFY_MODEL_VERT_INDICES);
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
                            let vert_indice: Ptr = view::cursor(begin3);
                            {
                                if ffi::list_empty(
                                    view::elements::<24>(vert_parents)
                                        .get(*vert_indice.cast::<i32>() as u64),
                                ) {
                                    *vert_indice.cast::<i32>() =
                                        *(view::elements::<4>(reverse_vert_parents)
                                            .get(*vert_indice.cast::<i32>() as u64))
                                        .cast::<i32>();
                                }
                            }
                        }
                        view::advance_cursor(begin3, 4);
                    }
                }
                {
                    let range3_2: Ptr = working_model.add(SIMPLIFY_MODEL_TEX_INDICES);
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
                            let tex_indice: Ptr = view::cursor(begin3_2);
                            {
                                if ffi::list_empty(
                                    view::elements::<24>(tex_parents)
                                        .get(*tex_indice.cast::<i32>() as u64),
                                ) {
                                    *tex_indice.cast::<i32>() =
                                        *(view::elements::<4>(reverse_tex_parents)
                                            .get(*tex_indice.cast::<i32>() as u64))
                                        .cast::<i32>();
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 4);
                    }
                }
                curr_lod = curr_lod.wrapping_add(1i32);
                if curr_lod == lod_levels {
                    break;
                }
                ffi::simplify_model_assign(last_lod_model, working_model);
                tri_threshold = tri_threshold.wrapping_div(2i32);
            }
            let lowest_err_edge: Ptr = {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                *((ffi::rb_tree_const_iterator_get(tmp_6.create(|dst| {
                    ffi::multiset_begin(dst, heap);
                })))
                .add(HALF_EDGE_NODE_EDGE))
                .cast::<Ptr>()
            };
            if *lowest_err_edge.add(HALF_EDGE_VALID).cast::<bool>() {
                ffi::collapse_edge(
                    heap,
                    lowest_err_edge,
                    working_model.add(SIMPLIFY_MODEL_VERTICES),
                    working_model.add(SIMPLIFY_MODEL_TEX_COORDS),
                    quadrics,
                    vert_parents,
                    tex_parents,
                    vert_edges,
                    tex_edges,
                    include_tex,
                );
            } else {
                {
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_8.create(|dst| {
                        ffi::multiset_erase(
                            dst,
                            heap,
                            tmp_7.create(|dst| {
                                ffi::multiset_begin(dst, heap);
                            }),
                        );
                    });
                }
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"simplify.cpp", 752)
                .bytes(b"Simplification completed.")
                .newline();
        }
        true
    }
}

const UNDEFINED_ERROR: f32 = -1.0;
