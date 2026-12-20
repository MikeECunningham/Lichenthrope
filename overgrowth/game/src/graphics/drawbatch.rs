//! Graphics/drawbatch from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: drawbatch.cpp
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
#[path = "bindings/drawbatch.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view};

const DRAW_BATCH_UNIFORMS: usize = 1056;
const UNIFORM_NAME: usize = 8;
const UNIFORM_TYPE: usize = 0;
const UNIFORM_DATA: usize = 40;
const DRAW_BATCH_VISIBLE: usize = 0;
const DRAW_BATCH_NO_VBO: usize = 1;
const DRAW_BATCH_SHADOW_OFFSET: usize = 4;
const DRAW_BATCH_COLOR: usize = 20;
const DRAW_BATCH_NORMALS: usize = 40;
const DRAW_BATCH_VERTICES: usize = 64;
const DRAW_BATCH_TEX_COORDS: usize = 88;
const DRAW_BATCH_FACES: usize = 312;
const DRAW_BATCH_VBO_NORMALS: usize = 344;
const DRAW_BATCH_VBO_VERTICES: usize = 360;
const DRAW_BATCH_VBO_TEX_COORDS: usize = 376;
const DRAW_BATCH_VBO_FACES: usize = 504;
const DRAW_BATCH_BOUNDING_SPHERE_CENTER: usize = 520;
const DRAW_BATCH_NORMAL_PTR: usize = 536;
const DRAW_BATCH_VERTEX_PTR: usize = 544;
const DRAW_BATCH_FACE_PTR: usize = 616;
const DRAW_BATCH_NUM_FACE_IDS: usize = 624;
const DRAW_BATCH_DRAW_TIMES: usize = 628;
const DRAW_BATCH_ADDED_BATCHES: usize = 632;
const DRAW_BATCH_USE_CAM_POS: usize = 656;
const DRAW_BATCH_USE_TIME: usize = 657;
const DRAW_BATCH_USE_LIGHT: usize = 658;
const DRAW_BATCH_TRANSPARENT: usize = 659;
const DRAW_BATCH_GL_STATE: usize = 660;
const DRAW_BATCH_SHADOW_PROJ_MATRIX: usize = 680;
const DRAW_BATCH_SHADOW_VIEW_MATRIX: usize = 744;
const DRAW_BATCH_DEPTH_FUNC: usize = 808;
const DRAW_BATCH_POLYGON_OFFSET: usize = 812;
const DRAW_BATCH_TRANSFORM: usize = 816;
const DRAW_BATCH_INV_TRANSPOSE_TRANSFORM: usize = 880;
const DRAW_BATCH_SHADER_ID: usize = 916;
const DRAW_BATCH_TEXTURE_REF: usize = 920;
const DRAW_BATCH_TO_DELETE: usize = 1048;
const DRAW_BATCH_TEX_COORD_PTR: usize = 552;
const DRAW_BATCH_TEX_COORD_ELEMENTS: usize = 280;
const DRAW_BATCH_USE_VBO_TEXCOORDS: usize = 336;
const SHADERS_BOUND_PROGRAM: usize = 48;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const VEC3_ENTRIES: usize = 0;
const MAT3: u32 = 0u32;
const MAT4: u32 = 1u32;
const FLOAT: u32 = 4u32;
const VEC3: u32 = 2u32;
const VEC4: u32 = 3u32;

// DrawBatch::AddUniformFloat
pub(crate) unsafe extern "C" fn draw_batch_add_uniform_float(this: Ptr, name: Ptr, data: f32) {
    unsafe {
        ffi::vector_resize(
            this.add(DRAW_BATCH_UNIFORMS),
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).len()).wrapping_add(1i32 as u64),
        );
        ffi::basic_string_assign(
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_NAME),
            name,
        );
        *((view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_TYPE))
            .cast::<u32>() = FLOAT;
        ffi::vector_resize_2(
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_DATA),
            1i32 as u64,
        );
        *(view::elements::<4>(
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_DATA),
        )
        .get(0i32 as u64))
        .cast::<f32>() = data;
    }
}

// DrawBatch::AddUniformVec3
pub(crate) unsafe extern "C" fn draw_batch_add_uniform_vec3(this: Ptr, name: Ptr, data: Ptr) {
    unsafe {
        ffi::vector_resize(
            this.add(DRAW_BATCH_UNIFORMS),
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).len()).wrapping_add(1i32 as u64),
        );
        ffi::basic_string_assign(
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_NAME),
            name,
        );
        *((view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_TYPE))
            .cast::<u32>() = VEC3;
        ffi::vector_resize_2(
            (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_DATA),
            3i32 as u64,
        );
        ffi::memcpy(
            view::elements::<4>(
                (view::elements::<72>(this.add(DRAW_BATCH_UNIFORMS)).back()).add(UNIFORM_DATA),
            )
            .get(0i32 as u64),
            data,
            (3i32 as u64).wrapping_mul(4u64),
        );
    }
}

