//! Graphics/pxdebugdraw from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: pxdebugdraw.cpp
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
#[path = "bindings/pxdebugdraw.rs"]
mod ffi;
/// Script overload with the engine's default opaque white text.
pub(crate) unsafe fn add_white_text(
    this: Ptr,
    position: Ptr,
    content: Ptr,
    scale: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    let mut white = [1.0_f32; 4];
    unsafe {
        debug_draw_add_text(
            this,
            position,
            content,
            scale,
            lifespan,
            flags,
            white.as_mut_ptr().cast(),
        )
    }
}
mod element;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const DEBUG_DRAW_ELEMENTS: usize = 312;
const PAIR_SECOND: usize = 8;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const DEBUG_DRAW_DELETE_ON_UPDATE: usize = 48;
const DEBUG_DRAW_DELETE_ON_DRAW: usize = 136;
const TEMP_LINES_VERTS: usize = 64;
const DEBUG_DRAW_ELEMENT_TYPE: usize = 20;
const DEBUG_DRAW_ELEMENT_VISIBLE: usize = 16;
const PAIR_FIRST: usize = 0;
const DEBUG_DRAW_ELEMENT_FADE_AMOUNT: usize = 24;
const DEBUG_DRAW_FREE_IDS: usize = 224;
const DEBUG_DRAW_ID_INDEX: usize = 304;
const DEBUG_DRAW_MESH_EDGES_MAP: usize = 0;
const MODEL_FACES: usize = 200;
const MODEL_VERTICES: usize = 8;
const PAIR_SECOND_2: usize = 32;
const DEBUG_DRAW_WIRE_VBO: usize = 32;
const DEBUG_DRAW_WIRE_OPACITY: usize = 128;
const DEBUG_DRAW_WIRE_TRANSFORM: usize = 48;
const DEBUG_DRAW_TEXT_SCALE: usize = 364;
const DEBUG_DRAW_TEXT_TRANSFORM: usize = 300;
const DEBUG_DRAW_TEXT_TEXT: usize = 28;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const TEXT_ATLAS_RENDERER_NUM_CHARACTERS: usize = 0;
const TEXT_METRICS_BOUNDS: usize = 8;
const DEBUG_DRAW_TEXT_COLOR: usize = 284;
const DEBUG_DRAW_ELEMENT_FLAGS: usize = 12;
const DEBUG_DRAW_POINT_TRANSFORM: usize = 44;
const DEBUG_DRAW_POINT_COLOR: usize = 28;
const DEBUG_DRAW_BILLBOARD_REF: usize = 28;
const DEBUG_DRAW_BILLBOARD_POSITION: usize = 32;
const DEBUG_DRAW_BILLBOARD_SCALE: usize = 60;
const DEBUG_DRAW_BILLBOARD_MODE: usize = 64;
const DEBUG_DRAW_BILLBOARD_COLOR: usize = 44;
const DEBUG_DRAW_WIRE_COLOR: usize = 112;
const DEBUG_DRAW_STIPPLE_MESH_TRANSFORM: usize = 48;
const DEBUG_DRAW_STIPPLE_MESH_VBO: usize = 32;
const DEBUG_DRAW_RIBBON_RIBBON_POINTS: usize = 32;
const RIBBON_POINT_POS: usize = 0;
const RIBBON_POINT_COLOR: usize = 12;
const RIBBON_POINT_WIDTH: usize = 28;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const TEMP_LINES_VBO: usize = 0;
const K_PREVIEW_CAMERA: u32 = 2u32;
const K_RIBBON: u32 = 4u32;
const DELETE_ON_DRAW: u32 = 0u32;
const FADE: u32 = 2u32;
const DELETE_ON_UPDATE: u32 = 1u32;
const DD_NO_FLAG: u32 = 0u32;
const ERROR: u32 = 16u32;
const MDL_SIMPLE: u32 = 2u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STREAM: u32 = 16u32;
const DD_DASHED: u32 = 16u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_LINE: u32 = 5u32;
const K_VBO_STATIC: u32 = 4u32;
const K_LINES: u32 = 6u32;
const PERSISTENT: u32 = 3u32;
const K_WIRE_CYLINDER: u32 = 13u32;
const K_WIRE_SPHERE: u32 = 10u32;
const K_TEXT: u32 = 2u32;
const K_TEXT_ATLAS_MONO: u32 = 0u32;
const K_TEXT_SHADOW: u32 = 1u32;
const K_UNDEFINED: u32 = 0u32;
const WARNING: u32 = 8u32;
const K_WIRE: u32 = 1u32;
const K_WIRE_BOX: u32 = 11u32;
const K_POINT: u32 = 9u32;
const K_WIRE_MESH: u32 = 7u32;
const K_CIRCLE: u32 = 12u32;
const K_BILLBOARD: u32 = 3u32;
const DD_XRAY: u32 = 1u32;
const DD_COLOR: u32 = 4u32;
const K_VBO_FRAME: u32 = 64u32;

// DebugDraw::~DebugDraw
pub(crate) unsafe extern "C" fn destroy_debug_draw_debug_draw(this: Ptr) {
    unsafe {
        ffi::debug_draw_dispose(this);
        // Reverse construction order. Element pointers were retired above.
        view::records::WORD.deque_release(this.add(DEBUG_DRAW_FREE_IDS));
        for field in [DEBUG_DRAW_DELETE_ON_DRAW, DEBUG_DRAW_DELETE_ON_UPDATE] {
            let lines = this.add(field);
            view::owners::free(lines.add(TEMP_LINES_VERTS));
            ffi::drop_vbo_ring_container(lines);
        }
        view::tree_ops::release_debug_meshes(this.add(DEBUG_DRAW_MESH_EDGES_MAP));
    }
}

// DebugDraw::Dispose
pub(crate) unsafe extern "C" fn debug_draw_dispose(this: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_begin(dst, this.add(DEBUG_DRAW_ELEMENTS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(DEBUG_DRAW_ELEMENTS));
                }),
            )
        } {
            {
                let element: Ptr = *ffi::rb_tree_iterator_star(iter)
                    .add(PAIR_SECOND)
                    .cast::<Ptr>();
                ffi::delete_debug_draw_element(element);
            }
            ffi::rb_tree_iterator_next(iter);
        }
        ffi::map_clear(this.add(DEBUG_DRAW_ELEMENTS));
    }
}

// DebugDraw::Draw
pub(crate) unsafe extern "C" fn debug_draw_draw(this: Ptr) {
    unsafe {
        let mut editor_draw: bool = true;
        if (ffi::graphics_media_mode(ffi::graphics_instance())
            || (ffi::camera_get_flags(ffi::active_cameras_get()) == (K_PREVIEW_CAMERA as i32)))
            || ffi::map_empty(this.add(DEBUG_DRAW_ELEMENTS))
        {
            editor_draw = false;
        }
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(ffi::graphics_instance(), gl_state);
        if !(*ffi::global_g_debug_runtime_disable_debug_draw().cast::<bool>()) {
            ffi::temp_lines_draw(this.add(DEBUG_DRAW_DELETE_ON_UPDATE));
            ffi::temp_lines_draw(this.add(DEBUG_DRAW_DELETE_ON_DRAW));
        }
        ffi::vector_clear(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS));
        let mut old_key: i32 = 1i32.wrapping_neg();
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_begin(dst, this.add(DEBUG_DRAW_ELEMENTS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(DEBUG_DRAW_ELEMENTS));
                }),
            )
        } {
            let element: Ptr = *ffi::rb_tree_iterator_star(iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>();
            if (!(*ffi::global_g_debug_runtime_disable_debug_draw().cast::<bool>())
                && (((*element.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() as i32)
                    == (K_RIBBON as i32))
                    || editor_draw))
                && *element.add(DEBUG_DRAW_ELEMENT_VISIBLE).cast::<bool>()
            {
                let _p99 = crate::graphics::frame_timers::gpu_zone(c"Draw element");
                ffi::graphics_set_depth_test(ffi::graphics_instance(), true);
                ffi::debug_draw_element_draw(element);
            }
            if (*ffi::debug_draw_element_get_lifespan(element).cast::<u32>() as i32)
                == (DELETE_ON_DRAW as i32)
            {
                ffi::delete_debug_draw_element(element);
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_4.create(|dst| {
                        ffi::map_erase(
                            dst,
                            this.add(DEBUG_DRAW_ELEMENTS),
                            tmp_3.create(|dst| {
                                copy_bytes(iter, dst, 8);
                            }),
                        );
                    });
                }
                if old_key == 1i32.wrapping_neg() {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            iter,
                            tmp_5.create(|dst| {
                                ffi::map_begin(dst, this.add(DEBUG_DRAW_ELEMENTS));
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            iter,
                            ffi::rb_tree_iterator_next(tmp_6.create(|dst| {
                                ffi::map_find(
                                    dst,
                                    this.add(DEBUG_DRAW_ELEMENTS),
                                    (&raw mut old_key).cast::<u8>(),
                                );
                            })),
                        );
                    }
                }
            } else {
                old_key = *ffi::rb_tree_iterator_star(iter)
                    .add(PAIR_FIRST)
                    .cast::<i32>();
                ffi::rb_tree_iterator_next(iter);
            }
        }
    }
}

