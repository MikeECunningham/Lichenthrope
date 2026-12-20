//! Graphics/bloodsurface from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: bloodsurface.cpp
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
#[path = "bindings/bloodsurface.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const MODEL_VERTICES: usize = 8;
const MODEL_FACES: usize = 200;
const MODEL_TEX_COORDS: usize = 128;
const SURFACE_WALKER_TYPE: usize = 36;
const BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY: usize = 0;
const BLOOD_SURFACE_BLOOD_TEX: usize = 4;
const BLOOD_SURFACE_BLOOD_WORK_TEX: usize = 8;
const BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER: usize = 16;
const BLOOD_SURFACE_DRIP_UPDATE_DELAY: usize = 32;
const BLOOD_SURFACE_DRY_DELAY: usize = 36;
const BLOOD_SURFACE_DRY_STEPS: usize = 40;
const BLOOD_SURFACE_FRAMEBUFFER_CREATED: usize = 44;
const BLOOD_SURFACE_SURFACE_WALKERS: usize = 48;
const BLOOD_SURFACE_CUT_LINES: usize = 72;
const BLOOD_SURFACE_MODEL_SURFACE_WALKER: usize = 96;
const BLOOD_SURFACE_SIMPLE_2D_ID: usize = 120;
const BLOOD_SURFACE_SIMPLE_2D_STAB_ID: usize = 124;
const BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID: usize = 128;
const BLOOD_SURFACE_IGNITE_ID: usize = 132;
const BLOOD_SURFACE_EXTINGUISH_ID: usize = 136;
const BLOOD_SURFACE_SIMPLE_2D: usize = 144;
const BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE: usize = 152;
const BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY: usize = 160;
const BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE: usize = 168;
const BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH: usize = 176;
const BLOOD_SURFACE_MODEL: usize = 24;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const GRAPHICS_CONFIG: usize = 100;
const TIMER_GAME_TIME: usize = 16;
const SURFACE_WALKER_TRI: usize = 4;
const SURFACE_WALKER_LAST_TRI: usize = 8;
const SURFACE_WALKER_POS: usize = 12;
const SURFACE_WALKER_AMOUNT: usize = 24;
const SURFACE_WALKER_CAN_DRIP: usize = 32;
const SURFACE_WALKER_DELAY: usize = 28;
const CUT_LINE_START: usize = 0;
const CUT_LINE_END: usize = 8;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const FATAL: u32 = 32u32;
const ERROR: u32 = 16u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_FRAME: u32 = 64u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_FULL: u32 = 2u32;
const BLOOD: u32 = 0u32;
const K_NONE: u32 = 0u32;

use crate::{blood, movement::Vec3};
use std::ffi::c_void;

// The mesh owns its vectors and outlives this call. Skinning can change
// transformed vertices, but does not reallocate any of the model arrays.
unsafe fn surface_mesh(model: Ptr, getter: Ptr) -> blood::Mesh {
    unsafe {
        let vertices = view::elements::<4>(model.add(MODEL_VERTICES));
        let faces = view::elements::<4>(model.add(MODEL_FACES));
        let texture = view::elements::<4>(model.add(MODEL_TEX_COORDS));
        blood::Mesh {
            vertices: vertices.first.cast(),
            count: vertices.len() as usize / 3,
            faces: faces.first.cast(),
            triangles: faces.len() as usize / 3,
            texture: texture.first.cast(),
            coords: texture.len() as usize / 2,
            getter: getter.cast(),
            vertex,
        }
    }
}

unsafe fn mesh(this: Ptr, transformed: bool) -> blood::Mesh {
    unsafe {
        let getter = if transformed {
            *this
                .add(BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER)
                .cast::<Ptr>()
        } else {
            std::ptr::null_mut()
        };
        surface_mesh(*this.add(BLOOD_SURFACE_MODEL).cast::<Ptr>(), getter)
    }
}

extern "C" fn vertex(ctx: *mut c_void, i: i32, out: &mut Vec3) {
    unsafe {
        ffi::transformed_vertex_getter_get_transformed_vertex(
            std::ptr::from_mut(out).cast(),
            ctx.cast(),
            i,
        );
    }
}

struct Crossings {
    walker: Ptr,
    traces: Ptr,
}

extern "C" fn cross(
    ctx: *mut c_void,
    w: &mut blood::Walker,
    points: &mut [Vec3; 3],
    dir: &Vec3,
    dist: f32,
) -> blood::Crossing {
    unsafe {
        let context = &*ctx.cast::<Crossings>();
        // The traversal loop rejects any type outside the three effects.
        let trace = context.traces.add(w.kind as usize * 24);
        ffi::model_surface_walker_move(
            context.walker,
            std::ptr::from_mut(w).cast(),
            points.as_mut_ptr().cast(),
            std::ptr::from_ref(dir).cast_mut().cast(),
            dist,
            trace,
        )
    }
}
extern "C" fn variation(min: f32, max: f32) -> f32 {
    unsafe { crate::host_callbacks::ranged_random_float(min, max) }
}

// VertCoordLayout

// Overgrowth Online (GL 4.6 stage 2.4): texture-space 2D points (vert_coord only)
pub(crate) unsafe extern "C" fn vert_coord_layout() -> Ptr {
    unsafe {
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 2i32);
        }
        layout
    }
}

