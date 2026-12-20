//! Objects/terrainobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: terrainobject.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The terrain object is an entity representing some terrain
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
#[path = "bindings/terrainobject.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_TANGENTS: usize = 448;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_TEX_COORDS2: usize = 508;
const MODEL_VBO_FACES: usize = 548;
const MODEL_FACES: usize = 200;
const TERRAIN_OBJECT_BULLET_OBJECT: usize = 656;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const TERRAIN_OBJECT_TERRAIN: usize = 664;
const SCENE_GRAPH_SKY: usize = 48;
const SKY_LIVE_UPDATED: usize = 3004;
const TERRAIN_BAKED_TEXTURE_REF: usize = 256;
const TERRAIN_DETAIL_OBJECT_SURFACES: usize = 136;
const GRAPHICS_QUEUED_SCREENSHOT: usize = 248;
const GRAPHICS_SCREENSHOT_MODE: usize = 292;
const TERRAIN_OBJECT_TERRAIN_INFO: usize = 1296;
const TERRAIN_INFO_MINIMAL: usize = 0;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const TERRAIN_OBJECT_PREVIEW_MODE: usize = 648;
const TERRAIN_OBJECT_GL_STATE: usize = 1216;
const TERRAIN_TERRAIN_PATCHES: usize = 88;
const TERRAIN_EDGE_TERRAIN_PATCHES: usize = 112;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const TERRAIN_LEVEL_NAME: usize = 480;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const TERRAIN_OBJECT_SHADER_EXTRA: usize = 1264;
const TERRAIN_INFO_SHADER_EXTRA: usize = 136;
const TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE: usize = 1260;
const TERRAIN_INFO_COLORMAP: usize = 40;
const TERRAIN_WEIGHT_PERTURB_REF: usize = 240;
const TERRAIN_INFO_DETAIL_MAP_INFO: usize = 168;
const TERRAIN_INFO_WEIGHTMAP: usize = 72;
const TERRAIN_INFO_HEIGHTMAP: usize = 8;
const TERRAIN_INFO_MODEL_OVERRIDE: usize = 104;
const TERRAIN_INFO_DETAIL_OBJECT_INFO: usize = 192;
const OBJECT_COLLIDABLE: usize = 224;
const OBJECT_TRANSPARENT: usize = 226;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_BLEND: usize = 2;
const TERRAIN_OBJECT_EDGE_GL_STATE: usize = 1236;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const BULLET_OBJECT_BODY: usize = 152;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const TERRAIN_DETAIL_TEXTURE_WEIGHTS: usize = 336;
const TERRAIN_COLOR_TEXTURE_REF: usize = 224;
const TERRAIN_NORMAL_MAP_REF: usize = 208;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const TERRAIN_DETAIL_TEXTURE_REF: usize = 280;
const TERRAIN_DETAIL_NORMAL_TEXTURE_REF: usize = 284;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const TERRAIN_DETAIL_TEXTURE_COLOR_SRGB: usize = 312;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const LIGHTING_CHANGED: u32 = 0u32;
const K_TRANSPARENT_GAMEPLAY: u32 = 1u32;
const TERRAIN: u32 = 0u32;
const FATAL: u32 = 32u32;
const K_DRAW_ALL_SHADOW_CASCADES: u32 = 2u32;
const K_TESSELATION: u32 = 2u32;
const K_NONE: u32 = 0u32;
const K_DRAW_DEPTH_ONLY: u32 = 1u32;
const K_PRELOAD_TYPE_ALL: u32 = 127u32;
const BW_NO_FLAGS: u32 = 0u32;
const CF_CUSTOM_MATERIAL_CALLBACK: u32 = 8u32;

// DrawPatchModel
pub(crate) unsafe extern "C" fn draw_patch_model(
    model: Ptr,
    graphics: Ptr,
    _shaders: Ptr,
    shader: i32,
    use_tesselation: bool,
) {
    unsafe {
        let _p66 = crate::graphics::frame_timers::gpu_zone(c"DrawPatchModel");
        if !(*model.add(MODEL_VBO_LOADED).cast::<bool>()) {
            let _p68 = crate::graphics::frame_timers::zone(c"createVBO");
            ffi::model_create_vbo(model);
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the terrain layout
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vertex_attrib"), 0i32 as u32, 3i32);
            ffi::vertex_layout_add(layout, c_text(c"tangent_attrib"), 1i32 as u32, 3i32);
            ffi::vertex_layout_add(layout, c_text(c"tex_coord_attrib"), 2i32 as u32, 2i32);
            ffi::vertex_layout_add(layout, c_text(c"detail_tex_coord"), 3i32 as u32, 2i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<32>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = model.add(MODEL_VBO_VERTICES);
                *dst.add(8).cast::<Ptr>() = model.add(MODEL_VBO_TANGENTS);
                *dst.add(16).cast::<Ptr>() = model.add(MODEL_VBO_TEX_COORDS);
                *dst.add(24).cast::<Ptr>() = model.add(MODEL_VBO_TEX_COORDS2);
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            shader,
            vbos,
            ffi::vbo_container_id(model.add(MODEL_VBO_FACES)),
        );
        ffi::graphics_draw_elements(
            graphics,
            (if use_tesselation { 14i32 } else { 4i32 }) as u32,
            view::elements::<4>(model.add(MODEL_FACES)).len() as u32,
            5125i32 as u32,
            NULL,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
    }
}

// TerrainObject::lineCheck

// Check for collision with a line
pub(crate) unsafe extern "C" fn terrain_object_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        if !(*this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            let hit: bool = ffi::bullet_world_check_ray_collision_obj(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                start,
                end,
                *this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                point,
                normal,
            ) != 1i32.wrapping_neg();
            if hit {
                return 0i32;
            } else {
                return 1i32.wrapping_neg();
            }
        }
        1i32.wrapping_neg()
    }
}