// DebugDraw::Update
pub(crate) unsafe extern "C" fn debug_draw_update(this: Ptr, timestep: f32) {
    unsafe {
        ffi::vector_clear(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS));
        let mut old_key: i32 = 1i32.wrapping_neg();
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_begin(dst, this.add(DEBUG_DRAW_ELEMENTS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(DEBUG_DRAW_ELEMENTS));
                }),
            )
        } {
            let element: Ptr = *ffi::rb_tree_iterator_star(iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>();
            if (*ffi::debug_draw_element_get_lifespan(element).cast::<u32>() as i32)
                == (FADE as i32)
            {
                {
                    let place = element.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT);
                    *place.cast::<f32>() = *place.cast::<f32>() + timestep;
                };
            }
            let to_delete: bool = ((*ffi::debug_draw_element_get_lifespan(element).cast::<u32>()
                as i32)
                == (DELETE_ON_UPDATE as i32))
                || (*element.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT).cast::<f32>() >= 1.0f32);
            if to_delete {
                ffi::delete_debug_draw_element(element);
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_3.create(|dst| {
                        ffi::map_erase(
                            dst,
                            this.add(DEBUG_DRAW_ELEMENTS),
                            tmp_2.create(|dst| {
                                copy_bytes(iter, dst, 8);
                            }),
                        );
                    });
                }
                if old_key == 1i32.wrapping_neg() {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            iter,
                            tmp_4.create(|dst| {
                                ffi::map_begin(dst, this.add(DEBUG_DRAW_ELEMENTS));
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            iter,
                            ffi::rb_tree_iterator_next(tmp_5.create(|dst| {
                                ffi::map_find(
                                    dst,
                                    this.add(DEBUG_DRAW_ELEMENTS),
                                    (&raw mut old_key).cast::<u8>(),
                                );
                            })),
                        );
                    }
                }
            } else {
                old_key = *ffi::rb_tree_iterator_star(iter)
                    .add(PAIR_FIRST)
                    .cast::<i32>();
                ffi::rb_tree_iterator_next(iter);
            }
        }
    }
}

// DebugDraw::Remove
pub(crate) unsafe extern "C" fn debug_draw_remove(this: Ptr, mut which: i32) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::rb_tree_iterator_assign(
                iter,
                tmp_2.create(|dst| {
                    ffi::map_find(
                        dst,
                        this.add(DEBUG_DRAW_ELEMENTS),
                        (&raw mut which).cast::<u8>(),
                    );
                }),
            );
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_3.create(|dst| {
                    ffi::map_end(dst, this.add(DEBUG_DRAW_ELEMENTS));
                }),
            )
        } {
            ffi::queue_push(
                this.add(DEBUG_DRAW_FREE_IDS),
                ffi::rb_tree_iterator_star(iter).add(PAIR_FIRST),
            );
            let element: Ptr = *ffi::rb_tree_iterator_star(iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>();
            ffi::delete_debug_draw_element(element);
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                tmp_5.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(DEBUG_DRAW_ELEMENTS),
                        tmp_4.create(|dst| {
                            copy_bytes(iter, dst, 8);
                        }),
                    );
                });
            }
        }
    }
}

// DebugDraw::AddElement
pub(crate) unsafe extern "C" fn debug_draw_add_element(
    this: Ptr,
    mut element: Ptr,
    mut lifespan: u32,
) -> i32 {
    unsafe {
        let mut new_id: i32 = 0i32;
        if ffi::queue_empty(this.add(DEBUG_DRAW_FREE_IDS)) {
            new_id = {
                let place = this.add(DEBUG_DRAW_ID_INDEX);
                let previous = *place.cast::<i32>();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                previous
            };
        } else {
            new_id = *(ffi::queue_front(this.add(DEBUG_DRAW_FREE_IDS))).cast::<i32>();
            ffi::queue_pop(this.add(DEBUG_DRAW_FREE_IDS));
        }
        ffi::debug_draw_element_set_lifespan(element, (&raw mut lifespan).cast::<u8>());
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            tmp_3.create(|dst| {
                ffi::map_insert(
                    dst,
                    this.add(DEBUG_DRAW_ELEMENTS),
                    tmp_2.create(|dst| {
                        ffi::init_pair(
                            dst,
                            (&raw mut new_id).cast::<u8>(),
                            (&raw mut element).cast::<u8>(),
                        );
                    }),
                );
            });
        }
        new_id
    }
}

// DebugDraw::DebugDraw
pub(crate) unsafe extern "C" fn initialize_debug_draw_debug_draw(this: Ptr) {
    unsafe {
        ffi::init_map(this.add(DEBUG_DRAW_MESH_EDGES_MAP));
        for field in [DEBUG_DRAW_DELETE_ON_UPDATE, DEBUG_DRAW_DELETE_ON_DRAW] {
            let lines = this.add(field);
            crate::graphics::vboringcontainer::new_ring(lines, 1024 * 1024, 82);
            view::owners::vector(lines.add(TEMP_LINES_VERTS));
        }
        ffi::init_queue(this.add(DEBUG_DRAW_FREE_IDS));
        *this.add(DEBUG_DRAW_ID_INDEX).cast::<i32>() = 0i32;
        ffi::init_map_2(this.add(DEBUG_DRAW_ELEMENTS));
    }
}

// DebugDraw::AddLine
pub(crate) unsafe extern "C" fn debug_draw_add_line(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        if ((lifespan as i32) == (DELETE_ON_UPDATE as i32))
            && ((*flags.cast::<u32>() as i32) == (DD_NO_FLAG as i32))
        {
            let start_count: u64 =
                view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS))
                    .len();
            ffi::vector_resize(
                this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS),
                start_count.wrapping_add(14i32 as u64),
            );
            ffi::memcpy(
                view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS))
                    .get(start_count.wrapping_add(0i32 as u64)),
                start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                12u64,
            );
            ffi::memcpy(
                view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS))
                    .get(start_count.wrapping_add(3i32 as u64)),
                start_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                16u64,
            );
            ffi::memcpy(
                view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS))
                    .get(start_count.wrapping_add(7i32 as u64)),
                end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                12u64,
            );
            ffi::memcpy(
                view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_UPDATE).add(TEMP_LINES_VERTS))
                    .get(start_count.wrapping_add(10i32 as u64)),
                end_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                16u64,
            );
            1i32.wrapping_neg()
        } else {
            if ((lifespan as i32) == (DELETE_ON_DRAW as i32))
                && ((*flags.cast::<u32>() as i32) == (DD_NO_FLAG as i32))
            {
                let start_count_2: u64 =
                    view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS))
                        .len();
                ffi::vector_resize(
                    this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS),
                    start_count_2.wrapping_add(14i32 as u64),
                );
                ffi::memcpy(
                    view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS))
                        .get(start_count_2.wrapping_add(0i32 as u64)),
                    start.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    12u64,
                );
                ffi::memcpy(
                    view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS))
                        .get(start_count_2.wrapping_add(3i32 as u64)),
                    start_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    16u64,
                );
                ffi::memcpy(
                    view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS))
                        .get(start_count_2.wrapping_add(7i32 as u64)),
                    end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    12u64,
                );
                ffi::memcpy(
                    view::elements::<4>(this.add(DEBUG_DRAW_DELETE_ON_DRAW).add(TEMP_LINES_VERTS))
                        .get(start_count_2.wrapping_add(10i32 as u64)),
                    end_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    16u64,
                );
                1i32.wrapping_neg()
            } else {
                let element: Ptr =
                    ffi::new_debug_draw_line(start, end, start_color, end_color, flags);
                ffi::debug_draw_add_element(this, element, lifespan)
            }
        }
    }
}

// DebugDraw::AddLine
pub(crate) unsafe extern "C" fn debug_draw_add_line_2(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        // sync_attach_3 vore coolt att skicka över detta
        // om vi kommer från sync_attach_1
        ffi::debug_draw_add_line(this, start, end, color, color, lifespan, flags)
    }
}