// BloodSurface::BloodSurface
pub(crate) unsafe extern "C" fn initialize_blood_surface_blood_surface(
    this: Ptr,
    transformed_vertex_getter: Ptr,
) {
    unsafe {
        *this
            .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
            .cast::<bool>() = false;
        ffi::init_texture_ref(this.add(BLOOD_SURFACE_BLOOD_TEX));
        ffi::init_texture_ref(this.add(BLOOD_SURFACE_BLOOD_WORK_TEX));
        *this
            .add(BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER)
            .cast::<Ptr>() = transformed_vertex_getter;
        *this.add(BLOOD_SURFACE_DRIP_UPDATE_DELAY).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_DRY_DELAY).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_DRY_STEPS).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() = false;
        ffi::init_list(this.add(BLOOD_SURFACE_SURFACE_WALKERS));
        ffi::init_vector(this.add(BLOOD_SURFACE_CUT_LINES));
        ffi::init_model_surface_walker(this.add(BLOOD_SURFACE_MODEL_SURFACE_WALKER));
        *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>() = 0i32;
        *this
            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
            .cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>() = 0i32;
        *this.add(BLOOD_SURFACE_SIMPLE_2D).cast::<Ptr>() = c_text(c"simple_2d");
        *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE).cast::<Ptr>() =
            c_text(c"simple_2d #STAB #TEXTURE");
        *this
            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY)
            .cast::<Ptr>() = c_text(c"character_accumulate #DRY");
        *this
            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE)
            .cast::<Ptr>() = c_text(c"character_accumulate #IGNITE");
        *this
            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH)
            .cast::<Ptr>() = c_text(c"character_accumulate #EXTINGUISH");
    }
}

pub(crate) unsafe extern "C" fn destroy_blood_surface_blood_surface(this: Ptr) {
    unsafe {
        if !(!(ffi::texture_ref_valid(this.add(BLOOD_SURFACE_BLOOD_TEX)))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"blood.cpp", 141)
                    .bytes(b"Failed assert \x22!blood_tex.valid()\x22")
                    .newline();
            }
        }
        if !(!(ffi::texture_ref_valid(this.add(BLOOD_SURFACE_BLOOD_WORK_TEX)))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"blood.cpp", 142)
                    .bytes(b"Failed assert \x22!blood_work_tex.valid()\x22")
                    .newline();
            }
        }
        // Dispose detaches GPU state. The owner's final release still
        // needs to retire the per-triangle adjacency and walker storage.
        use crate::graphics::textureref::destroy_texture_ref_texture_ref as release;
        use crate::view::nodes::{Array, Field};
        Array::<28>::release(this.add(BLOOD_SURFACE_MODEL_SURFACE_WALKER));
        Array::<16>::release(this.add(BLOOD_SURFACE_CUT_LINES));
        ffi::list_clear(this.add(BLOOD_SURFACE_SURFACE_WALKERS));
        release(this.add(BLOOD_SURFACE_BLOOD_WORK_TEX));
        release(this.add(BLOOD_SURFACE_BLOOD_TEX));
    }
}

// BloodSurface::Dispose
pub(crate) unsafe extern "C" fn blood_surface_dispose(this: Ptr) {
    unsafe {
        ffi::texture_ref_clear(this.add(BLOOD_SURFACE_BLOOD_TEX));
        ffi::texture_ref_clear(this.add(BLOOD_SURFACE_BLOOD_WORK_TEX));
    }
}

// BloodSurface::InitShaders
pub(crate) unsafe extern "C" fn blood_surface_init_shaders(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(BLOOD_SURFACE_SIMPLE_2D).cast::<Ptr>());
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE).cast::<Ptr>(),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                .cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY)
                            .cast::<Ptr>(),
                    );
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE)
                            .cast::<Ptr>(),
                    );
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp_5.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH)
                            .cast::<Ptr>(),
                    );
                }),
            );
        }
        if !(*ffi::global_blood_uniforms_inited().cast::<bool>()) {
            ffi::blood_surface_init_uniforms(this);
            *ffi::global_blood_uniforms_inited().cast::<bool>() = true;
        }
    }
}

// BloodSurface::InitUniforms
pub(crate) unsafe extern "C" fn blood_surface_init_uniforms(this: Ptr) {
    unsafe {
        // Pre-warm uniforms
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>(),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>(),
            );
        }
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>(),
        );
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>(),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>(),
            );
        }
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this
                .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                .cast::<i32>(),
        );
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_width"));
                }),
                *this
                    .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                    .cast::<i32>(),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_height"));
                }),
                *this
                    .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                    .cast::<i32>(),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                *this
                    .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                    .cast::<i32>(),
            );
        }
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
        );
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_width"));
                }),
                *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_height"));
                }),
                *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
            );
        }
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
        );
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_width"));
                }),
                *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tex_height"));
                }),
                *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                ffi::shaders_instance(),
                tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
            );
        }
    }
}