// TerrainObject::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn terrain_object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        {
            match type_value as i32 {
                key if key == (LIGHTING_CHANGED as i32) => {
                    let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::terrain_bake_terrain_texture(
                        this.add(TERRAIN_OBJECT_TERRAIN),
                        tmp.create(|dst| {
                            ffi::sky_get_specular_cube_map_texture(
                                dst,
                                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                            );
                        }),
                    );
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// TerrainObject::PreDrawFrame
pub(crate) unsafe extern "C" fn terrain_object_pre_draw_frame(this: Ptr, _curr_game_time: f32) {
    unsafe {
        ffi::terrain_gl_init(
            this.add(TERRAIN_OBJECT_TERRAIN),
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>(),
        );
        if *((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>())
            .add(SKY_LIVE_UPDATED))
        .cast::<bool>()
        {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::terrain_bake_terrain_texture(
                    this.add(TERRAIN_OBJECT_TERRAIN),
                    tmp.create(|dst| {
                        ffi::sky_get_specular_cube_map_texture(
                            dst,
                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                        );
                    }),
                );
            }
            ffi::sky_bake_second_pass(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>(),
                this.add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_BAKED_TEXTURE_REF),
            );
            *((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                .cast::<Ptr>())
            .add(SKY_LIVE_UPDATED))
            .cast::<bool>() = false;
        }
    }
}

// TerrainObject::PreDrawCamera
pub(crate) unsafe extern "C" fn terrain_object_pre_draw_camera(this: Ptr, _curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_terrain_object_pre_draw_camera().cast::<bool>() {
            return;
        }
        static ONCE_IDENTITY: OnceValue<64> = OnceValue::new(None);
        let identity = ONCE_IDENTITY.get(|dst| {
            ffi::init_mat4(dst);
        });
        {
            let range1: Ptr = this
                .add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_DETAIL_OBJECT_SURFACES);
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
                    let detail_object_surface: Ptr = ffi::list_iterator_star(begin1);
                    {
                        ffi::detail_object_surface_pre_draw_camera(
                            *detail_object_surface.cast::<Ptr>(),
                            identity,
                        );
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}

// TerrainObject::Draw

// Draw terrain
pub(crate) unsafe extern "C" fn terrain_object_draw(this: Ptr) {
    unsafe {
        if (*ffi::graphics_instance()
            .add(GRAPHICS_QUEUED_SCREENSHOT)
            .cast::<i32>()
            != 0i32)
            && ((*ffi::graphics_instance()
                .add(GRAPHICS_SCREENSHOT_MODE)
                .cast::<u32>() as i32)
                == (K_TRANSPARENT_GAMEPLAY as i32))
        {
            return;
        }
        ffi::terrain_object_draw_terrain(this);
        if !(*this
            .add(TERRAIN_OBJECT_TERRAIN_INFO)
            .add(TERRAIN_INFO_MINIMAL)
            .cast::<bool>())
        {
            static ONCE_IDENTITY: OnceValue<64> = OnceValue::new(None);
            let identity = ONCE_IDENTITY.get(|dst| {
                ffi::init_mat4(dst);
            });
            {
                let range2: Ptr = this
                    .add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_DETAIL_OBJECT_SURFACES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::list_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::list_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let detail_object_surface: Ptr = ffi::list_iterator_star(begin2);
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_2 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::detail_object_surface_draw(
                                    *detail_object_surface.cast::<Ptr>(),
                                    identity,
                                    TERRAIN,
                                    tmp.create(|dst| {
                                        (view::Components::<3>::splat(1.0f32)).store(dst);
                                    }),
                                    tmp_2.create(|dst| {
                                        ffi::sky_get_specular_cube_map_texture(
                                            dst,
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_SKY))
                                            .cast::<Ptr>(),
                                        );
                                    }),
                                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                );
                            }
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
        }
    }
}