// DrawBatch::AddUniformVec3
pub(crate) unsafe extern "C" fn draw_batch_add_uniform_vec3_2(this: Ptr, name: Ptr, data: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_vec3(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, name);
                }),
                data,
            );
        }
    }
}

// DrawBatch::DrawBatch
pub(crate) unsafe extern "C" fn initialize_draw_batch_draw_batch(this: Ptr) {
    unsafe {
        *this.add(DRAW_BATCH_VISIBLE).cast::<bool>() = true;
        *this.add(DRAW_BATCH_NO_VBO).cast::<bool>() = false;
        (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(this.add(DRAW_BATCH_SHADOW_OFFSET));
        (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(this.add(DRAW_BATCH_COLOR));
        ffi::init_vector(this.add(DRAW_BATCH_NORMALS));
        ffi::init_vector(this.add(DRAW_BATCH_VERTICES));
        ffi::init_array_vector(this.add(DRAW_BATCH_TEX_COORDS));
        ffi::init_vector_2(this.add(DRAW_BATCH_FACES));
        ffi::init_reference_counter(this.add(DRAW_BATCH_VBO_NORMALS));
        ffi::init_reference_counter(this.add(DRAW_BATCH_VBO_VERTICES));
        ffi::init_array_reference_counter(this.add(DRAW_BATCH_VBO_TEX_COORDS));
        ffi::init_reference_counter(this.add(DRAW_BATCH_VBO_FACES));
        (view::Components::<3>::splat(0.0)).store(this.add(DRAW_BATCH_BOUNDING_SPHERE_CENTER));
        *this.add(DRAW_BATCH_NORMAL_PTR).cast::<Ptr>() = NULL;
        *this.add(DRAW_BATCH_VERTEX_PTR).cast::<Ptr>() = NULL;
        *this.add(DRAW_BATCH_FACE_PTR).cast::<Ptr>() = NULL;
        *this.add(DRAW_BATCH_NUM_FACE_IDS).cast::<u32>() = 0i32 as u32;
        *this.add(DRAW_BATCH_DRAW_TIMES).cast::<i32>() = 0i32;
        ffi::init_vector_3(this.add(DRAW_BATCH_ADDED_BATCHES));
        *this.add(DRAW_BATCH_USE_CAM_POS).cast::<bool>() = false;
        *this.add(DRAW_BATCH_USE_TIME).cast::<bool>() = false;
        *this.add(DRAW_BATCH_USE_LIGHT).cast::<bool>() = false;
        *this.add(DRAW_BATCH_TRANSPARENT).cast::<bool>() = false;
        ffi::init_gl_state(this.add(DRAW_BATCH_GL_STATE));
        ffi::init_mat4(this.add(DRAW_BATCH_SHADOW_PROJ_MATRIX));
        ffi::init_mat4(this.add(DRAW_BATCH_SHADOW_VIEW_MATRIX));
        *this.add(DRAW_BATCH_DEPTH_FUNC).cast::<u32>() = 515i32 as u32;
        *this.add(DRAW_BATCH_POLYGON_OFFSET).cast::<bool>() = false;
        ffi::init_mat4(this.add(DRAW_BATCH_TRANSFORM));
        crate::math::mat3::initialize_mat3_mat3_3(
            this.add(DRAW_BATCH_INV_TRANSPOSE_TRANSFORM),
            1.0,
        );
        *this.add(DRAW_BATCH_SHADER_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::init_array_texture_ref(this.add(DRAW_BATCH_TEXTURE_REF));
        *this.add(DRAW_BATCH_TO_DELETE).cast::<bool>() = false;
        ffi::init_vector_4(this.add(DRAW_BATCH_UNIFORMS));
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                (view::Components::<4>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(DRAW_BATCH_COLOR));
        }
        {
            let mut i: i32 = 0i32;
            while i < 8i32 {
                {
                    *(array_element::<8>(this.add(DRAW_BATCH_TEX_COORD_PTR), i as isize))
                        .cast::<Ptr>() = NULL;
                    *(array_element::<4>(this.add(DRAW_BATCH_TEX_COORD_ELEMENTS), i as isize))
                        .cast::<i32>() = 0i32;
                    *(array_element::<1>(this.add(DRAW_BATCH_USE_VBO_TEXCOORDS), i as isize))
                        .cast::<bool>() = true;
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let range1: Ptr = this.add(DRAW_BATCH_TEXTURE_REF);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((32i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i_2: Ptr = begin1;
                    {
                        ffi::texture_ref_clear(i_2);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
    }
}

// Uniform::Apply
pub(crate) unsafe extern "C" fn uniform_apply(this: Ptr) {
    unsafe {
        let bound_program: i32 = *ffi::shaders_instance()
            .add(SHADERS_BOUND_PROGRAM)
            .cast::<i32>();
        let var: i32 = ffi::shaders_return_shader_variable(
            ffi::shaders_instance(),
            this.add(UNIFORM_NAME),
            bound_program,
        );
        {
            match *this.add(UNIFORM_TYPE).cast::<u32>() as i32 {
                key if key == (MAT3 as i32) => {
                    ffi::shaders_set_uniform_mat3(
                        ffi::shaders_instance(),
                        var,
                        view::elements::<4>(this.add(UNIFORM_DATA)).get(0i32 as u64),
                    );
                }
                key if key == (MAT4 as i32) => {
                    ffi::shaders_set_uniform_mat4(
                        ffi::shaders_instance(),
                        var,
                        view::elements::<4>(this.add(UNIFORM_DATA)).get(0i32 as u64),
                    );
                }
                key if key == (VEC3 as i32) => {
                    ffi::shaders_set_uniform_vec3(
                        ffi::shaders_instance(),
                        var,
                        view::elements::<4>(this.add(UNIFORM_DATA)).get(0i32 as u64),
                    );
                }
                key if key == (VEC4 as i32) => {
                    ffi::shaders_set_uniform_vec4(
                        ffi::shaders_instance(),
                        var,
                        view::elements::<4>(this.add(UNIFORM_DATA)).get(0i32 as u64),
                    );
                }
                key if key == (FLOAT as i32) => {
                    ffi::shaders_set_uniform_float(
                        ffi::shaders_instance(),
                        var,
                        view::elements::<4>(this.add(UNIFORM_DATA)).get(0i32 as u64),
                    );
                }
                _ => {}
            }
        }
    }
}

// DrawBatch::Dispose
pub(crate) unsafe extern "C" fn draw_batch_dispose(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(DRAW_BATCH_NORMALS));
        ffi::vector_clear(this.add(DRAW_BATCH_VERTICES));
        {
            let range1: Ptr = this.add(DRAW_BATCH_TEX_COORDS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((8i64 as isize) * 24);
            while begin1 != end1 {
                {
                    let tex_coord: Ptr = begin1;
                    {
                        ffi::vector_clear(tex_coord);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 24);
            }
        }
        ffi::vector_clear_2(this.add(DRAW_BATCH_FACES));
        ffi::vector_clear_3(this.add(DRAW_BATCH_UNIFORMS));
        ffi::vbo_container_dispose(ffi::reference_counter_get(this.add(DRAW_BATCH_VBO_FACES)));
        ffi::vbo_container_dispose(ffi::reference_counter_get(
            this.add(DRAW_BATCH_VBO_VERTICES),
        ));
        ffi::vbo_container_dispose(ffi::reference_counter_get(this.add(DRAW_BATCH_VBO_NORMALS)));
        {
            let range1_2: Ptr = this.add(DRAW_BATCH_VBO_TEX_COORDS);
            let mut begin1_2: Ptr = range1_2;
            let end1_2: Ptr = range1_2.wrapping_offset((8i64 as isize) * 16);
            while begin1_2 != end1_2 {
                {
                    let vbo_tex_coord: Ptr = begin1_2;
                    {
                        ffi::vbo_container_dispose(ffi::reference_counter_get(vbo_tex_coord));
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 16);
            }
        }
        *this.add(DRAW_BATCH_DRAW_TIMES).cast::<i32>() = 0i32;
    }
}

// DrawBatch::SetStartState
pub(crate) unsafe extern "C" fn draw_batch_set_start_state(this: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        ffi::graphics_set_depth_func(
            graphics,
            *this.add(DRAW_BATCH_DEPTH_FUNC).cast::<u32>() as i32,
        );
        ffi::graphics_set_polygon_offset(
            graphics,
            *this.add(DRAW_BATCH_POLYGON_OFFSET).cast::<bool>(),
        );
        ffi::graphics_set_gl_state(graphics, this.add(DRAW_BATCH_GL_STATE));
        ffi::shaders_set_program(shaders, *this.add(DRAW_BATCH_SHADER_ID).cast::<i32>());
        {
            let range1: Ptr = this.add(DRAW_BATCH_UNIFORMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let uniform: Ptr = view::cursor(begin1);
                    {
                        ffi::uniform_apply(uniform);
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        if *this.add(DRAW_BATCH_USE_CAM_POS).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3_2(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"cam_pos"));
                    }),
                    tmp_2.create(|dst| {
                        ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                    }),
                );
            }
        }
        if *this.add(DRAW_BATCH_USE_TIME).cast::<bool>() {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float_2(
                    shaders,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"time"));
                    }),
                    tmp_4.put(ffi::timer_get_render_time(ffi::global_game_timer())),
                );
            }
        }
        if *this.add(DRAW_BATCH_USE_LIGHT).cast::<bool>() {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3_2(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"ws_light"));
                    }),
                    (*ffi::global_primary_light().cast::<Ptr>()).add(SCENE_LIGHT_POS),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4_2(
                    shaders,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"primary_light_color"));
                    }),
                    tmp_7.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(
                                (*ffi::global_primary_light().cast::<Ptr>()).add(SCENE_LIGHT_COLOR),
                            )
                            .0;
                            view::Components::<4>([
                                v[0],
                                v[1],
                                v[2],
                                *((*ffi::global_primary_light().cast::<Ptr>())
                                    .add(SCENE_LIGHT_INTENSITY))
                                .cast::<f32>(),
                            ])
                        })
                        .store(dst);
                    }),
                );
            }
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4_2(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string_3(dst, c_text(c"uniform_color"));
                }),
                this.add(DRAW_BATCH_COLOR),
            );
        }
        {
            let mut i: i32 = 0i32;
            while i < 32i32 {
                {
                    if ffi::texture_ref_valid(array_element::<4>(
                        this.add(DRAW_BATCH_TEXTURE_REF),
                        i as isize,
                    )) {
                        ffi::textures_bind_texture(
                            textures,
                            array_element::<4>(this.add(DRAW_BATCH_TEXTURE_REF), i as isize),
                            i,
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if *this.add(DRAW_BATCH_TRANSPARENT).cast::<bool>()
            && *graphics
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(graphics, true);
        }
    }
}

// DrawBatch::SetEndState
pub(crate) unsafe extern "C" fn draw_batch_set_end_state(this: Ptr) {
    unsafe {
        if *this.add(DRAW_BATCH_TRANSPARENT).cast::<bool>()
            && *ffi::graphics_instance()
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), false);
        }
    }
}