// BloodSurface::PreDrawFrame
pub(crate) unsafe extern "C" fn blood_surface_pre_draw_frame(this: Ptr, width: i32, height: i32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_blood_surface_pre_draw().cast::<bool>() {
            return;
        }
        if !(*this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>()) {
            let textures: Ptr = ffi::textures_instance();
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(BLOOD_SURFACE_BLOOD_TEX),
                    tmp.create(|dst| {
                        ffi::textures_make_texture_color(
                            dst, textures, width, height, 6408i32, 6408i32, 0.0f32, 0.0f32, 0.0f32,
                            0.0f32, true,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(BLOOD_SURFACE_BLOOD_TEX),
                c_text(c"Blood Surface"),
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    tmp_2.create(|dst| {
                        ffi::textures_make_texture_color(
                            dst, textures, width, height, 6408i32, 6408i32, 0.0f32, 0.0f32, 0.0f32,
                            0.0f32, true,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                c_text(c"Blood Surface - Work"),
            );
            // into blood_tex through BindRenderTarget)
            *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() = true;
            ffi::blood_surface_init_shaders(this);
        }
    }
}

// BloodSurface::AttachToModel
pub(crate) unsafe extern "C" fn blood_surface_attach_to_model(this: Ptr, attach_model: Ptr) {
    unsafe {
        *this.add(BLOOD_SURFACE_MODEL).cast::<Ptr>() = attach_model;
        ffi::model_surface_walker_attach_to(
            this.add(BLOOD_SURFACE_MODEL_SURFACE_WALKER),
            attach_model.add(MODEL_VERTICES),
            attach_model.add(MODEL_FACES),
        );
    }
}

// BloodSurface::Update
pub(crate) unsafe extern "C" fn blood_surface_update(
    this: Ptr,
    scenegraph: Ptr,
    timestep: f32,
    force_update: bool,
) {
    unsafe {
        let trace_storage = std::pin::pin!(Storage::<72>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..3).rev() {
                    unsafe { ffi::drop_vector(base.add(i * 24)) }
                }
            }
            Some(destroy_values)
        }));
        let trace = trace_storage.create(|dst| ffi::init_array_vector(dst));
        if blood::lich_blood_due(&mut *this.add(BLOOD_SURFACE_DRIP_UPDATE_DELAY).cast::<i32>())
            && !(ffi::list_empty(this.add(BLOOD_SURFACE_SURFACE_WALKERS)))
        {
            let _p222 = crate::graphics::frame_timers::zone(c"Update drips");
            let mut context = Crossings {
                walker: this.add(BLOOD_SURFACE_MODEL_SURFACE_WALKER),
                traces: trace,
            };
            let surface = mesh(this, true);
            {
                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter = iter_storage.create(|dst| {
                    ffi::list_begin(dst, this.add(BLOOD_SURFACE_SURFACE_WALKERS));
                });
                while {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different(
                        iter,
                        tmp.create(|dst| {
                            ffi::list_end(dst, this.add(BLOOD_SURFACE_SURFACE_WALKERS));
                        }),
                    )
                } {
                    'body_1: {
                        let position_storage = std::pin::pin!(Storage::<12>::new(None));
                        let position = position_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let action = blood::lich_blood_advance(
                            &surface,
                            &mut *ffi::list_iterator_star(iter).cast::<blood::Walker>(),
                            timestep,
                            (&raw mut context).cast(),
                            cross,
                            &mut *position.cast::<Vec3>(),
                        );
                        if action == 2i32.wrapping_neg() {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"blood.cpp", 228)
                                    .bytes(b"Max reps exceeded")
                                    .newline();
                            }
                        }
                        if (action == 0i32) || (action == 2i32.wrapping_neg()) {
                            ffi::list_iterator_next(iter);
                            break 'body_1;
                        }
                        if action > 0i32 {
                            let blood: bool = action == 1i32;
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::particle_system_make_particle(
                                    *scenegraph.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>(),
                                    scenegraph,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            if blood {
                                                c_text(c"Data/Particles/blooddrop.xml")
                                            } else {
                                                c_text(c"Data/Particles/waterdrop.xml")
                                            },
                                        );
                                    }),
                                    position,
                                    tmp_4.create(|dst| {
                                        (view::Components::<3>::splat(0.0f32)).store(dst);
                                    }),
                                    if blood {
                                        tmp_5.create(|dst| {
                                            copy_bytes(
                                                ffi::graphics_config_blood_color(
                                                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                                ),
                                                dst,
                                                12,
                                            );
                                        })
                                    } else {
                                        tmp_6.create(|dst| {
                                            (view::Components::<3>::splat(1.0f32)).store(dst);
                                        })
                                    },
                                );
                            }
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::list_iterator_assign(
                                iter,
                                tmp_8.create(|dst| {
                                    ffi::list_erase(
                                        dst,
                                        this.add(BLOOD_SURFACE_SURFACE_WALKERS),
                                        tmp_7.create(|dst| {
                                            ffi::init_list_const_iterator(dst, iter);
                                        }),
                                    );
                                }),
                            );
                        }
                    }
                }
            }
        }
        let proj_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj = {
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
            proj_storage.create(|dst| {
                ffi::reverse_z(
                    dst,
                    tmp_13.create(|dst| {
                        ffi::glm_ortho(
                            dst,
                            tmp_9.put(0.0f32),
                            tmp_10.put(1.0f32),
                            tmp_11.put(0.0f32),
                            tmp_12.put(1.0f32),
                        );
                    }),
                );
            })
        };
        let needs_update: bool = ((!(view::elements::<28>(trace).is_empty())
            || !(view::elements::<28>(trace.wrapping_add(24)).is_empty()))
            || !(view::elements::<28>(trace.wrapping_add(48)).is_empty()))
            || !(view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES)).is_empty());
        let passes: u32 = blood::lich_blood_pass(
            *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>(),
            force_update,
            needs_update,
            &mut *this.add(BLOOD_SURFACE_DRY_DELAY).cast::<i32>(),
            &mut *this.add(BLOOD_SURFACE_DRY_STEPS).cast::<i32>(),
        );
        if (passes & (1i32 as u32)) != 0u32 {
            let _p252 = crate::graphics::frame_timers::zone(c"Update texture with drips and cuts");
            ffi::blood_surface_start_drawing_to_blood_texture(this);
            ffi::shaders_set_program(
                ffi::shaders_instance(),
                *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>(),
            );
            let ts: f32 = 1.0f32
                / (ffi::textures_get_width(
                    ffi::textures_instance(),
                    this.add(BLOOD_SURFACE_BLOOD_TEX),
                ) as f32);
            ffi::graphics_set_blend_func(ffi::graphics_instance(), 770i32, 771i32);
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    ffi::shaders_instance(),
                    tmp_14.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                    }),
                    proj,
                );
            }
            ffi::graphics_set_line_width(ffi::graphics_instance(), 1i32);
            let blood_points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let blood_points = blood_points_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            {
                let mut i: i32 = 0i32;
                while i < 3i32 {
                    'body_2: {
                        if view::elements::<28>(array_element::<24>(trace, i as isize)).is_empty()
                            && ((i != 0i32)
                                || view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES))
                                    .is_empty())
                        {
                            break 'body_2;
                        }
                        {
                            match i {
                                0i32 => {
                                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4(
                                        ffi::shaders_instance(),
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"color"));
                                        }),
                                        tmp_16.create(|dst| {
                                            (view::Components::<4>([
                                                1.0f32,
                                                (253.0f32 / 255.0f32),
                                                0.0f32,
                                                1.0f32,
                                            ]))
                                            .store(dst);
                                        }),
                                    );
                                }
                                1i32 => {
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4(
                                        ffi::shaders_instance(),
                                        tmp_17.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"color"));
                                        }),
                                        tmp_18.create(|dst| {
                                            (view::Components::<4>([
                                                0.0f32,
                                                (253.0f32 / 255.0f32),
                                                0.0f32,
                                                1.0f32,
                                            ]))
                                            .store(dst);
                                        }),
                                    );
                                }
                                2i32 => {
                                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4(
                                        ffi::shaders_instance(),
                                        tmp_19.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"color"));
                                        }),
                                        tmp_20.create(|dst| {
                                            (view::Components::<4>([
                                                0.0f32, 0.0f32, 1.0f32, 1.0f32,
                                            ]))
                                            .store(dst);
                                        }),
                                    );
                                }
                                _ => {}
                            }
                        }
                        let cuts: u64 = if i == 0i32 {
                            view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES)).len()
                        } else {
                            0i32 as u64
                        };
                        // Preserve earlier channels in the upload, as in the original GL pass.
                        let base: u64 = view::elements::<4>(blood_points).len();
                        ffi::vector_resize(
                            blood_points,
                            base.wrapping_add(
                                ((view::elements::<28>(array_element::<24>(trace, i as isize))
                                    .len())
                                .wrapping_add(cuts))
                                .wrapping_mul(40i32 as u64),
                            ),
                        );
                        let strokes = view::elements::<28>(array_element::<24>(trace, i as isize));
                        let written = blood::lich_blood_lines(
                            &mesh(this, false),
                            strokes.first.cast(),
                            strokes.len() as usize,
                            view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES))
                                .first
                                .cast(),
                            cuts as usize,
                            ts,
                            variation,
                            view::elements::<4>(blood_points).get(base).cast(),
                        ) as u64;
                        ffi::vector_resize(blood_points, base.wrapping_add(written));
                        if i == 0i32 {
                            ffi::vector_clear(this.add(BLOOD_SURFACE_CUT_LINES));
                        }
                        if view::elements::<4>(blood_points).is_empty() {
                            break 'body_2;
                        }
                        static ONCE_BLOOD_POINT_VBO: OnceValue<64> =
                            OnceValue::new(Some(ffi::drop_vbo_ring_container));
                        let blood_point_vbo = ONCE_BLOOD_POINT_VBO.get(|dst| {
                            ffi::init_vbo_ring_container(
                                dst,
                                1024i32.wrapping_mul(1024i32) as u32,
                                (((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32))
                                    | (K_VBO_FRAME as i32)) as i8,
                            );
                        });
                        ffi::vbo_ring_container_fill(
                            blood_point_vbo,
                            4u64.wrapping_mul(view::elements::<4>(blood_points).len()) as u32,
                            view::elements::<4>(blood_points).get(0i32 as u64),
                        );
                        let _p294 = crate::graphics::frame_timers::gpu_zone(
                            c"Draw arrays in Update texture",
                        );
                        {
                            let buffers_storage = std::pin::pin!(Storage::<4>::new(None));
                            let buffers = buffers_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 4);
                                    *dst.add(0).cast::<u32>() =
                                        ffi::vbo_ring_container_id(blood_point_vbo);
                                };
                            });
                            let offsets_storage = std::pin::pin!(Storage::<8>::new(None));
                            let offsets = offsets_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 8);
                                    *dst.add(0).cast::<i64>() =
                                        ffi::vbo_ring_container_offset(blood_point_vbo) as i64;
                                };
                            });
                            let strides_storage = std::pin::pin!(Storage::<4>::new(None));
                            let strides = strides_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 4);
                                    *dst.add(0).cast::<i32>() =
                                        (2i32 as u64).wrapping_mul(4u64) as i32;
                                };
                            });
                            ffi::graphics_begin_vertex_layout(
                                ffi::graphics_instance(),
                                ffi::vert_coord_layout(),
                                *this.add(BLOOD_SURFACE_SIMPLE_2D_ID).cast::<i32>(),
                                1i32 as u32,
                                buffers,
                                offsets,
                                strides,
                                0i32 as u32,
                            );
                        }
                        ffi::graphics_draw_arrays(
                            ffi::graphics_instance(),
                            1i32 as u32,
                            0i32,
                            (view::elements::<4>(blood_points).len()).wrapping_div(2i32 as u64)
                                as u32,
                        );
                        ffi::graphics_end_vertex_layout(ffi::graphics_instance());
                        ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::blood_surface_end_drawing_to_blood_texture(this);
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
        if (passes & (2i32 as u32)) != 0u32 {
            let _p311 = crate::graphics::frame_timers::gpu_zone(c"Update dry");
            ffi::std_swap(
                this.add(BLOOD_SURFACE_BLOOD_TEX),
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            ffi::blood_surface_start_drawing_to_blood_texture(this);
            {
                let _p317 = crate::graphics::frame_timers::zone(c"Setup");
                ffi::graphics_set_blend(ffi::graphics_instance(), false);
                ffi::graphics_set_blend_func(ffi::graphics_instance(), 770i32, 771i32);
                ffi::shaders_set_program(
                    ffi::shaders_instance(),
                    *this
                        .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                        .cast::<i32>(),
                );
                {
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        ffi::shaders_instance(),
                        tmp_22.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"tex_width"));
                        }),
                        tmp_23.put(ffi::textures_get_width(
                            ffi::textures_instance(),
                            this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                        )),
                    );
                }
                {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        ffi::shaders_instance(),
                        tmp_24.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"tex_height"));
                        }),
                        tmp_25.put(ffi::textures_get_height(
                            ffi::textures_instance(),
                            this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                        )),
                    );
                }
                {
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_float(
                        ffi::shaders_instance(),
                        tmp_26.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"time"));
                        }),
                        ffi::global_game_timer().add(TIMER_GAME_TIME),
                    );
                }
                ffi::textures_bind_texture(
                    ffi::textures_instance(),
                    this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                );
                static ONCE_DATA: OnceValue<32> = OnceValue::new(None);
                let data = ONCE_DATA.get(|dst| {
                    {
                        zero_bytes(dst, 32);
                        *dst.add(0).cast::<f32>() = 0i32 as f32;
                        *dst.add(4).cast::<f32>() = 0i32 as f32;
                        *dst.add(8).cast::<f32>() = 1_f32;
                        *dst.add(12).cast::<f32>() = 0i32 as f32;
                        *dst.add(16).cast::<f32>() = 1_f32;
                        *dst.add(20).cast::<f32>() = 1_f32;
                        *dst.add(24).cast::<f32>() = 0i32 as f32;
                        *dst.add(28).cast::<f32>() = 1_f32;
                    };
                });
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
                static ONCE_SQUARE_VBO: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let square_vbo = ONCE_SQUARE_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static ONCE_INDEX_VBO: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                if !ffi::vbo_container_valid(square_vbo) {
                    ffi::vbo_container_fill(
                        square_vbo,
                        ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                        32u64 as u32,
                        data,
                    );
                    ffi::vbo_container_fill(
                        index_vbo,
                        ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                        24u64 as u32,
                        index,
                    );
                }
                let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
                let vbos = vbos_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<Ptr>() = square_vbo;
                    };
                });
                ffi::graphics_begin_vertex_layout_2(
                    ffi::graphics_instance(),
                    ffi::vert_coord_layout(),
                    *this
                        .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID)
                        .cast::<i32>(),
                    vbos,
                    ffi::vbo_container_id(index_vbo),
                );
            }
            {
                let _p338 = crate::graphics::frame_timers::zone(c"Draw");
                ffi::graphics_draw_elements(
                    ffi::graphics_instance(),
                    4i32 as u32,
                    6i32 as u32,
                    5125i32 as u32,
                    NULL,
                );
            }
            {
                let _p342 = crate::graphics::frame_timers::zone(c"End");
                ffi::graphics_end_vertex_layout(ffi::graphics_instance());
                ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
                ffi::blood_surface_end_drawing_to_blood_texture(this);
            }
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::CreateBloodDripNearestPointDirection
pub(crate) unsafe extern "C" fn blood_surface_create_blood_drip_nearest_point_direction(
    this: Ptr,
    bone_pos: Ptr,
    direction: Ptr,
    blood_amount: f32,
    can_drip: bool,
) {
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            != (K_FULL as i32)
        {
            return;
        }
        let tri = blood::lich_blood_nearest(
            &mesh(this, false),
            &*bone_pos.cast::<Vec3>(),
            &*direction.cast::<Vec3>(),
            false,
        );
        if tri >= 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::blood_surface_create_drip_in_tri(
                    this,
                    tri,
                    tmp_2.create(|dst| {
                        (view::Components::<3>::splat(1.0f32 / 3.0f32)).store(dst);
                    }),
                    blood_amount,
                    0.0f32,
                    can_drip,
                    BLOOD,
                );
            }
        }
    }
}