// CheckBoxAgainstPlanes
pub(crate) unsafe extern "C" fn check_box_against_planes(
    start: Ptr,
    end: Ptr,
    cull_planes: Ptr,
    num_cull_planes: i32,
) -> bool {
    unsafe {
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let mut p: i32 = 0i32;
            while p < num_cull_planes {
                {
                    let mut in_count: i32 = 8i32;
                    {
                        let mut i: i32 = 0i32;
                        while i < 8i32 {
                            {
                                if i < 4i32 {
                                    *(point.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(start
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                } else {
                                    *(point.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(end
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                }
                                if i.wrapping_rem(4i32) < 2i32 {
                                    *(point.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(start
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                } else {
                                    *(point.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(end
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                }
                                if i.wrapping_rem(2i32) == 0i32 {
                                    *(point.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(start
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                } else {
                                    *(point.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = *(end
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>();
                                }
                                // test this point against the planes
                                if ((((*((array_element::<16>(cull_planes, p as isize))
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    * *(point.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>())
                                    + (*((array_element::<16>(cull_planes, p as isize))
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        * *(point
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()))
                                    + (*((array_element::<16>(cull_planes, p as isize))
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        * *(point
                                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()))
                                    + *((array_element::<16>(cull_planes, p as isize))
                                        .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>())
                                    < (0i32 as f32)
                                {
                                    in_count = in_count.wrapping_sub(1i32);
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                    // were all the points outside of plane p?
                    if in_count == 0i32 {
                        return false;
                    }
                }
                p = p.wrapping_add(1i32);
            }
        }
        true
    }
}

// TerrainObject::DrawDepthMap
pub(crate) unsafe extern "C" fn terrain_object_draw_depth_map(
    this: Ptr,
    proj_view_matrix: Ptr,
    cull_planes: Ptr,
    num_cull_planes: i32,
    draw_type: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_terrain_object_draw_depth_map().cast::<bool>() {
            return;
        }
        if *this
            .add(TERRAIN_OBJECT_TERRAIN_INFO)
            .add(TERRAIN_INFO_MINIMAL)
            .cast::<bool>()
            || *this.add(TERRAIN_OBJECT_PREVIEW_MODE).cast::<bool>()
        {
            return;
        }
        let _p201 = crate::graphics::frame_timers::gpu_zone(c"TerrainObject::DrawDepthMap");
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        ffi::graphics_set_gl_state(graphics, this.add(TERRAIN_OBJECT_GL_STATE));
        let t_storage = std::pin::pin!(Storage::<64>::new(None));
        let t = t_storage.create(|dst| {
            ffi::init_mat4_2(dst, ffi::object_get_transform(this));
        });
        let test_storage = std::pin::pin!(Storage::<16>::new(None));
        let test = test_storage.create(|dst| {
            (view::Components::<4>([
                (1.0f64 as f32),
                (1.0f64 as f32),
                (1.0f64 as f32),
                (1.0f64 as f32),
            ]))
            .store(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            !(ffi::equal(
                tmp_2.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp.create(|dst| {
                            ffi::mat4_star(t, test).store(dst);
                        }),
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp_3.create(|dst| {
                            copy_bytes(test, dst, 16);
                        }),
                    );
                }),
            ))
        } {
            {
                crate::logging::Line::new(FATAL, b"__", b"terrainobject.cpp", 209)
                    .bytes(b"Failed assert \x22t * test == test\x22")
                    .newline();
            }
        }
        let use_tesselation: bool = false;
        let k_shader_str_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let shader_str_storage = std::pin::pin!(Storage::<16>::new(None));
        let shader_str = shader_str_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = buf;
                *dst.add(8).cast::<Ptr>() = buf.wrapping_add(1024);
            };
        });
        ffi::format_string(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"envobject #TERRAIN #DEPTH_ONLY"),
        );
        if (draw_type as i32) == (K_DRAW_ALL_SHADOW_CASCADES as i32) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #SHADOW_CASCADE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if use_tesselation {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #FRACTAL_DISPLACE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        let shader: i32 = {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
                if use_tesselation {
                    K_TESSELATION
                } else {
                    K_NONE
                },
            )
        };
        ffi::shaders_set_program(shaders, shader);
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                tmp_9.put(ffi::timer_get_render_time(ffi::global_game_timer())),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_pos"));
                }),
                tmp_11.create(|dst| {
                    ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                }),
            );
        }
        let translation_storage = std::pin::pin!(Storage::<12>::new(None));
        let translation = translation_storage.create(|dst| {
            copy_bytes(ffi::object_get_translation(this), dst, 12);
        });
        // Overgrowth Online (GL 4.6 stage 2.4): positions only
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vertex_attrib"), 0i32 as u32, 3i32);
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_13.create(|dst| {
                {
                    let items = tmp_12.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<Ptr>() = this
                                .add(TERRAIN_OBJECT_TERRAIN)
                                .add(TERRAIN_TERRAIN_PATCHES);
                            *dst.add(8).cast::<Ptr>() = this
                                .add(TERRAIN_OBJECT_TERRAIN)
                                .add(TERRAIN_EDGE_TERRAIN_PATCHES);
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin1: Ptr = ffi::initializer_list_begin(range1);
            let end1: Ptr = ffi::initializer_list_end(range1);
            while begin1 != end1 {
                {
                    let patches: Ptr = *begin1.cast::<Ptr>();
                    {
                        {
                            let range2: Ptr = patches;
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                ffi::list_begin_2(dst, range2);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                ffi::list_end_2(dst, range2);
                            });
                            while ffi::std_different_2(begin2, end2) {
                                {
                                    let patch: Ptr = ffi::list_iterator_star_2(begin2);
                                    {
                                        let adjusted_min_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let adjusted_min = adjusted_min_storage.create(|dst| {
                                            view::Components::<3>::load(
                                                patch.add(MODEL_MIN_COORDS),
                                            )
                                            .add(view::Components::<3>::load(translation))
                                            .store(dst);
                                        });
                                        let adjusted_max_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let adjusted_max = adjusted_max_storage.create(|dst| {
                                            view::Components::<3>::load(
                                                patch.add(MODEL_MAX_COORDS),
                                            )
                                            .add(view::Components::<3>::load(translation))
                                            .store(dst);
                                        });
                                        if ffi::check_box_against_planes(
                                            adjusted_min,
                                            adjusted_max,
                                            cull_planes,
                                            num_cull_planes,
                                        ) {
                                            if !(*patch.add(MODEL_VBO_LOADED).cast::<bool>()) {
                                                ffi::graphics_end_vertex_layout(graphics);
                                                ffi::model_create_vbo(patch);
                                            }
                                            let vbos_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let vbos = vbos_storage.create(|dst| {
                                                {
                                                    zero_bytes(dst, 8);
                                                    *dst.add(0).cast::<Ptr>() =
                                                        patch.add(MODEL_VBO_VERTICES);
                                                };
                                            });
                                            ffi::graphics_begin_vertex_layout(
                                                graphics,
                                                layout,
                                                shader,
                                                vbos,
                                                ffi::vbo_container_id(patch.add(MODEL_VBO_FACES)),
                                            );
                                            ffi::graphics_draw_elements(
                                                graphics,
                                                (if use_tesselation { 14i32 } else { 4i32 }) as u32,
                                                view::elements::<4>(patch.add(MODEL_FACES)).len()
                                                    as u32,
                                                5125i32 as u32,
                                                NULL,
                                            );
                                        }
                                    }
                                }
                                ffi::list_iterator_next_2(begin2);
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        // Overgrowth Online (RT): its grass in the depth prepass too, where it's ray traced (the
        // rays then start from the blades, not the ground under them)
        if ((draw_type as i32) == (K_DRAW_DEPTH_ONLY as i32)) && ffi::raytrace_grass_in_prepass() {
            static ONCE_IDENTITY: OnceValue<64> = OnceValue::new(None);
            let identity = ONCE_IDENTITY.get(|dst| {
                ffi::init_mat4(dst);
            });
            {
                let range2_2: Ptr = this
                    .add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_DETAIL_OBJECT_SURFACES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::list_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::list_end(dst, range2_2);
                });
                while ffi::std_different(begin2_2, end2_2) {
                    {
                        let detail_object_surface: Ptr = ffi::list_iterator_star(begin2_2);
                        {
                            {
                                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_15 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::detail_object_surface_draw_2(
                                    *detail_object_surface.cast::<Ptr>(),
                                    identity,
                                    TERRAIN,
                                    crate::view::Components::<3>::load(tmp_14.create(|dst| {
                                        (view::Components::<3>::splat(1.0f32)).store(dst);
                                    })),
                                    tmp_15.create(|dst| {
                                        ffi::sky_get_specular_cube_map_texture(
                                            dst,
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_SKY))
                                            .cast::<Ptr>(),
                                        );
                                    }),
                                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                    true,
                                );
                            }
                        }
                    }
                    ffi::list_iterator_next(begin2_2);
                }
            }
        }
    }
}

// TerrainObject::Initialize
pub(crate) unsafe extern "C" fn terrain_object_initialize(this: Ptr) -> bool {
    unsafe {
        ffi::basic_string_assign(
            this.add(TERRAIN_OBJECT_TERRAIN).add(TERRAIN_LEVEL_NAME),
            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL_NAME),
        );
        let _p268 = crate::graphics::frame_timers::zone(c"CalcDetailTextures");
        ffi::terrain_calc_detail_textures(this.add(TERRAIN_OBJECT_TERRAIN));
        true
    }
}

// TerrainObject::GetShaderNames
pub(crate) unsafe extern "C" fn terrain_object_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        let k_shader_str_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let shader_str_storage = std::pin::pin!(Storage::<16>::new(None));
        let shader_str = shader_str_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = buf;
                *dst.add(8).cast::<Ptr>() = buf.wrapping_add(1024);
            };
        });
        ffi::format_string_3(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"envobject #TERRAIN #DETAILMAP4 %s"),
            view::characters(this.add(TERRAIN_OBJECT_SHADER_EXTRA)).first,
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = K_PRELOAD_TYPE_ALL as i32;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"envobject #TERRAIN #DEPTH_ONLY"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"envobject #TERRAIN #DEPTH_ONLY #SHADOW_CASCADE"),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        ffi::terrain_get_shader_names(this.add(TERRAIN_OBJECT_TERRAIN), preload_shaders);
    }
}

// TerrainObject::TerrainObject
pub(crate) unsafe extern "C" fn initialize_terrain_object_terrain_object(
    this: Ptr,
    terrain_info: Ptr,
) {
    unsafe {
        *this.add(TERRAIN_OBJECT_PREVIEW_MODE).cast::<bool>() = false;
        *this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>() = NULL;
        ffi::basic_string_assign(
            this.add(TERRAIN_OBJECT_SHADER_EXTRA),
            terrain_info.add(TERRAIN_INFO_SHADER_EXTRA),
        );
        ffi::terrain_info_assign(this.add(TERRAIN_OBJECT_TERRAIN_INFO), terrain_info);
        *this
            .add(TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE)
            .cast::<bool>() = false;
        ffi::terrain_set_color_texture(
            this.add(TERRAIN_OBJECT_TERRAIN),
            view::characters(
                this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                    .add(TERRAIN_INFO_COLORMAP),
            )
            .first,
        );
        ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_WEIGHT_PERTURB_REF),
                tmp_2.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/weight_perturb.tga"),
                            );
                        }),
                    );
                }),
            );
        }
        ffi::terrain_set_detail_textures(
            this.add(TERRAIN_OBJECT_TERRAIN),
            this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                .add(TERRAIN_INFO_DETAIL_MAP_INFO),
        );
        ffi::terrain_set_weight_texture(
            this.add(TERRAIN_OBJECT_TERRAIN),
            view::characters(
                this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                    .add(TERRAIN_INFO_WEIGHTMAP),
            )
            .first,
        );
        if *terrain_info.add(TERRAIN_INFO_MINIMAL).cast::<bool>() {
            ffi::terrain_load_minimal(
                this.add(TERRAIN_OBJECT_TERRAIN),
                view::characters(
                    this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                        .add(TERRAIN_INFO_HEIGHTMAP),
                )
                .first,
                this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                    .add(TERRAIN_INFO_MODEL_OVERRIDE),
            );
        } else {
            ffi::terrain_load(
                this.add(TERRAIN_OBJECT_TERRAIN),
                view::characters(
                    this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                        .add(TERRAIN_INFO_HEIGHTMAP),
                )
                .first,
                this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                    .add(TERRAIN_INFO_MODEL_OVERRIDE),
            );
        }
        ffi::terrain_set_detail_object_layers(
            this.add(TERRAIN_OBJECT_TERRAIN),
            this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                .add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
        );
        *this.add(OBJECT_COLLIDABLE).cast::<bool>() = true;
        *this.add(OBJECT_TRANSPARENT).cast::<bool>() = false;
        *this
            .add(TERRAIN_OBJECT_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = false;
        *this
            .add(TERRAIN_OBJECT_EDGE_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_EDGE_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_EDGE_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = true;
        *this
            .add(TERRAIN_OBJECT_EDGE_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = true;
        *this.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() = 0i32;
        *this.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
        *this.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
    }
}

// TerrainObject::~TerrainObject
pub(crate) unsafe extern "C" fn destroy_terrain_object_terrain_object(this: Ptr) {
    unsafe {
        if *this
            .add(TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE)
            .cast::<bool>()
        {
            ffi::bullet_world_remove_static_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                this.add(TERRAIN_OBJECT_BULLET_OBJECT),
            );
        }
    }
}