// DebugDraw::AddRibbon
pub(crate) unsafe extern "C" fn debug_draw_add_ribbon(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    start_width: f32,
    end_width: f32,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_ribbon(
            start,
            end,
            start_color,
            end_color,
            start_width,
            end_width,
            flags,
        );
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddRibbon
pub(crate) unsafe extern "C" fn debug_draw_add_ribbon_2(
    this: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_ribbon_2(flags);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddPoint
pub(crate) unsafe extern "C" fn debug_draw_add_point(
    this: Ptr,
    point: Ptr,
    color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_point(point, color, flags);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddWireSphere
pub(crate) unsafe extern "C" fn debug_draw_add_wire_sphere(
    this: Ptr,
    position: Ptr,
    radius: f32,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        if radius == 0.0f32 {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Creating debug draw sphere with radius zero"),
            );
        }
        let element: Ptr = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::new_debug_draw_wire_sphere(
                position,
                radius,
                tmp.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
                color,
            )
        };
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddText
pub(crate) unsafe extern "C" fn debug_draw_add_text(
    this: Ptr,
    position: Ptr,
    content: Ptr,
    scale: Ptr,
    lifespan: u32,
    flags: Ptr,
    color: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_text(position, scale, content, flags, color);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::SetPosition
pub(crate) unsafe extern "C" fn debug_draw_set_position(this: Ptr, id: i32, position: Ptr) -> bool {
    unsafe {
        let element: Ptr = ffi::debug_draw_get_element(this, id);
        if !element.is_null() {
            ffi::debug_draw_element_set_position(element, position)
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"pxdebugdraw.cpp", 253)
                    .bytes(b"No element with id ")
                    .number((id) as i32)
                    .newline();
            }
            false
        }
    }
}

// DebugDraw::SetVisible
pub(crate) unsafe extern "C" fn debug_draw_set_visible(this: Ptr, id: i32, visible: bool) -> bool {
    unsafe {
        let element: Ptr = ffi::debug_draw_get_element(this, id);
        if !element.is_null() {
            *element.add(DEBUG_DRAW_ELEMENT_VISIBLE).cast::<bool>() = visible;
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"pxdebugdraw.cpp", 264)
                    .bytes(b"No element with id ")
                    .number((id) as i32)
                    .newline();
            }
            false
        }
    }
}

// DebugDraw::GetElement
pub(crate) unsafe extern "C" fn debug_draw_get_element(this: Ptr, mut id: i32) -> Ptr {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(DEBUG_DRAW_ELEMENTS),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(DEBUG_DRAW_ELEMENTS));
                }),
            )
        } {
            *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>()
        } else {
            NULL
        }
    }
}