// BloodSurface::CreateDripInTri
pub(crate) unsafe extern "C" fn blood_surface_create_drip_in_tri(
    this: Ptr,
    tri: i32,
    bary_coords: Ptr,
    blood_amount: f32,
    delay: f32,
    can_drip: bool,
    type_value: u32,
) {
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            != (K_FULL as i32)
        {
            return;
        }
        if (tri as u64)
            >= (view::elements::<4>(
                (*this.add(BLOOD_SURFACE_MODEL).cast::<Ptr>()).add(MODEL_FACES),
            )
            .len())
            .wrapping_div(3i32 as u64)
        {
            return;
        }
        let new_walker_storage = std::pin::pin!(Storage::<40>::new(None));
        let new_walker = new_walker_storage.create(|dst| {
            ffi::init_surface_walker(dst);
        });
        *new_walker.add(SURFACE_WALKER_TRI).cast::<i32>() = tri;
        *new_walker.add(SURFACE_WALKER_LAST_TRI).cast::<i32>() = 1i32.wrapping_neg();
        view::Components::<3>::load(bary_coords).store(new_walker.add(SURFACE_WALKER_POS));
        *new_walker.add(SURFACE_WALKER_AMOUNT).cast::<f32>() = blood_amount;
        *new_walker.add(SURFACE_WALKER_CAN_DRIP).cast::<bool>() = can_drip;
        *new_walker.add(SURFACE_WALKER_DELAY).cast::<f32>() = delay;
        *new_walker.add(SURFACE_WALKER_TYPE).cast::<u32>() = type_value;
        ffi::list_push_back(this.add(BLOOD_SURFACE_SURFACE_WALKERS), new_walker);
    }
}