// TerrainObject::PreparePhysicsMesh
pub(crate) unsafe extern "C" fn terrain_object_prepare_physics_mesh(this: Ptr) {
    unsafe {
        static mut k_cache_physics_shape: bool = false;
        if !(*this
            .add(TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE)
            .cast::<bool>())
        {
            let cached_shape: Ptr = NULL;
            let _cache_path: Ptr = c_text(c"terrain_serialize.bullet");
            if k_cache_physics_shape {}
            if !cached_shape.is_null() {
                let _p339 =
                    crate::graphics::frame_timers::zone(c"Adding cached shape to physics scene");
                let shape_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
                let shape = shape_storage.create(|dst| {
                    ffi::init_shared_ptr(dst);
                });
                ffi::shared_ptr_reset(shape, cached_shape);
                let obj: Ptr = {
                    let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
                    ffi::bullet_world_create_rigid_body(
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                        tmp.create(|dst| {
                            ffi::init_shared_ptr_2(dst, shape);
                        }),
                        0.0f32,
                        BW_NO_FLAGS as u8,
                    )
                };
                ffi::bt_collision_object_set_collision_flags(
                    *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                    ffi::bt_collision_object_get_collision_flags(
                        *obj.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                    ) | (CF_CUSTOM_MATERIAL_CALLBACK as i32),
                );
                *this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>() = obj;
            } else {
                let _p346 = crate::graphics::frame_timers::zone(c"Creating new static mesh");
                *this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                    ffi::bullet_world_create_static_mesh(
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                        ffi::terrain_get_model(this.add(TERRAIN_OBJECT_TERRAIN)),
                        1i32.wrapping_neg(),
                        BW_NO_FLAGS as u8,
                    );
                if k_cache_physics_shape {}
            }
            *((*this.add(TERRAIN_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_OWNER_OBJECT))
            .cast::<Ptr>() = this;
            *this
                .add(TERRAIN_OBJECT_ADDED_TO_PHYSICS_SCENE)
                .cast::<bool>() = true;
        }
    }
}

// TerrainObject::GetModel
pub(crate) unsafe extern "C" fn terrain_object_get_model(this: Ptr) -> Ptr {
    unsafe { ffi::terrain_get_model(this.add(TERRAIN_OBJECT_TERRAIN)) }
}

// TerrainObject::HandleMaterialEvent
pub(crate) unsafe extern "C" fn terrain_object_handle_material_event(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    tri: Ptr,
) {
    unsafe {
        ffi::terrain_handle_material_event(
            this.add(TERRAIN_OBJECT_TERRAIN),
            the_event,
            event_pos,
            tri,
        );
    }
}

// TerrainObject::GetMaterialEvent
pub(crate) unsafe extern "C" fn terrain_object_get_material_event(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    tri: Ptr,
) -> Ptr {
    unsafe {
        let material_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let material_ref = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            material_ref_storage.create(|dst| {
                ffi::terrain_get_material_at_point(
                    dst,
                    this.add(TERRAIN_OBJECT_TERRAIN),
                    tmp.create(|dst| {
                        copy_bytes(event_pos, dst, 12);
                    }),
                    tri,
                );
            })
        };
        ffi::material_get_event(ffi::asset_ref_get(material_ref), the_event)
    }
}