// DebugDraw::AddWireBox
pub(crate) unsafe extern "C" fn debug_draw_add_wire_box(
    this: Ptr,
    position: Ptr,
    dimensions: Ptr,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_wire_box(position, dimensions, color);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddWireCylinder
pub(crate) unsafe extern "C" fn debug_draw_add_wire_cylinder(
    this: Ptr,
    position: Ptr,
    radius: f32,
    height: f32,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_wire_cylinder(position, radius, height, color);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddWireScaledSphere
pub(crate) unsafe extern "C" fn debug_draw_add_wire_scaled_sphere(
    this: Ptr,
    position: Ptr,
    radius: f32,
    scale: Ptr,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_wire_sphere(position, radius, scale, color);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddWireMesh
pub(crate) unsafe extern "C" fn debug_draw_add_wire_mesh(
    this: Ptr,
    path: Ptr,
    transform: Ptr,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        let vbo_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
        let vbo = vbo_storage.create(|dst| {
            ffi::init_reference_counter(dst);
        });
        let vertices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let vertices = vertices_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let me_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let me_iter = me_iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(DEBUG_DRAW_MESH_EDGES_MAP), path);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                me_iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(DEBUG_DRAW_MESH_EDGES_MAP));
                }),
            )
        } {
            let model_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
            let model = model_storage.create(|dst| {
                ffi::init_model(dst);
            });
            ffi::model_load_obj(model, path, MDL_SIMPLE as i8);
            ffi::model_remove_duplicated_verts(model);
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64)
                    < ((view::elements::<4>(model.add(MODEL_FACES)).len())
                        .wrapping_div(3i32 as u64))
                    .wrapping_mul(3i32 as u64)
                {
                    {
                        {
                            let mut j: u32 = 0i32 as u32;
                            while j < (3i32 as u32) {
                                {
                                    let f: i32 = *(view::elements::<4>(model.add(MODEL_FACES))
                                        .get(i.wrapping_add(j) as u64))
                                    .cast::<u32>()
                                        as i32;
                                    let s: i32 = *(view::elements::<4>(model.add(MODEL_FACES)).get(
                                        i.wrapping_add(
                                            (j.wrapping_add(1i32 as u32)).wrapping_rem(3i32 as u32),
                                        ) as u64,
                                    ))
                                    .cast::<u32>()
                                        as i32;
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::vector_push_back(
                                            vertices,
                                            tmp_2.create(|dst| {
                                                (view::Components::<3>([
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(f.wrapping_mul(3i32).wrapping_add(0i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(f.wrapping_mul(3i32).wrapping_add(1i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(f.wrapping_mul(3i32).wrapping_add(2i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            }),
                                        );
                                    }
                                    {
                                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::vector_push_back(
                                            vertices,
                                            tmp_3.create(|dst| {
                                                (view::Components::<3>([
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(s.wrapping_mul(3i32).wrapping_add(0i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(s.wrapping_mul(3i32).wrapping_add(1i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(s.wrapping_mul(3i32).wrapping_add(2i32)
                                                        as u64))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            }),
                                        );
                                    }
                                }
                                j = j.wrapping_add(1u32);
                            }
                        }
                    }
                    i = i.wrapping_add(3i32 as u32);
                }
            }
            // One of the few cases in this codebase where kVBOStream makes sense
            // (Creating the buffer, filling it once, reading a couple of times then destroying, as per spec)
            ffi::vbo_container_fill(
                ffi::reference_counter_get(vbo),
                ((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) as i8,
                (view::elements::<12>(vertices).len()).wrapping_mul(12u64) as u32,
                view::elements::<12>(vertices).get(0i32 as u64),
            );
            ffi::reference_counter_assign(
                ffi::map_at(this.add(DEBUG_DRAW_MESH_EDGES_MAP), path),
                vbo,
            );
        } else {
            ffi::reference_counter_assign(
                vbo,
                ffi::rb_tree_iterator_get_2(me_iter).add(PAIR_SECOND_2),
            );
        }
        let element: Ptr = ffi::new_debug_draw_wire_mesh(vbo, transform, color);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddLineObject
pub(crate) unsafe extern "C" fn debug_draw_add_line_object(
    this: Ptr,
    vbo: Ptr,
    transform: Ptr,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    unsafe {
        let element: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::new_debug_draw_wire(vbo, transform, color, tmp.put(DD_NO_FLAG))
        };
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddLines
pub(crate) unsafe extern "C" fn debug_draw_add_lines(
    this: Ptr,
    vertices: Ptr,
    indices: Ptr,
    color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_lines(vertices, indices, color, flags);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddLines
pub(crate) unsafe extern "C" fn debug_draw_add_lines_2(
    this: Ptr,
    vertices: Ptr,
    color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_lines_2(vertices, color, flags);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddCircle
pub(crate) unsafe extern "C" fn debug_draw_add_circle(
    this: Ptr,
    transform: Ptr,
    color: Ptr,
    lifespan: u32,
    flags: Ptr,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_circle(transform, color, flags);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDraw::AddBillboard
pub(crate) unsafe extern "C" fn debug_draw_add_billboard(
    this: Ptr,
    ref_value: Ptr,
    position: Ptr,
    scale: f32,
    color: Ptr,
    mode: u32,
    lifespan: u32,
) -> i32 {
    unsafe {
        let element: Ptr = ffi::new_debug_draw_billboard(ref_value, position, scale, color, mode);
        ffi::debug_draw_add_element(this, element, lifespan)
    }
}

// DebugDrawLine::DebugDrawLine
pub(crate) unsafe extern "C" fn initialize_debug_draw_line_debug_draw_line(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    flags: Ptr,
) {
    unsafe {
        if ((*flags.cast::<u32>() as i32) & (DD_DASHED as i32)) != 0i32 {
            let segment_length: f32 = 0.2_f32;
            let line_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let line_data = line_data_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            let diff_storage = std::pin::pin!(Storage::<12>::new(None));
            let diff = diff_storage.create(|dst| {
                view::Components::<3>::load(end)
                    .sub(view::Components::<3>::load(start))
                    .store(dst);
            });
            let dir_storage = std::pin::pin!(Storage::<12>::new(None));
            let dir = dir_storage.create(|dst| {
                ffi::normalize(dst, diff);
            });
            let len2: f32 = view::Components::<3>::load(diff).length_squared();
            let cur_storage = std::pin::pin!(Storage::<12>::new(None));
            let cur = cur_storage.create(|dst| {
                copy_bytes(start, dst, 12);
            });
            while {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_3.create(|dst| {
                    view::Components::<3>::load(tmp_2.create(|dst| {
                        view::Components::<3>::load(cur)
                            .add(view::Components::<3>::load(tmp.create(|dst| {
                                ffi::star(dst, dir, segment_length);
                            })))
                            .store(dst);
                    }))
                    .sub(view::Components::<3>::load(start))
                    .store(dst);
                }))
                .length_squared()
                    < len2
            } {
                let mix_color_storage = std::pin::pin!(Storage::<16>::new(None));
                let mix_color = {
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                    mix_color_storage.create(|dst| {
                        ffi::lerp(
                            dst,
                            tmp_4.create(|dst| {
                                copy_bytes(start_color, dst, 16);
                            }),
                            tmp_5.create(|dst| {
                                copy_bytes(end_color, dst, 16);
                            }),
                            (len2
                                - view::Components::<3>::load(tmp_6.create(|dst| {
                                    view::Components::<3>::load(cur)
                                        .sub(view::Components::<3>::load(start))
                                        .store(dst);
                                }))
                                .length_squared())
                                / len2,
                        );
                    })
                };
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((3i32 as isize).wrapping_mul(4)),
                );
                let next_storage = std::pin::pin!(Storage::<12>::new(None));
                let next = {
                    let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                    next_storage.create(|dst| {
                        view::Components::<3>::load(cur)
                            .add(view::Components::<3>::load(tmp_7.create(|dst| {
                                ffi::star(dst, dir, segment_length);
                            })))
                            .store(dst);
                    })
                };
                ffi::vector_push_back_2(
                    line_data,
                    next.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    next.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    next.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    mix_color.wrapping_offset((3i32 as isize).wrapping_mul(4)),
                );
                {
                    let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_10.create(|dst| {
                        view::Components::<3>::load(cur)
                            .add(view::Components::<3>::load(tmp_9.create(|dst| {
                                ffi::star(
                                    dst,
                                    tmp_8.create(|dst| {
                                        ffi::star(dst, dir, segment_length);
                                    }),
                                    2.0f32,
                                );
                            })))
                            .store(dst);
                    }))
                    .store(cur);
                }
            }
            if {
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_11.create(|dst| {
                    view::Components::<3>::load(cur)
                        .sub(view::Components::<3>::load(start))
                        .store(dst);
                }))
                .length_squared()
                    < view::Components::<3>::load(tmp_12.create(|dst| {
                        view::Components::<3>::load(end)
                            .sub(view::Components::<3>::load(start))
                            .store(dst);
                    }))
                    .length_squared()
            } {
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    cur.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((3i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                );
                ffi::vector_push_back_2(
                    line_data,
                    end_color.wrapping_offset((3i32 as isize).wrapping_mul(4)),
                );
            }
            ffi::vbo_container_fill(
                ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)),
                ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                4u64.wrapping_mul(view::elements::<4>(line_data).len()) as u32,
                view::elements::<4>(line_data).get(0i32 as u64),
            );
        } else {
            let data_storage = std::pin::pin!(Storage::<56>::new(None));
            let data = data_storage.create(|dst| {
                {
                    zero_bytes(dst, 56);
                    *dst.add(0).cast::<f32>() =
                        *(start.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(4).cast::<f32>() =
                        *(start.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(8).cast::<f32>() =
                        *(start.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(12).cast::<f32>() = *(start_color
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>();
                    *dst.add(16).cast::<f32>() = *(start_color
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>();
                    *dst.add(20).cast::<f32>() = *(start_color
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>();
                    *dst.add(24).cast::<f32>() = *(start_color
                        .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                    .cast::<f32>();
                    *dst.add(28).cast::<f32>() =
                        *(end.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(32).cast::<f32>() =
                        *(end.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(36).cast::<f32>() =
                        *(end.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(40).cast::<f32>() =
                        *(end_color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(44).cast::<f32>() =
                        *(end_color.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(48).cast::<f32>() =
                        *(end_color.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
                    *dst.add(52).cast::<f32>() =
                        *(end_color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>();
                };
            });
            ffi::vbo_container_fill(
                ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)),
                ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                56u64 as u32,
                data,
            );
        }
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_LINE;
    }
}

// DebugDrawLines::DebugDrawLines
pub(crate) unsafe extern "C" fn initialize_debug_draw_lines_debug_draw_lines(
    this: Ptr,
    vertices: Ptr,
    indices: Ptr,
    _color: Ptr,
    _flags: Ptr,
) {
    unsafe {
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let data = data_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_reserve(data, view::elements::<4>(indices).len());
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<4>(indices).len() {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        ffi::vector_push_back(
                            data,
                            tmp.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(vertices).get(
                                        (i.wrapping_mul(3i32 as u32)).wrapping_add(0i32 as u32)
                                            as u64,
                                    ))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(vertices).get(
                                        (i.wrapping_mul(3i32 as u32)).wrapping_add(1i32 as u32)
                                            as u64,
                                    ))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(vertices).get(
                                        (i.wrapping_mul(3i32 as u32)).wrapping_add(2i32 as u32)
                                            as u64,
                                    ))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::vbo_container_fill(
            ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            (view::elements::<12>(data).len()).wrapping_mul(12u64) as u32,
            view::elements::<12>(data).get(0i32 as u64),
        );
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_LINES;
    }
}

// DebugDrawLines::DebugDrawLines
pub(crate) unsafe extern "C" fn initialize_debug_draw_lines_debug_draw_lines_2(
    this: Ptr,
    vertices: Ptr,
    _color: Ptr,
    _flags: Ptr,
) {
    unsafe {
        ffi::vbo_container_fill(
            ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            (view::elements::<12>(vertices).len()).wrapping_mul(12u64) as u32,
            view::elements::<12>(vertices).get(0i32 as u64),
        );
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_LINES;
    }
}

// LifespanFromInt
pub(crate) unsafe extern "C" fn lifespan_from_int(lifespan_int: i32) -> u32 {
    unsafe {
        let mut lifespan: u32 = 0u32;
        {
            match lifespan_int {
                key if key == (DELETE_ON_DRAW as i32) => {
                    lifespan = DELETE_ON_DRAW;
                }
                key if key == (DELETE_ON_UPDATE as i32) => {
                    lifespan = DELETE_ON_UPDATE;
                }
                key if key == (PERSISTENT as i32) => {
                    lifespan = PERSISTENT;
                }
                key if key == (FADE as i32) => {
                    lifespan = FADE;
                }
                _ => {
                    let os_storage =
                        std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                    let os = os_storage.create(|dst| {
                        ffi::init_basic_ostringstream(dst);
                    });
                    ffi::basic_ostream_append(
                        ffi::std_append(os, c_text(c"Invalid lifespan int: ")),
                        lifespan_int,
                    );
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::display_error(
                            c_text(c"Error"),
                            view::characters(tmp.create(|dst| {
                                ffi::basic_ostringstream_str(dst, os);
                            }))
                            .first,
                        );
                    }
                    return DELETE_ON_UPDATE;
                }
            }
        }
        lifespan
    }
}

// DebugDrawWireCylinder::DebugDrawWireCylinder
pub(crate) unsafe extern "C" fn initialize_debug_draw_wire_cylinder_debug_draw_wire_cylinder(
    this: Ptr,
    position: Ptr,
    radius: f32,
    height: f32,
    _color: Ptr,
) {
    unsafe {
        ffi::mat4_add_translation(this.add(DEBUG_DRAW_WIRE_TRANSFORM), position);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_add_rotation(
                this.add(DEBUG_DRAW_WIRE_TRANSFORM),
                tmp.create(|dst| {
                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), (0i32 as f32)]))
                        .store(dst);
                }),
            );
        }
        let scale_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let scale_matrix = scale_matrix_storage.create(|dst| {
            ffi::init_mat4_2(dst, 1.0f32);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_scale(
                scale_matrix,
                tmp_2.create(|dst| {
                    (view::Components::<3>([radius, height, radius])).store(dst);
                }),
            );
        }
        ffi::mat4_mul_assign(this.add(DEBUG_DRAW_WIRE_TRANSFORM), scale_matrix);
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_wire_cylinder_vbo())))
        {
            // TODO: fix cleanup by correct referencecounting.
            let vert_array_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let vert_array = vert_array_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            ffi::get_wire_cylinder_vert_array(12i32, vert_array);
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_wire_cylinder_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<12>(vert_array).len()).wrapping_mul(12u64) as u32,
                view::elements::<12>(vert_array).get(0i32 as u64),
            );
        }
        ffi::reference_counter_assign(
            this.add(DEBUG_DRAW_WIRE_VBO),
            ffi::global_wire_cylinder_vbo(),
        );
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_WIRE_CYLINDER;
    }
}

// DebugDrawWireSphere::DebugDrawWireSphere
pub(crate) unsafe extern "C" fn initialize_debug_draw_wire_sphere_debug_draw_wire_sphere(
    this: Ptr,
    position: Ptr,
    radius: f32,
    scale: Ptr,
    _color: Ptr,
) {
    unsafe {
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_wire_sphere_vbo()))) {
            let vert_array_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let vert_array = vert_array_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            ffi::get_wire_sphere_vert_array(1.0f32 as f64, 12i32, 12i32, vert_array);
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_wire_sphere_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(vert_array).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(vert_array).get(0i32 as u64),
            );
        }
        ffi::reference_counter_assign(this.add(DEBUG_DRAW_WIRE_VBO), ffi::global_wire_sphere_vbo());
        ffi::mat4_add_translation(this.add(DEBUG_DRAW_WIRE_TRANSFORM), position);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_add_rotation(
                this.add(DEBUG_DRAW_WIRE_TRANSFORM),
                tmp.create(|dst| {
                    (view::Components::<3>([
                        (std::f32::consts::PI / 2.0f32),
                        (0i32 as f32),
                        (0i32 as f32),
                    ]))
                    .store(dst);
                }),
            );
        }
        let swizzle_scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let swizzle_scale = swizzle_scale_storage.create(|dst| {
            copy_bytes(scale, dst, 12);
        });
        ffi::std_swap(
            swizzle_scale.wrapping_offset((2i32 as isize).wrapping_mul(4)),
            swizzle_scale.wrapping_offset((1i32 as isize).wrapping_mul(4)),
        );
        let scale_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let scale_matrix = scale_matrix_storage.create(|dst| {
            ffi::init_mat4_2(dst, 1.0f32);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_scale(
                scale_matrix,
                tmp_2.create(|dst| {
                    ffi::star(dst, swizzle_scale, radius);
                }),
            );
        }
        ffi::mat4_mul_assign(this.add(DEBUG_DRAW_WIRE_TRANSFORM), scale_matrix);
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_WIRE_SPHERE;
    }
}

// DebugDrawText::DebugDrawText
pub(crate) unsafe extern "C" fn initialize_debug_draw_text_debug_draw_text(
    this: Ptr,
    position: Ptr,
    scale: Ptr,
    content: Ptr,
    _flags: Ptr,
    _color: Ptr,
) {
    unsafe {
        *this.add(DEBUG_DRAW_TEXT_SCALE).cast::<f32>() = *scale.cast::<f32>();
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_vbo()))) {
            let origo_storage = std::pin::pin!(Storage::<12>::new(None));
            let origo = origo_storage.create(|dst| {
                {
                    zero_bytes(dst, 12);
                    *dst.add(0).cast::<f32>() = 0.0f32;
                    *dst.add(4).cast::<f32>() = 0.0f32;
                    *dst.add(8).cast::<f32>() = 0.0f32;
                };
            });
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                12u64 as u32,
                origo,
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(DEBUG_DRAW_TEXT_TRANSFORM),
                tmp.create(|dst| {
                    ffi::init_mat4_2(dst, 1.0f32);
                }),
            );
        }
        ffi::mat4_set_translation(this.add(DEBUG_DRAW_TEXT_TRANSFORM), position);
        ffi::format_string(
            this.add(DEBUG_DRAW_TEXT_TEXT),
            256i32,
            c_text(c"%s"),
            view::characters(content).first,
        );
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_TEXT;
    }
}

// DebugDrawText::SetPosition
pub(crate) unsafe extern "C" fn debug_draw_text_set_position(this: Ptr, position: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(DEBUG_DRAW_TEXT_TRANSFORM),
                tmp.create(|dst| {
                    ffi::init_mat4_2(dst, 1.0f32);
                }),
            );
        }
        ffi::mat4_set_translation(this.add(DEBUG_DRAW_TEXT_TRANSFORM), position);
        true
    }
}

// DebugDrawText::Draw
pub(crate) unsafe extern "C" fn debug_draw_text_draw(this: Ptr) {
    unsafe {
        let _p611 = crate::graphics::frame_timers::gpu_zone(c"DebugDrawText::Draw()");
        let screen_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let screen_point = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            screen_point_storage.create(|dst| {
                ffi::camera_world_to_screen(
                    ffi::active_cameras_get(),
                    crate::view::Components::<3>::load(tmp.create(|dst| {
                        ffi::mat4_get_translation_part(this.add(DEBUG_DRAW_TEXT_TRANSFORM))
                            .store(dst);
                    })),
                )
                .store(dst);
            })
        };
        if (*(screen_point.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() as f64)
            > 0.0f64
        {
            let pos_storage = std::pin::pin!(Storage::<8>::new(None));
            let pos = pos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = *(screen_point
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() as i32;
                    *dst.add(4).cast::<i32>() = ((*ffi::graphics_instance()
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>() as f32)
                        - *(screen_point.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()) as i32;
                };
            });
            *ffi::global_g_text_atlas_renderer()
                .add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS)
                .cast::<i32>() = 0i32;
            let font_renderer: Ptr = ffi::font_renderer_instance();
            let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
            let metrics = metrics_storage.create(|dst| {
                ffi::text_atlas_renderer_get_metrics(
                    dst,
                    ffi::global_g_text_atlas_renderer(),
                    array_element::<40>(ffi::global_g_text_atlas(), K_TEXT_ATLAS_MONO as isize),
                    this.add(DEBUG_DRAW_TEXT_TEXT),
                    font_renderer,
                    512i32 as u32,
                );
            });
            {
                let place = pos;
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(
                    (*metrics
                        .add(TEXT_METRICS_BOUNDS)
                        .wrapping_add(8)
                        .cast::<i32>())
                    .wrapping_div(2i32),
                );
            };
            ffi::text_atlas_renderer_add_text(
                ffi::global_g_text_atlas_renderer(),
                array_element::<40>(ffi::global_g_text_atlas(), K_TEXT_ATLAS_MONO as isize),
                this.add(DEBUG_DRAW_TEXT_TEXT),
                pos,
                font_renderer,
                512i32 as u32,
            );
            let gamma_corrected_color_storage = std::pin::pin!(Storage::<16>::new(None));
            let gamma_corrected_color = gamma_corrected_color_storage.create(|dst| {
                (view::Components::<4>([
                    ffi::powf(
                        *this
                            .add(DEBUG_DRAW_TEXT_COLOR)
                            .wrapping_add(0)
                            .cast::<f32>(),
                        2.2_f32,
                    ),
                    ffi::powf(
                        *this
                            .add(DEBUG_DRAW_TEXT_COLOR)
                            .wrapping_add(4)
                            .cast::<f32>(),
                        2.2_f32,
                    ),
                    ffi::powf(
                        *this
                            .add(DEBUG_DRAW_TEXT_COLOR)
                            .wrapping_add(8)
                            .cast::<f32>(),
                        2.2_f32,
                    ),
                    *this
                        .add(DEBUG_DRAW_TEXT_COLOR)
                        .wrapping_add(12)
                        .cast::<f32>(),
                ]))
                .store(dst);
            });
            ffi::text_atlas_renderer_draw(
                ffi::global_g_text_atlas_renderer(),
                array_element::<40>(ffi::global_g_text_atlas(), K_TEXT_ATLAS_MONO as isize),
                ffi::graphics_instance(),
                K_TEXT_SHADOW as i8,
                gamma_corrected_color,
            );
            ffi::textures_invalidate_bind_cache(ffi::textures_instance());
        }
    }
}