// BloodSurface::CreateBloodDripNearestPointTransformed
pub(crate) unsafe extern "C" fn blood_surface_create_blood_drip_nearest_point_transformed(
    this: Ptr,
    bone_pos: Ptr,
    blood_amount: f32,
    can_drip: bool,
) {
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            != (K_FULL as i32)
        {
            return;
        }
        let tri = blood::lich_blood_nearest(
            &mesh(this, true),
            &*bone_pos.cast::<Vec3>(),
            &Vec3::ZERO,
            true,
        );
        if tri >= 0i32 {
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                ffi::blood_surface_create_drip_in_tri(
                    this,
                    tri,
                    tmp_3.create(|dst| {
                        (view::Components::<3>::splat(1.0f32 / 3.0f32)).store(dst);
                    }),
                    blood_amount,
                    0.0f32,
                    can_drip,
                    BLOOD,
                );
            }
        }
    }
}

// BloodSurface::CleanBlood
pub(crate) unsafe extern "C" fn blood_surface_clean_blood(this: Ptr) {
    unsafe {
        if *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() {
            ffi::graphics_push_render_target(ffi::graphics_instance());
            let width: i32 = ffi::textures_get_width(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            let height: i32 = ffi::textures_get_height(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::graphics_bind_render_target(
                    ffi::graphics_instance(),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_2(dst, this.add(BLOOD_SURFACE_BLOOD_TEX));
                    }),
                );
            }
            ffi::graphics_start_texture_space_rendering_custom(
                ffi::graphics_instance(),
                0i32,
                0i32,
                width,
                height,
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    ffi::graphics_instance(),
                    tmp_2.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_set_color_mask(ffi::graphics_instance(), true, false, false, false);
            ffi::graphics_clear_color_only(ffi::graphics_instance());
            ffi::graphics_set_color_mask(ffi::graphics_instance(), true, true, true, true);
            ffi::list_clear(this.add(BLOOD_SURFACE_SURFACE_WALKERS));
            *this.add(BLOOD_SURFACE_DRY_STEPS).cast::<i32>() = 0i32;
            ffi::graphics_end_texture_space_rendering(ffi::graphics_instance());
            ffi::graphics_pop_render_target(ffi::graphics_instance());
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::SetFire
pub(crate) unsafe extern "C" fn blood_surface_set_fire(this: Ptr, fire: f32) {
    unsafe {
        if *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() {
            ffi::graphics_push_render_target(ffi::graphics_instance());
            let width: i32 = ffi::textures_get_width(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            let height: i32 = ffi::textures_get_height(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::graphics_bind_render_target(
                    ffi::graphics_instance(),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_2(dst, this.add(BLOOD_SURFACE_BLOOD_TEX));
                    }),
                );
            }
            ffi::graphics_start_texture_space_rendering_custom(
                ffi::graphics_instance(),
                0i32,
                0i32,
                width,
                height,
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    ffi::graphics_instance(),
                    tmp_2.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.0f32, fire, 0.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_set_color_mask(ffi::graphics_instance(), false, false, true, false);
            ffi::graphics_clear_color_only(ffi::graphics_instance());
            ffi::graphics_set_color_mask(ffi::graphics_instance(), true, true, true, true);
            ffi::graphics_end_texture_space_rendering(ffi::graphics_instance());
            ffi::graphics_pop_render_target(ffi::graphics_instance());
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::SetWet
pub(crate) unsafe extern "C" fn blood_surface_set_wet(this: Ptr, wet: f32) {
    unsafe {
        if *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() {
            ffi::graphics_push_render_target(ffi::graphics_instance());
            let width: i32 = ffi::textures_get_width(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            let height: i32 = ffi::textures_get_height(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_TEX),
            );
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::graphics_bind_render_target(
                    ffi::graphics_instance(),
                    tmp.create(|dst| {
                        ffi::init_texture_ref_2(dst, this.add(BLOOD_SURFACE_BLOOD_TEX));
                    }),
                );
            }
            ffi::graphics_start_texture_space_rendering_custom(
                ffi::graphics_instance(),
                0i32,
                0i32,
                width,
                height,
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    ffi::graphics_instance(),
                    tmp_2.create(|dst| {
                        (view::Components::<4>([0.0f32, wet, 0.0f32, 0.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_set_color_mask(ffi::graphics_instance(), false, true, false, false);
            ffi::graphics_clear_color_only(ffi::graphics_instance());
            ffi::graphics_set_color_mask(ffi::graphics_instance(), true, true, true, true);
            ffi::graphics_end_texture_space_rendering(ffi::graphics_instance());
            ffi::graphics_pop_render_target(ffi::graphics_instance());
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::AddBloodLine
pub(crate) unsafe extern "C" fn blood_surface_add_blood_line(this: Ptr, start: Ptr, end: Ptr) {
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            == (K_NONE as i32)
        {
            return;
        }
        ffi::vector_resize_2(
            this.add(BLOOD_SURFACE_CUT_LINES),
            (view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES)).len())
                .wrapping_add(1i32 as u64),
        );
        view::Components::<2>::load(start).store(
            (view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES)).back()).add(CUT_LINE_START),
        );
        view::Components::<2>::load(end).store(
            (view::elements::<16>(this.add(BLOOD_SURFACE_CUT_LINES)).back()).add(CUT_LINE_END),
        );
    }
}

// BloodSurface::AddDecalToTriangles
pub(crate) unsafe extern "C" fn blood_surface_add_decal_to_triangles(
    this: Ptr,
    hit_list: Ptr,
    mut pos: crate::view::Components<3>,
    mut dir: crate::view::Components<3>,
    size: f32,
    texture_ref: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let dir = (&raw mut dir).cast::<u8>();
    unsafe {
        if !(*this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>())
            || view::elements::<4>(hit_list).is_empty()
        {
            return;
        }
        let _p478 = crate::graphics::frame_timers::zone(c"BloodSurface::AddDecalToTriangles");
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_3(
                dst,
                (view::elements::<4>(hit_list).len()).wrapping_mul(12i32 as u64),
            );
        });
        let hits = view::elements::<4>(hit_list);
        let triangles = blood::lich_blood_decal(
            &mesh(this, true),
            hits.first.cast(),
            hits.len() as usize,
            &*pos.cast::<Vec3>(),
            &*dir.cast::<Vec3>(),
            size,
            variation,
            view::elements::<4>(data).first.cast(),
        ) as u64;
        ffi::vector_resize(data, triangles.wrapping_mul(12i32 as u64));
        if view::elements::<4>(data).is_empty() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        ffi::blood_surface_start_drawing_to_blood_texture(this);
        let proj_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj = {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            proj_storage.create(|dst| {
                ffi::reverse_z(
                    dst,
                    tmp_6.create(|dst| {
                        ffi::glm_ortho(
                            dst,
                            tmp_2.put(0.0f32),
                            tmp_3.put(1.0f32),
                            tmp_4.put(0.0f32),
                            tmp_5.put(1.0f32),
                        );
                    }),
                );
            })
        };
        ffi::shaders_set_program(
            shaders,
            *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>(),
        );
        ffi::graphics_set_blend_func(graphics, 770i32, 1i32);
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                proj,
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                tmp_9.create(|dst| {
                    (view::Components::<4>([1.0f32, 1.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture(
                textures,
                tmp_10.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(texture_ref));
                }),
            );
        }
        static ONCE_DATA_VBO: OnceValue<64> = OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let data_vbo = ONCE_DATA_VBO.get(|dst| {
            ffi::init_vbo_ring_container(
                dst,
                1024i32.wrapping_mul(1024i32) as u32,
                (((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) | (K_VBO_FRAME as i32)) as i8,
            );
        });
        ffi::vbo_ring_container_fill(
            data_vbo,
            4u64.wrapping_mul(view::elements::<4>(data).len()) as u32,
            view::elements::<4>(data).get(0i32 as u64),
        );
        // Overgrowth Online (GL 4.6 stage 2.4): the decal's triangles, interleaved
        // (decal coord 2, vertex 2)
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"vert_coord"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add(layout, c_text(c"tex_coord"), 0i32 as u32, 2i32);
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
                    *dst.add(0).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                    *dst.add(4).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_ID).cast::<i32>(),
                3i32 as u32,
                buffers,
                offsets,
                strides,
                0i32 as u32,
            );
        }
        ffi::graphics_draw_arrays(
            graphics,
            4i32 as u32,
            0i32,
            triangles.wrapping_mul(3i32 as u64) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::blood_surface_end_drawing_to_blood_texture(this);
        *this
            .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
            .cast::<bool>() = true;
        *this.add(BLOOD_SURFACE_DRY_STEPS).cast::<i32>() = 50i32;
    }
}

// BloodSurface::StartDrawingToBloodTexture
pub(crate) unsafe extern "C" fn blood_surface_start_drawing_to_blood_texture(this: Ptr) {
    unsafe {
        let _p532 =
            crate::graphics::frame_timers::zone(c"BloodSurface::StartDrawingToBloodTexture");
        let graphics: Ptr = ffi::graphics_instance();
        ffi::graphics_push_render_target(graphics);
        // (Overgrowth Online stage 5.0: after a ping-pong swap, the new blood_tex)
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::graphics_bind_render_target(
                graphics,
                tmp.create(|dst| {
                    ffi::init_texture_ref_2(dst, this.add(BLOOD_SURFACE_BLOOD_TEX));
                }),
            );
        }
        let width: i32 =
            ffi::textures_get_width(ffi::textures_instance(), this.add(BLOOD_SURFACE_BLOOD_TEX));
        let height: i32 =
            ffi::textures_get_height(ffi::textures_instance(), this.add(BLOOD_SURFACE_BLOOD_TEX));
        ffi::graphics_start_texture_space_rendering_custom(graphics, 0i32, 0i32, width, height);
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
    }
}

// BloodSurface::EndDrawingToBloodTexture
pub(crate) unsafe extern "C" fn blood_surface_end_drawing_to_blood_texture(_this: Ptr) {
    unsafe {
        ffi::graphics_end_texture_space_rendering(ffi::graphics_instance());
        ffi::graphics_pop_render_target(ffi::graphics_instance());
    }
}

// BloodSurface::Ignite
pub(crate) unsafe extern "C" fn blood_surface_ignite(this: Ptr) {
    unsafe {
        let _p566 = crate::graphics::frame_timers::gpu_zone(c"BloodSurface::Ignite");
        if *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() {
            ffi::std_swap(
                this.add(BLOOD_SURFACE_BLOOD_TEX),
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            ffi::blood_surface_start_drawing_to_blood_texture(this);
            ffi::graphics_set_blend(ffi::graphics_instance(), false);
            ffi::graphics_set_blend_func(ffi::graphics_instance(), 770i32, 771i32);
            ffi::shaders_set_program(
                ffi::shaders_instance(),
                *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_width"));
                    }),
                    tmp_2.put(ffi::textures_get_width(
                        ffi::textures_instance(),
                        this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_height"));
                    }),
                    tmp_4.put(ffi::textures_get_height(
                        ffi::textures_instance(),
                        this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    ffi::shaders_instance(),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time"));
                    }),
                    ffi::global_game_timer().add(TIMER_GAME_TIME),
                );
            }
            ffi::textures_bind_texture(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            static ONCE_DATA: OnceValue<32> = OnceValue::new(None);
            let data = ONCE_DATA.get(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<f32>() = 0i32 as f32;
                    *dst.add(4).cast::<f32>() = 0i32 as f32;
                    *dst.add(8).cast::<f32>() = 1_f32;
                    *dst.add(12).cast::<f32>() = 0i32 as f32;
                    *dst.add(16).cast::<f32>() = 1_f32;
                    *dst.add(20).cast::<f32>() = 1_f32;
                    *dst.add(24).cast::<f32>() = 0i32 as f32;
                    *dst.add(28).cast::<f32>() = 1_f32;
                };
            });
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
            static ONCE_SQUARE_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let square_vbo = ONCE_SQUARE_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            if !ffi::vbo_container_valid(square_vbo) {
                ffi::vbo_container_fill(
                    square_vbo,
                    ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                    32u64 as u32,
                    data,
                );
                ffi::vbo_container_fill(
                    index_vbo,
                    ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                    24u64 as u32,
                    index,
                );
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = square_vbo;
                };
            });
            ffi::graphics_begin_vertex_layout_2(
                ffi::graphics_instance(),
                ffi::vert_coord_layout(),
                *this.add(BLOOD_SURFACE_IGNITE_ID).cast::<i32>(),
                vbos,
                ffi::vbo_container_id(index_vbo),
            );
            ffi::graphics_draw_elements(
                ffi::graphics_instance(),
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(ffi::graphics_instance());
            ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
            ffi::blood_surface_end_drawing_to_blood_texture(this);
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::Extinguish
pub(crate) unsafe extern "C" fn blood_surface_extinguish(this: Ptr) {
    unsafe {
        let _p603 = crate::graphics::frame_timers::gpu_zone(c"BloodSurface::Extinguish");
        if *this.add(BLOOD_SURFACE_FRAMEBUFFER_CREATED).cast::<bool>() {
            ffi::std_swap(
                this.add(BLOOD_SURFACE_BLOOD_TEX),
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            ffi::blood_surface_start_drawing_to_blood_texture(this);
            ffi::graphics_set_blend(ffi::graphics_instance(), false);
            ffi::graphics_set_blend_func(ffi::graphics_instance(), 770i32, 771i32);
            ffi::shaders_set_program(
                ffi::shaders_instance(),
                *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_width"));
                    }),
                    tmp_2.put(ffi::textures_get_width(
                        ffi::textures_instance(),
                        this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_height"));
                    }),
                    tmp_4.put(ffi::textures_get_height(
                        ffi::textures_instance(),
                        this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    ffi::shaders_instance(),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time"));
                    }),
                    ffi::global_game_timer().add(TIMER_GAME_TIME),
                );
            }
            ffi::textures_bind_texture(
                ffi::textures_instance(),
                this.add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            static ONCE_DATA: OnceValue<32> = OnceValue::new(None);
            let data = ONCE_DATA.get(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<f32>() = 0i32 as f32;
                    *dst.add(4).cast::<f32>() = 0i32 as f32;
                    *dst.add(8).cast::<f32>() = 1_f32;
                    *dst.add(12).cast::<f32>() = 0i32 as f32;
                    *dst.add(16).cast::<f32>() = 1_f32;
                    *dst.add(20).cast::<f32>() = 1_f32;
                    *dst.add(24).cast::<f32>() = 0i32 as f32;
                    *dst.add(28).cast::<f32>() = 1_f32;
                };
            });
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
            static ONCE_SQUARE_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let square_vbo = ONCE_SQUARE_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            if !ffi::vbo_container_valid(square_vbo) {
                ffi::vbo_container_fill(
                    square_vbo,
                    ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                    32u64 as u32,
                    data,
                );
                ffi::vbo_container_fill(
                    index_vbo,
                    ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                    24u64 as u32,
                    index,
                );
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = square_vbo;
                };
            });
            ffi::graphics_begin_vertex_layout_2(
                ffi::graphics_instance(),
                ffi::vert_coord_layout(),
                *this.add(BLOOD_SURFACE_EXTINGUISH_ID).cast::<i32>(),
                vbos,
                ffi::vbo_container_id(index_vbo),
            );
            ffi::graphics_draw_elements(
                ffi::graphics_instance(),
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(ffi::graphics_instance());
            ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
            ffi::blood_surface_end_drawing_to_blood_texture(this);
            *this
                .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                .cast::<bool>() = true;
        }
    }
}

// BloodSurface::GetShaderNames
pub(crate) unsafe extern "C" fn blood_surface_get_shader_names(this: Ptr, shaders: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(BLOOD_SURFACE_SIMPLE_2D).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this.add(BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE).cast::<Ptr>(),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY)
                            .cast::<Ptr>(),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE)
                            .cast::<Ptr>(),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shaders,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this
                            .add(BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH)
                            .cast::<Ptr>(),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
    }
}

mod vertices {
    crate::class::root_class!("N12BloodSurface23TransformedVertexGetterE"; lichenthrope_storage::abstract_method);
}