// TerrainObject::GetMaterialEvent
pub(crate) unsafe extern "C" fn terrain_object_get_material_event_2(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    mod_value: Ptr,
    tri: Ptr,
) -> Ptr {
    unsafe {
        let material_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let material_ref = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            material_ref_storage.create(|dst| {
                ffi::terrain_get_material_at_point(
                    dst,
                    this.add(TERRAIN_OBJECT_TERRAIN),
                    tmp.create(|dst| {
                        copy_bytes(event_pos, dst, 12);
                    }),
                    tri,
                );
            })
        };
        ffi::material_get_event_2(ffi::asset_ref_get(material_ref), the_event, mod_value)
    }
}

// TerrainObject::GetMaterialDecal
pub(crate) unsafe extern "C" fn terrain_object_get_material_decal(
    this: Ptr,
    type_value: Ptr,
    pos: Ptr,
    tri: Ptr,
) -> Ptr {
    unsafe {
        let material_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let material_ref = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            material_ref_storage.create(|dst| {
                ffi::terrain_get_material_at_point(
                    dst,
                    this.add(TERRAIN_OBJECT_TERRAIN),
                    tmp.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    tri,
                );
            })
        };
        ffi::material_get_decal(ffi::asset_ref_get(material_ref), type_value)
    }
}