// DebugDrawElement::DebugDrawElement
pub(crate) unsafe extern "C" fn initialize_debug_draw_element_debug_draw_element(
    this: Ptr,
    flags: Ptr,
) {
    unsafe {
        *this.add(DEBUG_DRAW_ELEMENT_FLAGS).cast::<u32>() = *flags.cast::<u32>();
        *this.add(DEBUG_DRAW_ELEMENT_VISIBLE).cast::<bool>() = true;
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_UNDEFINED;
        *this.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT).cast::<f32>() = 0.0f32;
    }
}

// DebugDrawElement::SetPosition
pub(crate) unsafe extern "C" fn debug_draw_element_set_position(
    _this: Ptr,
    _position: Ptr,
) -> bool {
    {
        crate::logging::Line::new(WARNING, b"__", b"pxdebugdraw.cpp", 645)
            .bytes(b"Function not implemented for current DebugDraw element")
            .newline();
    }
    false
}

// DebugDrawWireBox::DebugDrawWireBox
pub(crate) unsafe extern "C" fn initialize_debug_draw_wire_box_debug_draw_wire_box(
    this: Ptr,
    pos: Ptr,
    dim: Ptr,
    _color: Ptr,
) {
    unsafe {
        ffi::mat4_add_translation(this.add(DEBUG_DRAW_WIRE_TRANSFORM), pos);
        let scale_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let scale_matrix = scale_matrix_storage.create(|dst| {
            ffi::init_mat4_2(dst, 1.0f32);
        });
        ffi::mat4_set_scale(scale_matrix, dim);
        ffi::mat4_mul_assign(this.add(DEBUG_DRAW_WIRE_TRANSFORM), scale_matrix);
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_wire_box_vbo()))) {
            // TODO: fix cleanup by correct referencecounting.
            let vert_array_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let vert_array = vert_array_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            ffi::get_wire_box_vert_array(vert_array);
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_wire_box_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<12>(vert_array).len()).wrapping_mul(12u64) as u32,
                view::elements::<12>(vert_array).get(0i32 as u64),
            );
        }
        ffi::reference_counter_assign(this.add(DEBUG_DRAW_WIRE_VBO), ffi::global_wire_box_vbo());
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_WIRE_BOX;
    }
}

