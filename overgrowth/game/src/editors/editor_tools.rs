//! Editors/editor_tools from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: editor_tools.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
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
#[path = "bindings/editor_tools.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const BOX_SELECTOR_ACTING: usize = 0;
const BOX_SELECTOR_POINTS: usize = 4;
const BOX_SELECTOR_GL_STATE: usize = 20;
const BOX_SELECTOR_FILL_VBO: usize = 40;
const BOX_SELECTOR_EDGE_VBO: usize = 60;
const BOX_SELECTOR_FILL_INDEX_VBO: usize = 80;
const BOX_SELECTOR_EDGE_INDEX_VBO: usize = 100;
const BOX_SELECTOR_SHADER_ID: usize = 120;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const MAT4_ENTRIES: usize = 0;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_VBO_STATIC: u32 = 4u32;

// BoxSelector::BoxSelector
pub(crate) unsafe extern "C" fn initialize_box_selector_box_selector(this: Ptr) {
    unsafe {
        *this.add(BOX_SELECTOR_ACTING).cast::<bool>() = false;
        crate::math::values::clear::<4>(this.add(BOX_SELECTOR_POINTS));
        ffi::init_gl_state(this.add(BOX_SELECTOR_GL_STATE));
        ffi::init_vbo_container(this.add(BOX_SELECTOR_FILL_VBO));
        ffi::init_vbo_container(this.add(BOX_SELECTOR_EDGE_VBO));
        ffi::init_vbo_container(this.add(BOX_SELECTOR_FILL_INDEX_VBO));
        ffi::init_vbo_container(this.add(BOX_SELECTOR_EDGE_INDEX_VBO));
        *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(BOX_SELECTOR_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = true;
        *this
            .add(BOX_SELECTOR_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = false;
        *this
            .add(BOX_SELECTOR_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = false;
        *this
            .add(BOX_SELECTOR_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = false;
    }
}

// BoxSelector::Draw
pub(crate) unsafe extern "C" fn box_selector_draw(this: Ptr) {
    unsafe {
        let _p43 = crate::graphics::frame_timers::gpu_zone(c"DrawBillboard()");
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        // Choose appearance parameters
        let fill_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let fill_color = fill_color_storage.create(|dst| {
            (view::Components::<4>([0.1_f32, 1.0f32, 0.4_f32, 0.25f32])).store(dst);
        });
        let edge_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let edge_color = edge_color_storage.create(|dst| {
            (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
        });
        let k_edge_radius: f32 = 1.0f32;
        // Set up projection matrix
        let proj_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_matrix = proj_matrix_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_ortho(
            proj_matrix,
            0.0f32,
            *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32,
            0.0f32,
            *graphics
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>() as f32,
            -100.0f32,
            100.0f32,
        );
        // Set up vbo for green fill area
        let fill_verts_storage = std::pin::pin!(Storage::<32>::new(None));
        let fill_verts = fill_verts_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(4).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(8).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(12).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(16).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(20).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(24).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *dst.add(28).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
            };
        });
        ffi::vbo_container_fill(
            this.add(BOX_SELECTOR_FILL_VBO),
            ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
            32u64 as u32,
            fill_verts,
        );
        if !(ffi::vbo_container_valid(this.add(BOX_SELECTOR_FILL_INDEX_VBO))) {
            static ONCE_INDEX: OnceValue<24> = OnceValue::new(None);
            let index = ONCE_INDEX.get(|dst| {
                {
                    zero_bytes(dst, 24);
                    *dst.add(0).cast::<u32>() = 0i32 as u32;
                    *dst.add(4).cast::<u32>() = 1i32 as u32;
                    *dst.add(8).cast::<u32>() = 2i32 as u32;
                    *dst.add(12).cast::<u32>() = 0i32 as u32;
                    *dst.add(16).cast::<u32>() = 2i32 as u32;
                    *dst.add(20).cast::<u32>() = 3i32 as u32;
                };
            });
            ffi::vbo_container_fill(
                this.add(BOX_SELECTOR_FILL_INDEX_VBO),
                ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                24u64 as u32,
                index,
            );
        }
        // Set up vbo for black edge
        let e: f32 = if (*(this
            .add(BOX_SELECTOR_POINTS)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            < *(this
                .add(BOX_SELECTOR_POINTS)
                .wrapping_add(8)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>())
            && (*(this
                .add(BOX_SELECTOR_POINTS)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
                < *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>())
        {
            k_edge_radius
        } else {
            -k_edge_radius
        };
        let edge_verts_storage = std::pin::pin!(Storage::<128>::new(None));
        let edge_verts = edge_verts_storage.create(|dst| {
            {
                zero_bytes(dst, 128);
                *dst.add(0).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(4).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(8).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(12).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(16).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(20).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(24).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(28).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(32).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(36).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(40).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(44).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(48).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(52).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(56).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(60).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(64).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(68).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(72).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(76).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(80).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(84).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(88).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(92).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(96).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(100).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(104).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(108).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(112).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(116).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
                *dst.add(120).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    - e;
                *dst.add(124).cast::<f32>() = *(this
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                    + e;
            };
        });
        ffi::vbo_container_fill(
            this.add(BOX_SELECTOR_EDGE_VBO),
            ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
            128u64 as u32,
            edge_verts,
        );
        if !(ffi::vbo_container_valid(this.add(BOX_SELECTOR_EDGE_INDEX_VBO))) {
            static ONCE_INDEX_2: OnceValue<96> = OnceValue::new(None);
            let index_2 = ONCE_INDEX_2.get(|dst| {
                {
                    zero_bytes(dst, 96);
                    *dst.add(0).cast::<u32>() = 0i32 as u32;
                    *dst.add(4).cast::<u32>() = 1i32 as u32;
                    *dst.add(8).cast::<u32>() = 2i32 as u32;
                    *dst.add(12).cast::<u32>() = 0i32 as u32;
                    *dst.add(16).cast::<u32>() = 2i32 as u32;
                    *dst.add(20).cast::<u32>() = 3i32 as u32;
                    *dst.add(24).cast::<u32>() = 4i32 as u32;
                    *dst.add(28).cast::<u32>() = 5i32 as u32;
                    *dst.add(32).cast::<u32>() = 6i32 as u32;
                    *dst.add(36).cast::<u32>() = 4i32 as u32;
                    *dst.add(40).cast::<u32>() = 6i32 as u32;
                    *dst.add(44).cast::<u32>() = 7i32 as u32;
                    *dst.add(48).cast::<u32>() = 8i32 as u32;
                    *dst.add(52).cast::<u32>() = 9i32 as u32;
                    *dst.add(56).cast::<u32>() = 10i32 as u32;
                    *dst.add(60).cast::<u32>() = 8i32 as u32;
                    *dst.add(64).cast::<u32>() = 10i32 as u32;
                    *dst.add(68).cast::<u32>() = 11i32 as u32;
                    *dst.add(72).cast::<u32>() = 12i32 as u32;
                    *dst.add(76).cast::<u32>() = 13i32 as u32;
                    *dst.add(80).cast::<u32>() = 14i32 as u32;
                    *dst.add(84).cast::<u32>() = 12i32 as u32;
                    *dst.add(88).cast::<u32>() = 14i32 as u32;
                    *dst.add(92).cast::<u32>() = 15i32 as u32;
                };
            });
            ffi::vbo_container_fill(
                this.add(BOX_SELECTOR_EDGE_INDEX_VBO),
                ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                96u64 as u32,
                index_2,
            );
        }
        // Set GL and shader state
        ffi::graphics_set_gl_state(graphics, this.add(BOX_SELECTOR_GL_STATE));
        if *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>() == 1i32.wrapping_neg() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>() = ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"simple_2d #FLIPPED"));
                    }),
                );
            }
        }
        ffi::shaders_set_program(shaders, *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>());
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                proj_matrix.add(MAT4_ENTRIES),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): 2D corners
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 2i32);
        }
        // Draw fill
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                fill_color,
            );
        }
        let fill_vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let fill_vbos = fill_vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = this.add(BOX_SELECTOR_FILL_VBO);
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>(),
            fill_vbos,
            ffi::vbo_container_id(this.add(BOX_SELECTOR_FILL_INDEX_VBO)),
        );
        ffi::graphics_draw_elements(graphics, 4i32 as u32, 6i32 as u32, 5125i32 as u32, NULL);
        // Draw edge
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                edge_color,
            );
        }
        let edge_vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let edge_vbos = edge_vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = this.add(BOX_SELECTOR_EDGE_VBO);
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            *this.add(BOX_SELECTOR_SHADER_ID).cast::<i32>(),
            edge_vbos,
            ffi::vbo_container_id(this.add(BOX_SELECTOR_EDGE_INDEX_VBO)),
        );
        ffi::graphics_draw_elements(graphics, 4i32 as u32, 24i32 as u32, 5125i32 as u32, NULL);
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

pub(crate) unsafe fn release_box_selector(p: Ptr) {
    for slot in [
        BOX_SELECTOR_EDGE_INDEX_VBO,
        BOX_SELECTOR_FILL_INDEX_VBO,
        BOX_SELECTOR_EDGE_VBO,
        BOX_SELECTOR_FILL_VBO,
    ] {
        unsafe {
            crate::graphics::vbocontainer::destroy_vbo_container_vbo_container(p.add(slot));
        }
    }
}