// TerrainObject::GetMaterialParticle
pub(crate) unsafe extern "C" fn terrain_object_get_material_particle(
    this: Ptr,
    type_value: Ptr,
    pos: Ptr,
    tri: Ptr,
) -> Ptr {
    unsafe {
        let material_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let material_ref = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            material_ref_storage.create(|dst| {
                ffi::terrain_get_material_at_point(
                    dst,
                    this.add(TERRAIN_OBJECT_TERRAIN),
                    tmp.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    tri,
                );
            })
        };
        ffi::material_get_particle(ffi::asset_ref_get(material_ref), type_value)
    }
}

// TerrainObject::GetDisplayName
pub(crate) unsafe extern "C" fn terrain_object_get_display_name(
    this: Ptr,
    buf: Ptr,
    buf_size: i32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string_4(
                buf,
                buf_size,
                c_text(c"%d: Terrain: %s"),
                ffi::object_get_id(this),
                view::characters(
                    this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                        .add(TERRAIN_INFO_HEIGHTMAP),
                )
                .first,
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_5(
                    buf,
                    buf_size,
                    c_text(c"%s: Terrain: %s"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    view::characters(
                        this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                            .add(TERRAIN_INFO_HEIGHTMAP),
                    )
                    .first,
                );
            }
        }
    }
}

// TerrainObject::GetColorAtPoint
pub(crate) unsafe extern "C" fn terrain_object_get_color_at_point(
    this: Ptr,
    pos: Ptr,
    tri: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::terrain_sample_color_map_at_point(
                this.add(TERRAIN_OBJECT_TERRAIN),
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                tri,
            )
        }
    }
}

// TerrainObject::GetMaterial
pub(crate) unsafe extern "C" fn terrain_object_get_material(
    output: Ptr,
    this: Ptr,
    pos: Ptr,
    tri: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::terrain_get_material_at_point(
                output,
                this.add(TERRAIN_OBJECT_TERRAIN),
                tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                }),
                tri,
            );
            output
        }
    }
}

