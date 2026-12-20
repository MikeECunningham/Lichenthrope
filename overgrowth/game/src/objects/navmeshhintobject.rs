//! Objects/navmeshhintobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmeshhintobject.cpp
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
#[path = "bindings/navmeshhintobject.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, copy_bytes, view, zero_bytes};

const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_BOX_COLOR: usize = 48;
const NAVMESH_HINT_OBJECT_CROSS_MARKING: usize = 664;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const OBJECT_EDITOR_VISIBLE: usize = 88;
const NAVMESH_HINT_OBJECT_UNIT_BOX_VBO: usize = 648;
const OBJECT_SELECTED: usize = 352;
const K_IN_GAME: u32 = 0u32;
const K_PREVIEW_CAMERA: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const DELETE_ON_DRAW: u32 = 0u32;

// NavmeshHintObject::NavmeshHintObject
pub(crate) unsafe extern "C" fn initialize_navmesh_hint_object_navmesh_hint_object(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp_2.create(|dst| {
                (view::Components::<4>([0.4_f32, 0.4_f32, 0.9_f32, 1.0f32])).store(dst);
            }))
            .store(this.add(OBJECT_BOX_COLOR));
        }
        let corners_storage = std::pin::pin!(Storage::<96>::new(None));
        let corners = corners_storage.create(|dst| {
            {
                zero_bytes(dst, 96);
                (view::Components::<3>([0.5f32, 0.5f32, 0.5f32])).store(dst.add(0));
                (view::Components::<3>([0.5f32, 0.5f32, -0.5f32])).store(dst.add(12));
                (view::Components::<3>([-0.5f32, 0.5f32, -0.5f32])).store(dst.add(24));
                (view::Components::<3>([-0.5f32, 0.5f32, 0.5f32])).store(dst.add(36));
                (view::Components::<3>([0.5f32, -0.5f32, 0.5f32])).store(dst.add(48));
                (view::Components::<3>([0.5f32, -0.5f32, -0.5f32])).store(dst.add(60));
                (view::Components::<3>([-0.5f32, -0.5f32, -0.5f32])).store(dst.add(72));
                (view::Components::<3>([-0.5f32, -0.5f32, 0.5f32])).store(dst.add(84));
            };
        });
        {
            let mut i: i32 = 0i32;
            while i < 8i32 {
                {
                    {
                        let mut k: i32 = i.wrapping_add(1i32);
                        while k < 8i32 {
                            {
                                if i != k {
                                    if ((*((array_element::<12>(corners, i as isize))
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        == *((array_element::<12>(corners, k as isize))
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>())
                                        || (*((array_element::<12>(corners, i as isize))
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            == *((array_element::<12>(corners, k as isize))
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()))
                                        || (*((array_element::<12>(corners, i as isize))
                                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            == *((array_element::<12>(corners, k as isize))
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>())
                                    {
                                        ffi::vector_push_back(
                                            this.add(NAVMESH_HINT_OBJECT_CROSS_MARKING),
                                            array_element::<12>(corners, i as isize),
                                        );
                                        ffi::vector_push_back(
                                            this.add(NAVMESH_HINT_OBJECT_CROSS_MARKING),
                                            array_element::<12>(corners, k as isize),
                                        );
                                    }
                                }
                            }
                            k = k.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// NavmeshHintObject::Draw
pub(crate) unsafe extern "C" fn navmesh_hint_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_navmesh_hint_object_draw().cast::<bool>() {
            return;
        }
        // Check if we should be drawn.
        if (((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() as i32)
            == (K_IN_GAME as i32))
            || ffi::graphics_media_mode(ffi::graphics_instance()))
            || (ffi::camera_get_flags(ffi::active_cameras_get()) == (K_PREVIEW_CAMERA as i32))
        {
        } else {
            if *this.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() {
                if !(ffi::vbo_container_valid(ffi::reference_counter_get(
                    this.add(NAVMESH_HINT_OBJECT_UNIT_BOX_VBO),
                ))) {
                    ffi::vbo_container_fill(
                        ffi::reference_counter_get(this.add(NAVMESH_HINT_OBJECT_UNIT_BOX_VBO)),
                        ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                        (view::elements::<12>(this.add(NAVMESH_HINT_OBJECT_CROSS_MARKING)).len())
                            .wrapping_mul(12u64) as u32,
                        view::elements::<12>(this.add(NAVMESH_HINT_OBJECT_CROSS_MARKING))
                            .get(0i32 as u64),
                    );
                }
                let draw_color_storage = std::pin::pin!(Storage::<16>::new(None));
                let draw_color = draw_color_storage.create(|dst| {
                    copy_bytes(this.add(OBJECT_BOX_COLOR), dst, 16);
                });
                {
                    let place = draw_color.wrapping_offset((3i32 as isize).wrapping_mul(4));
                    *place.cast::<f32>() = *place.cast::<f32>()
                        * (if *this.add(OBJECT_SELECTED).cast::<u32>() != 0u32 {
                            1.0f32
                        } else {
                            0.2_f32
                        });
                };
                ffi::debug_draw_add_line_object(
                    ffi::debug_draw_instance(),
                    this.add(NAVMESH_HINT_OBJECT_UNIT_BOX_VBO),
                    ffi::object_get_transform(this),
                    draw_color,
                    DELETE_ON_DRAW,
                );
            }
        }
    }
}

// NavmeshHintObject::GetDesc
pub(crate) unsafe extern "C" fn navmesh_hint_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
    }
}

// NavmeshHintObject::SetFromDesc
pub(crate) unsafe extern "C" fn navmesh_hint_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe { ffi::object_set_from_desc(this, desc) }
}

// NavmeshHintObject::Initialize
pub(crate) unsafe extern "C" fn navmesh_hint_object_initialize(_this: Ptr) -> bool {
    true
}

pub(in crate::objects) mod lifetime;