// DebugDrawPoint::DebugDrawPoint
pub(crate) unsafe extern "C" fn initialize_debug_draw_point_debug_draw_point(
    this: Ptr,
    point: Ptr,
    _color: Ptr,
    _flags: Ptr,
) {
    unsafe {
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_vbo_2()))) {
            let origin_storage = std::pin::pin!(Storage::<12>::new(None));
            let origin = origin_storage.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            });
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_vbo_2()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                12u64 as u32,
                origin,
            );
        }
        ffi::mat4_set_translation(this.add(DEBUG_DRAW_POINT_TRANSFORM), point);
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_POINT;
    }
}

// DebugDrawPoint::Draw
pub(crate) unsafe extern "C" fn debug_draw_point_draw(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        ffi::graphics_set_line_width(graphics, 2i32);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"3d_color #COLOR_UNIFORM #NO_VELOCITY_BUF"),
                    );
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(tmp_6.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        this.add(DEBUG_DRAW_POINT_TRANSFORM),
                    );
                })),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_uniform"));
                }),
                this.add(DEBUG_DRAW_POINT_COLOR),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"opacity"));
                }),
                tmp_9.put(1.0f32 - *this.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT).cast::<f32>()),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): positions only
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = ffi::reference_counter_get_ptr(ffi::global_vbo_2());
            };
        });
        ffi::graphics_begin_vertex_layout(graphics, layout, shader_id, vbos, 0i32 as u32);
        ffi::graphics_draw_arrays(
            graphics,
            0i32 as u32,
            0i32,
            ((ffi::vbo_container_size(ffi::reference_counter_get(ffi::global_vbo_2())) as u64)
                .wrapping_div(4u64))
            .wrapping_div(3i32 as u64) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// DebugDrawAux::Update
pub(crate) unsafe extern "C" fn debug_draw_aux_update(_this: Ptr, _timestep: f32) {
    {}
}

// DebugDrawWireMesh::DebugDrawWireMesh
pub(crate) unsafe extern "C" fn initialize_debug_draw_wire_mesh_debug_draw_wire_mesh(
    this: Ptr,
    _vbo: Ptr,
    _transform: Ptr,
    _color: Ptr,
) {
    unsafe {
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_WIRE_MESH;
    }
}

// DebugDrawCircle::DebugDrawCircle
pub(crate) unsafe extern "C" fn initialize_debug_draw_circle_debug_draw_circle(
    this: Ptr,
    _transform: Ptr,
    _color: Ptr,
    _flags: Ptr,
) {
    unsafe {
        static mut num_lines: u32 = 50u32;
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_circle_vert_vbo()))) {
            let circle_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let circle_verts = circle_verts_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            {
                let mut i: u32 = 0i32 as u32;
                while i < num_lines {
                    {
                        let angle: f32 =
                            (((i as f32) / (num_lines as f32)) * std::f32::consts::PI) * 2.0f32;
                        let angle2: f32 = (((i.wrapping_add(1i32 as u32) as f32)
                            / (num_lines as f32))
                            * std::f32::consts::PI)
                            * 2.0f32;
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            ffi::vector_push_back(
                                circle_verts,
                                tmp.create(|dst| {
                                    (view::Components::<3>([
                                        ffi::sinf(angle),
                                        ffi::cosf(angle),
                                        0.0f32,
                                    ]))
                                    .store(dst);
                                }),
                            );
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::vector_push_back(
                                circle_verts,
                                tmp_2.create(|dst| {
                                    (view::Components::<3>([
                                        ffi::sinf(angle2),
                                        ffi::cosf(angle2),
                                        0.0f32,
                                    ]))
                                    .store(dst);
                                }),
                            );
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_circle_vert_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                12u64.wrapping_mul(view::elements::<12>(circle_verts).len()) as u32,
                view::elements::<12>(circle_verts).get(0i32 as u64),
            );
        }
        ffi::reference_counter_assign(this.add(DEBUG_DRAW_WIRE_VBO), ffi::global_circle_vert_vbo());
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_CIRCLE;
    }
}

// DebugDrawBillboard::DebugDrawBillboard
pub(crate) unsafe extern "C" fn initialize_debug_draw_billboard_debug_draw_billboard(
    this: Ptr,
    ref_value: Ptr,
    position: Ptr,
    scale: f32,
    color: Ptr,
    mode: u32,
) {
    unsafe {
        ffi::texture_ref_assign(this.add(DEBUG_DRAW_BILLBOARD_REF), ref_value);
        view::Components::<3>::load(position).store(this.add(DEBUG_DRAW_BILLBOARD_POSITION));
        *this.add(DEBUG_DRAW_BILLBOARD_SCALE).cast::<f32>() = scale;
        *this.add(DEBUG_DRAW_BILLBOARD_MODE).cast::<u32>() = mode;
        view::Components::<4>::load(color).store(this.add(DEBUG_DRAW_BILLBOARD_COLOR));
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_BILLBOARD;
    }
}

// DebugDrawBillboard::SetPosition
pub(crate) unsafe extern "C" fn debug_draw_billboard_set_position(
    this: Ptr,
    position: Ptr,
) -> bool {
    unsafe {
        view::Components::<3>::load(position).store(this.add(DEBUG_DRAW_BILLBOARD_POSITION));
        true
    }
}

// DebugDrawBillboard::Draw
pub(crate) unsafe extern "C" fn debug_draw_billboard_draw(this: Ptr) {
    unsafe {
        ffi::draw_billboard(
            this.add(DEBUG_DRAW_BILLBOARD_REF),
            this.add(DEBUG_DRAW_BILLBOARD_POSITION),
            *this.add(DEBUG_DRAW_BILLBOARD_SCALE).cast::<f32>(),
            this.add(DEBUG_DRAW_BILLBOARD_COLOR),
            *this.add(DEBUG_DRAW_BILLBOARD_MODE).cast::<u32>(),
        );
        ffi::graphics_set_blend(ffi::graphics_instance(), true);
    }
}

// DebugDrawWire::Draw
pub(crate) unsafe extern "C" fn debug_draw_wire_draw(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        if ((*this.add(DEBUG_DRAW_ELEMENT_FLAGS).cast::<u32>() as i32) & (DD_XRAY as i32))
            == (DD_XRAY as i32)
        {
            ffi::graphics_set_depth_test(graphics, false);
        }
        if ((*this.add(DEBUG_DRAW_ELEMENT_FLAGS).cast::<u32>() as i32) & (DD_COLOR as i32))
            == (DD_COLOR as i32)
        {
            ffi::debug_draw_wire_draw_vert_color(this);
        } else {
            ffi::debug_draw_wire_draw_vert(this);
        }
        if ((*this.add(DEBUG_DRAW_ELEMENT_FLAGS).cast::<u32>() as i32) & (DD_XRAY as i32))
            == (DD_XRAY as i32)
        {
            ffi::graphics_set_depth_test(graphics, true);
        }
    }
}

// DebugDrawWire::DrawVert
pub(crate) unsafe extern "C" fn debug_draw_wire_draw_vert(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        ffi::graphics_set_line_width(graphics, 1i32);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"3d_color #COLOR_UNIFORM #NO_VELOCITY_BUF"),
                    );
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(tmp_6.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        this.add(DEBUG_DRAW_WIRE_TRANSFORM),
                    );
                })),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_uniform"));
                }),
                this.add(DEBUG_DRAW_WIRE_COLOR),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"opacity"));
                }),
                tmp_9.put(
                    *this.add(DEBUG_DRAW_WIRE_OPACITY).cast::<f32>()
                        * (1.0f32 - *this.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT).cast::<f32>()),
                ),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): positions only
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() =
                    ffi::reference_counter_get_ptr(this.add(DEBUG_DRAW_WIRE_VBO));
            };
        });
        ffi::graphics_begin_vertex_layout(graphics, layout, shader_id, vbos, 0i32 as u32);
        ffi::graphics_draw_arrays(
            graphics,
            1i32 as u32,
            0i32,
            ((ffi::vbo_container_size(ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)))
                as u64)
                .wrapping_div(4u64))
            .wrapping_div(3i32 as u64) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// DebugDrawWire::DrawVertColor