// TerrainObject::DrawTerrain
pub(crate) unsafe extern "C" fn terrain_object_draw_terrain(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_terrain_object_draw_terrain().cast::<bool>() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        ffi::graphics_set_gl_state(graphics, this.add(TERRAIN_OBJECT_GL_STATE));
        ffi::graphics_set_alpha_to_coverage(graphics, false);
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let projection_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let projection_view_mat = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            projection_view_mat_storage.create(|dst| {
                ffi::mat4_star_2(
                    dst,
                    tmp.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, cam);
                    }),
                    tmp_2.create(|dst| {
                        ffi::camera_get_view_matrix(dst, cam);
                    }),
                );
            })
        };
        let k_shader_str_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let shader_str_storage = std::pin::pin!(Storage::<16>::new(None));
        let shader_str = shader_str_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = buf;
                *dst.add(8).cast::<Ptr>() = buf.wrapping_add(1024);
            };
        });
        // Tessellation is ignored when preloading shaders because the use-case is unclear.
        // Where is it set? Is it per-object? Is it set once?
        let use_tesselation: bool = false;
        ffi::format_string_6(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"envobject #TERRAIN #DETAILMAP4 %s %s"),
            view::characters(this.add(TERRAIN_OBJECT_SHADER_EXTRA)).first,
            *ffi::global_global_shader_suffix().cast::<Ptr>(),
        );
        if *this.add(TERRAIN_OBJECT_PREVIEW_MODE).cast::<bool>() {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #HALFTONE_STIPPLE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if use_tesselation {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #FRACTAL_DISPLACE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        let shader: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
                if use_tesselation {
                    K_TESSELATION
                } else {
                    K_NONE
                },
            )
        };
        ffi::shaders_set_program(shaders, shader);
        let temp_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let temp_2 = temp_2_storage.create(|dst| {
            (view::Components::<4>([0.0f32, 1.0f32, 2.0f32, 3.0f32])).store(dst);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"detail_color_indices"));
                }),
                temp_2,
            );
        }
        ffi::textures_bind_texture(
            textures,
            this.add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_DETAIL_TEXTURE_WEIGHTS),
            5i32,
        );
        ffi::textures_bind_texture(
            textures,
            this.add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_COLOR_TEXTURE_REF),
            0i32,
        );
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture_2(
                textures,
                tmp_5.create(|dst| {
                    ffi::sky_get_specular_cube_map_texture(
                        dst,
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                }),
                2i32,
            );
        }
        if ffi::asset_ref_valid(this.add(TERRAIN_OBJECT_TERRAIN).add(TERRAIN_NORMAL_MAP_REF)) {
            ffi::textures_bind_texture(
                textures,
                this.add(TERRAIN_OBJECT_TERRAIN).add(TERRAIN_NORMAL_MAP_REF),
                1i32,
            );
        } else {
            ffi::textures_bind_blank_normal_texture(textures, 1i32);
        }
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            ffi::textures_bind_texture_2(
                textures,
                graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                4i32,
            );
        } else {
            ffi::textures_bind_texture_2(
                textures,
                graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                4i32,
            );
        }
        ffi::textures_bind_texture_2(
            textures,
            this.add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_DETAIL_TEXTURE_REF),
            6i32,
        );
        ffi::textures_bind_texture_2(
            textures,
            this.add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF),
            7i32,
        );
        ffi::textures_bind_texture(
            textures,
            this.add(TERRAIN_OBJECT_TERRAIN)
                .add(TERRAIN_WEIGHT_PERTURB_REF),
            14i32,
        );
        if *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED))
        .cast::<bool>()
            && ffi::texture_ref_valid(
                ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
            )
        {
            ffi::textures_bind_texture_2(
                textures,
                ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                16i32,
            );
        }
        ffi::textures_bind_texture_2(textures, graphics.add(GRAPHICS_SCREEN_COLOR_TEX), 17i32);
        ffi::textures_bind_texture_2(textures, graphics.add(GRAPHICS_SCREEN_DEPTH_TEX), 18i32);
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"weight_component"));
                }),
                tmp_7.put(0i32),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"avg_color0"));
                }),
                view::elements::<16>(
                    this.add(TERRAIN_OBJECT_TERRAIN)
                        .add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB),
                )
                .get(0i32 as u64),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"avg_color1"));
                }),
                view::elements::<16>(
                    this.add(TERRAIN_OBJECT_TERRAIN)
                        .add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB),
                )
                .get(1i32 as u64),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"avg_color2"));
                }),
                view::elements::<16>(
                    this.add(TERRAIN_OBJECT_TERRAIN)
                        .add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB),
                )
                .get(2i32 as u64),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"avg_color3"));
                }),
                view::elements::<16>(
                    this.add(TERRAIN_OBJECT_TERRAIN)
                        .add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB),
                )
                .get(3i32 as u64),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ws_light"));
                }),
                ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                    .add(SCENE_LIGHT_POS),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                }),
                tmp_14.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(
                            ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_PRIMARY_LIGHT))
                            .add(SCENE_LIGHT_COLOR),
                        )
                        .0;
                        view::Components::<4>([
                            v[0],
                            v[1],
                            v[2],
                            *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_PRIMARY_LIGHT))
                            .add(SCENE_LIGHT_INTENSITY))
                            .cast::<f32>(),
                        ])
                    })
                    .store(dst);
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_15.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                tmp_16.put(ffi::timer_get_render_time(ffi::global_game_timer())),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_17.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_pos"));
                }),
                tmp_18.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_19.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(projection_view_mat),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_20.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"haze_mult"));
                }),
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_HAZE_MULT),
            );
        }
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp_21 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp_21.create(|dst| {
                                ffi::mat4_star_2(
                                    dst,
                                    cam.add(CAMERA_BIAS_MATRIX),
                                    array_element::<64>(
                                        graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                                        i as isize,
                                    ),
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            {
                let tmp_22 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    view::elements::<64>(shadow_matrix).get(3i32 as u64),
                    tmp_22.create(|dst| {
                        ffi::mat4_star_2(
                            dst,
                            cam.add(CAMERA_BIAS_MATRIX),
                            graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                        );
                    }),
                );
            }
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_23.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                }),
                tmp_24.put(
                    view::elements::<64>(
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_REF_CAP_MATRIX),
                    )
                    .len() as i32,
                ),
            );
        }
        if !(view::elements::<64>(
            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_REF_CAP_MATRIX),
        )
        .is_empty())
        {
            {};
            {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_25.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                    }),
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_REF_CAP_MATRIX),
                );
            }
            {
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_26.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix_inverse"));
                    }),
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                );
            }
        }
        let light_volume_matrix_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let light_volume_matrix = light_volume_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let light_volume_matrix_inverse_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let light_volume_matrix_inverse = light_volume_matrix_inverse_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1: Ptr =
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let mat: Ptr = ffi::object_get_transform(obj);
                        ffi::vector_push_back(light_volume_matrix, mat);
                        {
                            let tmp_27 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::vector_push_back_2(
                                light_volume_matrix_inverse,
                                tmp_27.create(|dst| {
                                    ffi::invert(dst, mat);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_28.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                }),
                tmp_29.put(view::elements::<64>(light_volume_matrix).len() as i32),
            );
        }
        if !(view::elements::<64>(light_volume_matrix).is_empty()) {
            {};
            {
                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_30.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                    }),
                    light_volume_matrix,
                );
            }
            {
                let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_31.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                    }),
                    light_volume_matrix_inverse,
                );
            }
        }
        if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
            ffi::textures_bind_texture_2(
                textures,
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_CUBEMAPS),
                19i32,
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_32.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                }),
                tmp_33.put(ffi::light_probe_collection_shader_num_tetrahedra(
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                )),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_35 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_34.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                }),
                tmp_35.put(ffi::light_probe_collection_shader_num_light_probes(
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                )),
            );
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_36.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                }),
                (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                .add(GRID_LOOKUP_BOUNDS),
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_37.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"grid_bounds_max"));
                }),
                ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                .add(GRID_LOOKUP_BOUNDS))
                .wrapping_add(12),
            );
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_38.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                }),
                (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                .add(GRID_LOOKUP_SUBDIVISIONS),
            );
        }
        {
            let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_39.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_y"));
                }),
                ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                .add(GRID_LOOKUP_SUBDIVISIONS))
                .wrapping_add(4),
            );
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_40.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_z"));
                }),
                ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                .add(GRID_LOOKUP_SUBDIVISIONS))
                .wrapping_add(8),
            );
        }
        {
            let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 12i32),
                tmp_41.put(12i32),
            );
        }
        {
            let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 11i32),
                tmp_42.put(11i32),
            );
        }
        ffi::scene_graph_bind_decals(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), shader);
        ffi::scene_graph_bind_lights(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), shader);
        {
            let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4_array(
                shaders,
                tmp_43.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                }),
                shadow_matrix,
            );
        }
        let translation_storage = std::pin::pin!(Storage::<12>::new(None));
        let translation = translation_storage.create(|dst| {
            copy_bytes(ffi::object_get_translation(this), dst, 12);
        });
        {
            let _p537 = crate::graphics::frame_timers::gpu_zone(c"Draw opaque terrain patches");
            {
                let range1_2: Ptr = this
                    .add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_TERRAIN_PATCHES);
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    ffi::list_begin_2(dst, range1_2);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    ffi::list_end_2(dst, range1_2);
                });
                while ffi::std_different_2(begin1_2, end1_2) {
                    {
                        let patch: Ptr = ffi::list_iterator_star_2(begin1_2);
                        {
                            let adjusted_min_storage = std::pin::pin!(Storage::<12>::new(None));
                            let adjusted_min = adjusted_min_storage.create(|dst| {
                                view::Components::<3>::load(patch.add(MODEL_MIN_COORDS))
                                    .add(view::Components::<3>::load(translation))
                                    .store(dst);
                            });
                            let adjusted_max_storage = std::pin::pin!(Storage::<12>::new(None));
                            let adjusted_max = adjusted_max_storage.create(|dst| {
                                view::Components::<3>::load(patch.add(MODEL_MAX_COORDS))
                                    .add(view::Components::<3>::load(translation))
                                    .store(dst);
                            });
                            if {
                                let tmp_44 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_45 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::camera_check_box_in_frustum(
                                    ffi::active_cameras_get(),
                                    crate::view::Components::<3>::load(tmp_44.create(|dst| {
                                        copy_bytes(adjusted_min, dst, 12);
                                    })),
                                    crate::view::Components::<3>::load(tmp_45.create(|dst| {
                                        copy_bytes(adjusted_max, dst, 12);
                                    })),
                                ) != 0i32
                            } {
                                ffi::draw_patch_model(
                                    patch,
                                    graphics,
                                    shaders,
                                    shader,
                                    use_tesselation,
                                );
                            }
                        }
                    }
                    ffi::list_iterator_next_2(begin1_2);
                }
            }
        }
        {
            let _p548 = crate::graphics::frame_timers::gpu_zone(c"Draw edge terrain patches");
            ffi::graphics_set_gl_state(graphics, this.add(TERRAIN_OBJECT_EDGE_GL_STATE));
            {
                let range1_3: Ptr = this
                    .add(TERRAIN_OBJECT_TERRAIN)
                    .add(TERRAIN_EDGE_TERRAIN_PATCHES);
                let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_3 = begin1_3_storage.create(|dst| {
                    ffi::list_begin_2(dst, range1_3);
                });
                let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_3 = end1_3_storage.create(|dst| {
                    ffi::list_end_2(dst, range1_3);
                });
                while ffi::std_different_2(begin1_3, end1_3) {
                    {
                        let patch_2: Ptr = ffi::list_iterator_star_2(begin1_3);
                        {
                            let adjusted_min_2_storage = std::pin::pin!(Storage::<12>::new(None));
                            let adjusted_min_2 = adjusted_min_2_storage.create(|dst| {
                                view::Components::<3>::load(patch_2.add(MODEL_MIN_COORDS))
                                    .add(view::Components::<3>::load(translation))
                                    .store(dst);
                            });
                            let adjusted_max_2_storage = std::pin::pin!(Storage::<12>::new(None));
                            let adjusted_max_2 = adjusted_max_2_storage.create(|dst| {
                                view::Components::<3>::load(patch_2.add(MODEL_MAX_COORDS))
                                    .add(view::Components::<3>::load(translation))
                                    .store(dst);
                            });
                            if {
                                let tmp_46 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_47 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::camera_check_box_in_frustum(
                                    ffi::active_cameras_get(),
                                    crate::view::Components::<3>::load(tmp_46.create(|dst| {
                                        copy_bytes(adjusted_min_2, dst, 12);
                                    })),
                                    crate::view::Components::<3>::load(tmp_47.create(|dst| {
                                        copy_bytes(adjusted_max_2, dst, 12);
                                    })),
                                ) != 0i32
                            } {
                                ffi::draw_patch_model(
                                    patch_2,
                                    graphics,
                                    shaders,
                                    shader,
                                    use_tesselation,
                                );
                            }
                        }
                    }
                    ffi::list_iterator_next_2(begin1_3);
                }
            }
        }
    }
}