// DrawBatch::SetUniformVec3
pub(crate) unsafe extern "C" fn draw_batch_set_uniform_vec3(this: Ptr, name: Ptr, data: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(DRAW_BATCH_UNIFORMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let uniform: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(uniform.add(UNIFORM_NAME), name) {
                            ffi::memcpy(
                                view::elements::<4>(uniform.add(UNIFORM_DATA)).get(0i32 as u64),
                                data.add(VEC3_ENTRIES),
                                (3i32 as u64).wrapping_mul(4u64),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
    }
}

/// Release the texture array before the shared VBO handles. AddedBatch
/// borrows its supplying batch. Uniform names and float arrays own storage.
pub(crate) unsafe extern "C" fn release_batch(dst: Ptr) {
    use crate::view::{
        handles::vbo,
        nodes::{Array, Field},
        records::geometry,
    };
    unsafe {
        geometry::UNIFORMS.free(dst.add(DRAW_BATCH_UNIFORMS));
        for slot in (0..32).rev() {
            crate::graphics::textureref::destroy_texture_ref_texture_ref(
                dst.add(DRAW_BATCH_TEXTURE_REF + slot * 4),
            );
        }
        Array::<24>::release(dst.add(DRAW_BATCH_ADDED_BATCHES));
        vbo::destroy(dst.add(DRAW_BATCH_VBO_FACES));
        for slot in (0..8).rev() {
            vbo::destroy(dst.add(DRAW_BATCH_VBO_TEX_COORDS + slot * 16));
        }
        vbo::destroy(dst.add(DRAW_BATCH_VBO_VERTICES));
        vbo::destroy(dst.add(DRAW_BATCH_VBO_NORMALS));
        Array::<4>::release(dst.add(DRAW_BATCH_FACES));
        for slot in (0..8).rev() {
            Array::<4>::release(dst.add(DRAW_BATCH_TEX_COORDS + slot * 24));
        }
        Array::<4>::release(dst.add(DRAW_BATCH_VERTICES));
        Array::<4>::release(dst.add(DRAW_BATCH_NORMALS));
    }
}