pub(crate) unsafe extern "C" fn debug_draw_wire_draw_vert_color(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        ffi::graphics_set_line_width(graphics, 1i32);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"3d_color #COLOR_ATTRIB #NO_VELOCITY_BUF"));
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(tmp_6.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        this.add(DEBUG_DRAW_WIRE_TRANSFORM),
                    );
                })),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"opacity"));
                }),
                tmp_8.put(
                    *this.add(DEBUG_DRAW_WIRE_OPACITY).cast::<f32>()
                        * (1.0f32 - *this.add(DEBUG_DRAW_ELEMENT_FADE_AMOUNT).cast::<f32>()),
                ),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): position then colour, interleaved
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"color_attrib"),
                0i32 as u32,
                4i32,
                5126i32 as u32,
                0i32 as u8,
                4u64.wrapping_mul(3i32 as u64) as u32,
            );
        }
        {
            let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<u32>() = ffi::vbo_container_id(ffi::reference_counter_get(
                        this.add(DEBUG_DRAW_WIRE_VBO),
                    ));
                    *dst.add(4).cast::<u32>() = ffi::vbo_container_id(ffi::reference_counter_get(
                        this.add(DEBUG_DRAW_WIRE_VBO),
                    ));
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() = 0i32 as i64;
                    *dst.add(8).cast::<i64>() = 0i32 as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<8>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = 4u64.wrapping_mul(7i32 as u64) as i32;
                    *dst.add(4).cast::<i32>() = 4u64.wrapping_mul(7i32 as u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout_2(
                graphics,
                layout,
                shader_id,
                if ffi::vbo_container_valid(ffi::reference_counter_get(
                    this.add(DEBUG_DRAW_WIRE_VBO),
                )) {
                    3u32
                } else {
                    0u32
                },
                buffers,
                offsets,
                strides,
                0i32 as u32,
            );
        }
        ffi::graphics_draw_arrays(
            graphics,
            1i32 as u32,
            0i32,
            ((ffi::vbo_container_size(ffi::reference_counter_get(this.add(DEBUG_DRAW_WIRE_VBO)))
                as u64)
                .wrapping_div(4u64))
            .wrapping_div(7i32 as u64) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// DebugDrawStippleMesh::Draw
pub(crate) unsafe extern "C" fn debug_draw_stipple_mesh_draw(this: Ptr) {
    unsafe {
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let graphics: Ptr = ffi::graphics_instance();
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"debug_fill #STIPPLING #NO_VELOCITY_BUF"));
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(tmp_6.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        this.add(DEBUG_DRAW_STIPPLE_MESH_TRANSFORM),
                    );
                })),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"close_stipple_color"));
                }),
                tmp_8.create(|dst| {
                    (view::Components::<3>([0.1_f32, 0.8_f32, 1.0f32])).store(dst);
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"far_stipple_color"));
                }),
                tmp_10.create(|dst| {
                    (view::Components::<3>([0.25f32, 0.29_f32, 0.3_f32])).store(dst);
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"camera_forward"));
                }),
                ffi::camera_get_facing(cam),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"camera_position"));
                }),
                tmp_13.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                }),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): positions only
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() =
                    ffi::reference_counter_get_ptr(this.add(DEBUG_DRAW_STIPPLE_MESH_VBO));
            };
        });
        ffi::graphics_begin_vertex_layout(graphics, layout, shader_id, vbos, 0i32 as u32);
        ffi::graphics_draw_arrays(
            graphics,
            4i32 as u32,
            0i32,
            (ffi::vbo_container_size(ffi::reference_counter_get(
                this.add(DEBUG_DRAW_STIPPLE_MESH_VBO),
            )) as u64)
                .wrapping_div(4u64.wrapping_mul(3i32 as u64)) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// DebugDrawRibbon::Draw
pub(crate) unsafe extern "C" fn debug_draw_ribbon_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_debug_ribbon_draw().cast::<bool>() {
            return;
        }
        let _p933 = crate::graphics::frame_timers::gpu_zone(c"DebugDrawRibbon::Draw()");
        if view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len() < (2i32 as u64) {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let fire: bool = !(((*this.add(DEBUG_DRAW_ELEMENT_FLAGS).cast::<u32>() as i32)
            & (DD_COLOR as i32))
            != 0i32);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if fire {
                            c_text(c"3d_color #COLOR_ATTRIB #FIRE")
                        } else {
                            c_text(c"3d_color #COLOR_ATTRIB #SOFT_RIBBON #NO_VELOCITY_BUF")
                        },
                    );
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(tmp_5.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::camera_get_proj_matrix(dst, cam);
                        }),
                        tmp_4.create(|dst| {
                            ffi::camera_get_view_matrix(dst, cam);
                        }),
                    );
                })),
            );
        }
        let right_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let right = right_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize_2(
            right,
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len())
                .wrapping_sub(1i32 as u64),
        );
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i < len {
                {
                    let vec_storage = std::pin::pin!(Storage::<12>::new(None));
                    let vec = vec_storage.create(|dst| {
                        view::Components::<3>::load(
                            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS))
                                .get(i.wrapping_add(1i32) as u64))
                            .add(RIBBON_POINT_POS),
                        )
                        .sub(view::Components::<3>::load(
                            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS))
                                .get(i as u64))
                            .add(RIBBON_POINT_POS),
                        ))
                        .store(dst);
                    });
                    {
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_7.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_6.create(|dst| {
                                    view::Components::<3>::load(ffi::camera_get_facing(cam))
                                        .cross(view::Components::<3>::load(vec))
                                        .store(dst);
                                }),
                            );
                        }))
                        .store(view::elements::<12>(right).get(i as u64));
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::vector_resize(
            data,
            ((7i32 as u64).wrapping_mul(
                view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len(),
            ))
            .wrapping_mul(2i32 as u64),
        );
        let mut index: i32 = 0i32;
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 =
                view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len() as i32;
            while i_2 < len_2 {
                {
                    let temp_right_storage = std::pin::pin!(Storage::<12>::new(None));
                    let temp_right = temp_right_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    if i_2 == 0i32 {
                        view::Components::<3>::load(view::elements::<12>(right).get(i_2 as u64))
                            .store(temp_right);
                    } else {
                        if i_2 == len_2.wrapping_sub(1i32) {
                            view::Components::<3>::load(
                                view::elements::<12>(right).get(i_2.wrapping_sub(1i32) as u64),
                            )
                            .store(temp_right);
                        } else {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_9.create(|dst| {
                                    ffi::normalize(
                                        dst,
                                        tmp_8.create(|dst| {
                                            view::Components::<3>::load(
                                                view::elements::<12>(right).get(i_2 as u64),
                                            )
                                            .add(view::Components::<3>::load(
                                                view::elements::<12>(right)
                                                    .get(i_2.wrapping_sub(1i32) as u64),
                                            ))
                                            .store(dst);
                                        }),
                                    );
                                }))
                                .store(temp_right);
                            }
                        }
                    }
                    // Fire encodes its transverse texture coordinate in alpha. World-space
                    // color ribbons instead retain each endpoint's actual opacity.
                    let color_storage = std::pin::pin!(Storage::<16>::new(None));
                    let color = color_storage.create(|dst| {
                        copy_bytes(
                            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS))
                                .get(i_2 as u64))
                            .add(RIBBON_POINT_COLOR),
                            dst,
                            16,
                        );
                    });
                    if fire {
                        *(color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>() =
                            0.0f32;
                    }
                    {
                        let mut j: i32 = 0i32;
                        while j < 4i32 {
                            {
                                *(view::elements::<4>(data).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1i32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>() = *(color
                                    .wrapping_offset((j as isize).wrapping_mul(4)))
                                .cast::<f32>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 3i32 {
                            {
                                *(view::elements::<4>(data).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1i32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>() = *(((view::elements::<32>(
                                    this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS),
                                )
                                .get(i_2 as u64))
                                .add(RIBBON_POINT_POS))
                                .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    + (*(temp_right
                                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        * *((view::elements::<32>(
                                            this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS),
                                        )
                                        .get(i_2 as u64))
                                        .add(RIBBON_POINT_WIDTH))
                                        .cast::<f32>());
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    if fire {
                        *(color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>() =
                            1.0f32;
                    }
                    {
                        let mut j_3: i32 = 0i32;
                        while j_3 < 4i32 {
                            {
                                *(view::elements::<4>(data).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1i32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>() = *(color
                                    .wrapping_offset((j_3 as isize).wrapping_mul(4)))
                                .cast::<f32>();
                            }
                            j_3 = j_3.wrapping_add(1i32);
                        }
                    }
                    {
                        let mut j_4: i32 = 0i32;
                        while j_4 < 3i32 {
                            {
                                *(view::elements::<4>(data).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1i32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>() = *(((view::elements::<32>(
                                    this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS),
                                )
                                .get(i_2 as u64))
                                .add(RIBBON_POINT_POS))
                                .wrapping_offset((j_4 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    - (*(temp_right
                                        .wrapping_offset((j_4 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        * *((view::elements::<32>(
                                            this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS),
                                        )
                                        .get(i_2 as u64))
                                        .add(RIBBON_POINT_WIDTH))
                                        .cast::<f32>());
                            }
                            j_4 = j_4.wrapping_add(1i32);
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        if fire {
            let viewport_dims_storage = std::pin::pin!(Storage::<8>::new(None));
            let viewport_dims = viewport_dims_storage.create(|dst| {
                (view::Components::<2>::splat(0.0)).store(dst);
            });
            {
                let mut i_3: i32 = 0i32;
                while i_3 < 2i32 {
                    {
                        *(viewport_dims.wrapping_offset((i_3 as isize).wrapping_mul(4)))
                            .cast::<f32>() = *(array_element::<4>(
                            ffi::graphics_instance().add(GRAPHICS_VIEWPORT_DIM),
                            i_3.wrapping_add(2i32) as isize,
                        ))
                        .cast::<i32>() as f32;
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec2(
                    shaders,
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"viewport_dims"));
                    }),
                    viewport_dims,
                );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"cam_pos"));
                    }),
                    tmp_12.create(|dst| {
                        ffi::camera_get_pos(cam).store(dst);
                    }),
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_13.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time"));
                    }),
                    tmp_14.put(ffi::timer_get_render_time(ffi::global_game_timer())),
                );
            }
            ffi::textures_bind_texture(
                ffi::textures_instance(),
                ffi::graphics_instance().add(GRAPHICS_SCREEN_DEPTH_TEX),
                5i32,
            );
        } else {
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_15.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"opacity"));
                    }),
                    tmp_16.put(1.0f32),
                );
            }
        }
        static ONCE_DATA_VBO: OnceValue<64> = OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let data_vbo = ONCE_DATA_VBO.get(|dst| {
            ffi::init_vbo_ring_container(
                dst,
                1024i32.wrapping_mul(1024i32) as u32,
                (((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) | (K_VBO_FRAME as i32)) as i8,
            );
        });
        ffi::vbo_ring_container_fill(
            data_vbo,
            (view::elements::<4>(data).len()).wrapping_mul(4u64) as u32,
            view::elements::<4>(data).get(0i32 as u64),
        );
        // Overgrowth Online (GL 4.6 stage 2.4): colour then position, interleaved
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"vert_attrib"),
                0i32 as u32,
                3i32,
                5126i32 as u32,
                0i32 as u8,
                4u64.wrapping_mul(4i32 as u64) as u32,
            );
            ffi::vertex_layout_add(layout, c_text(c"color_attrib"), 0i32 as u32, 4i32);
        }
        {
            let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<u32>() = ffi::vbo_ring_container_id(data_vbo);
                    *dst.add(4).cast::<u32>() = ffi::vbo_ring_container_id(data_vbo);
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() = ffi::vbo_ring_container_offset(data_vbo) as i64;
                    *dst.add(8).cast::<i64>() = ffi::vbo_ring_container_offset(data_vbo) as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<8>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = (7i32 as u64).wrapping_mul(4u64) as i32;
                    *dst.add(4).cast::<i32>() = (7i32 as u64).wrapping_mul(4u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout_2(
                graphics,
                layout,
                shader_id,
                if ffi::vbo_ring_container_valid(data_vbo) {
                    3u32
                } else {
                    0u32
                },
                buffers,
                offsets,
                strides,
                0i32 as u32,
            );
        }
        ffi::graphics_draw_arrays(
            ffi::graphics_instance(),
            5i32 as u32,
            0i32,
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).len())
                .wrapping_mul(2i32 as u64) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// DebugDrawRibbon::DebugDrawRibbon