// TerrainObject::terrain_info
pub(crate) unsafe extern "C" fn terrain_object_terrain_info(this: Ptr) -> Ptr {
    unsafe { this.add(TERRAIN_OBJECT_TERRAIN_INFO) }
}

// TerrainObject::SetTerrainColorTexture
pub(crate) unsafe extern "C" fn terrain_object_set_terrain_color_texture(this: Ptr, path: Ptr) {
    unsafe {
        ffi::terrain_set_color_texture(this.add(TERRAIN_OBJECT_TERRAIN), path);
        ffi::basic_string_assign_2(
            this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                .add(TERRAIN_INFO_COLORMAP),
            path,
        );
    }
}

// TerrainObject::SetTerrainWeightTexture
pub(crate) unsafe extern "C" fn terrain_object_set_terrain_weight_texture(this: Ptr, path: Ptr) {
    unsafe {
        ffi::terrain_set_weight_texture(this.add(TERRAIN_OBJECT_TERRAIN), path);
        ffi::basic_string_assign_2(
            this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                .add(TERRAIN_INFO_WEIGHTMAP),
            path,
        );
    }
}

// TerrainObject::SetTerrainDetailTextures
pub(crate) unsafe extern "C" fn terrain_object_set_terrain_detail_textures(
    this: Ptr,
    detail_map_info: Ptr,
) {
    unsafe {
        ffi::terrain_set_detail_textures(this.add(TERRAIN_OBJECT_TERRAIN), detail_map_info);
        ffi::terrain_calc_detail_textures(this.add(TERRAIN_OBJECT_TERRAIN));
        ffi::vector_assign(
            this.add(TERRAIN_OBJECT_TERRAIN_INFO)
                .add(TERRAIN_INFO_DETAIL_MAP_INFO),
            detail_map_info,
        );
    }
}

pub(in crate::objects) mod lifetime;