pub(crate) unsafe extern "C" fn initialize_debug_draw_ribbon_debug_draw_ribbon(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    start_width: f32,
    end_width: f32,
    _flags: Ptr,
) {
    unsafe {
        ffi::vector_resize_3(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS), 2i32 as u64);
        view::Components::<3>::load(start).store(
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(0i32 as u64))
                .add(RIBBON_POINT_POS),
        );
        view::Components::<3>::load(end).store(
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(1i32 as u64))
                .add(RIBBON_POINT_POS),
        );
        view::Components::<4>::load(start_color).store(
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(0i32 as u64))
                .add(RIBBON_POINT_COLOR),
        );
        view::Components::<4>::load(end_color).store(
            (view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(1i32 as u64))
                .add(RIBBON_POINT_COLOR),
        );
        *((view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(0i32 as u64))
            .add(RIBBON_POINT_WIDTH))
        .cast::<f32>() = start_width;
        *((view::elements::<32>(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS)).get(1i32 as u64))
            .add(RIBBON_POINT_WIDTH))
        .cast::<f32>() = end_width;
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_RIBBON;
    }
}

// DebugDrawRibbon::DebugDrawRibbon
pub(crate) unsafe extern "C" fn initialize_debug_draw_ribbon_debug_draw_ribbon_2(
    this: Ptr,
    _flags: Ptr,
) {
    unsafe {
        *this.add(DEBUG_DRAW_ELEMENT_TYPE).cast::<u32>() = K_RIBBON;
    }
}

// DebugDrawRibbon::AddPoint
pub(crate) unsafe extern "C" fn debug_draw_ribbon_add_point(
    this: Ptr,
    pos: Ptr,
    color: Ptr,
    width: f32,
) {
    unsafe {
        if !element::ribbon_object(this) {
            return;
        }
        let point_storage = std::pin::pin!(Storage::<32>::new(None));
        let point = point_storage.create(|dst| {
            ffi::init_ribbon_point(dst);
        });
        view::Components::<3>::load(pos).store(point.add(RIBBON_POINT_POS));
        view::Components::<4>::load(color).store(point.add(RIBBON_POINT_COLOR));
        *point.add(RIBBON_POINT_WIDTH).cast::<f32>() = width;
        ffi::vector_push_back_3(this.add(DEBUG_DRAW_RIBBON_RIBBON_POINTS), point);
    }
}

// TempLines::Draw
pub(crate) unsafe extern "C" fn temp_lines_draw(this: Ptr) {
    unsafe {
        let _p1044 = crate::graphics::frame_timers::gpu_zone(c"Draw TempLines");
        if !(view::elements::<4>(this.add(TEMP_LINES_VERTS)).is_empty()) {
            ffi::vbo_ring_container_fill(
                this.add(TEMP_LINES_VBO),
                (view::elements::<4>(this.add(TEMP_LINES_VERTS)).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(TEMP_LINES_VERTS)).get(0i32 as u64),
            );
            let graphics: Ptr = ffi::graphics_instance();
            let shaders: Ptr = ffi::shaders_instance();
            let cam: Ptr = ffi::active_cameras_get();
            ffi::graphics_set_line_width(graphics, 1i32);
            let shader_id: i32 = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"3d_color #COLOR_ATTRIB #NO_VELOCITY_BUF"),
                        );
                    }),
                )
            };
            ffi::shaders_set_program(shaders, shader_id);
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp"));
                    }),
                    ffi::mat4_as_const_float(tmp_5.create(|dst| {
                        ffi::mat4_star(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::camera_get_proj_matrix(dst, cam);
                            }),
                            tmp_4.create(|dst| {
                                ffi::camera_get_view_matrix(dst, cam);
                            }),
                        );
                    })),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"opacity"));
                    }),
                    tmp_7.put(1.0f32),
                );
            }
            // Overgrowth Online (GL 4.6 stage 2.4): position then colour, interleaved
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
                ffi::vertex_layout_add_2(
                    layout,
                    c_text(c"color_attrib"),
                    0i32 as u32,
                    4i32,
                    5126i32 as u32,
                    0i32 as u8,
                    4u64.wrapping_mul(3i32 as u64) as u32,
                );
            }
            {
                let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
                let buffers = buffers_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<u32>() =
                            ffi::vbo_ring_container_id(this.add(TEMP_LINES_VBO));
                        *dst.add(4).cast::<u32>() =
                            ffi::vbo_ring_container_id(this.add(TEMP_LINES_VBO));
                    };
                });
                let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
                let offsets = offsets_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<i64>() =
                            ffi::vbo_ring_container_offset(this.add(TEMP_LINES_VBO)) as i64;
                        *dst.add(8).cast::<i64>() =
                            ffi::vbo_ring_container_offset(this.add(TEMP_LINES_VBO)) as i64;
                    };
                });
                let strides_storage = std::pin::pin!(Storage::<8>::new(None));
                let strides = strides_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = 4u64.wrapping_mul(7i32 as u64) as i32;
                        *dst.add(4).cast::<i32>() = 4u64.wrapping_mul(7i32 as u64) as i32;
                    };
                });
                ffi::graphics_begin_vertex_layout_2(
                    graphics,
                    layout,
                    shader_id,
                    if ffi::vbo_ring_container_valid(this.add(TEMP_LINES_VBO)) {
                        3u32
                    } else {
                        0u32
                    },
                    buffers,
                    offsets,
                    strides,
                    0i32 as u32,
                );
            }
            ffi::graphics_draw_arrays(
                graphics,
                1i32 as u32,
                0i32,
                ((ffi::vbo_ring_container_size(this.add(TEMP_LINES_VBO)) as u64).wrapping_div(4u64))
                    .wrapping_div(7i32 as u64) as u32,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
        }
    }
}

pub(crate) unsafe fn set_lifespan(element: Ptr, lifespan: Ptr) {
    unsafe {
        element
            .add(8)
            .cast::<u32>()
            .write(lifespan.cast::<u32>().read())
    }
}
