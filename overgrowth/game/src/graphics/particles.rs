//! Graphics/particles from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: particles.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This class handles particle animation and rendering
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
#[path = "bindings/particles.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const LICH_PARTICLE_DRAW_PTR: usize = 16;
const LICH_PARTICLE_SAMPLE_POS: usize = 0;
const PARTICLE_POSITION: usize = 0;
const LICH_PARTICLE_SAMPLE_SIZE: usize = 12;
const PARTICLE_SIZE: usize = 36;
const LICH_PARTICLE_SAMPLE_COLOR: usize = 16;
const PARTICLE_COLOR: usize = 60;
const LICH_PARTICLE_SAMPLE_ROTATION: usize = 32;
const PARTICLE_ROTATION: usize = 108;
const PARTICLE_INTERP_POSITION: usize = 24;
const PARTICLE_INTERP_SIZE: usize = 44;
const PARTICLE_INTERP_COLOR: usize = 92;
const PARTICLE_INTERP_ROTATION: usize = 116;
const LICH_PARTICLE_STYLE_SPEED: usize = 0;
const PARTICLE_TYPE_SPEED_MULT: usize = 708;
const LICH_PARTICLE_STYLE_VELOCITY_AXIS: usize = 4;
const PARTICLE_TYPE_VELOCITY_AXIS: usize = 704;
const LICH_PARTICLE_STYLE_STRETCH: usize = 5;
const PARTICLE_TYPE_SPEED_STRETCH: usize = 705;
const LICH_PARTICLE_STYLE_SQUASH: usize = 6;
const PARTICLE_TYPE_MIN_SQUASH: usize = 712;
const LICH_PARTICLE_VIEW_POS: usize = 0;
const LICH_PARTICLE_VIEW_FACING: usize = 12;
const LICH_PARTICLE_VIEW_UP: usize = 24;
const LICH_PARTICLE_VIEW_LIGHT: usize = 36;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const LICH_PARTICLE_STATE_CURRENT: usize = 0;
const PARTICLE_OLD_POSITION: usize = 12;
const LICH_PARTICLE_STATE_PREVIOUS: usize = 36;
const PARTICLE_OLD_COLOR: usize = 76;
const PARTICLE_OLD_SIZE: usize = 40;
const PARTICLE_OLD_ROTATION: usize = 112;
const PARTICLE_VELOCITY: usize = 48;
const LICH_PARTICLE_STATE_VELOCITY: usize = 72;
const LICH_PARTICLE_STATE_AGE: usize = 84;
const PARTICLE_ALIVE_TIME: usize = 156;
const LICH_PARTICLE_STATE_SPIN: usize = 88;
const PARTICLE_ROTATE_SPEED: usize = 160;
const LICH_PARTICLE_STATE_INITIAL_SIZE: usize = 92;
const PARTICLE_INITIAL_SIZE: usize = 168;
const LICH_PARTICLE_STATE_INITIAL_OPACITY: usize = 96;
const PARTICLE_INITIAL_OPACITY: usize = 172;
const LICH_PARTICLE_STATE_COLLIDED: usize = 100;
const PARTICLE_COLLIDED: usize = 253;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_CULL_FACE: usize = 1;
const ENGINE_PAUSED: usize = 47;
const TIMER_TIME_SCALE: usize = 4;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const SCENE_GRAPH_SKY: usize = 48;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const PARTICLE_PARTICLE_TYPE: usize = 176;
const PARTICLE_TYPE_SHADER_NAME: usize = 56;
const PARTICLE_TYPE_COLOR_MAP: usize = 568;
const PARTICLE_AE_READER: usize = 120;
const PARTICLE_TYPE_NORMAL_MAP: usize = 584;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const PARTICLE_CONNECTED: usize = 192;
const PARTICLE_ID: usize = 152;
const LICH_DYNAMICS_INERTIA: usize = 0;
const PARTICLE_TYPE_INERTIA: usize = 664;
const LICH_DYNAMICS_GRAVITY: usize = 4;
const PARTICLE_TYPE_GRAVITY: usize = 668;
const LICH_DYNAMICS_WIND: usize = 8;
const PARTICLE_TYPE_WIND: usize = 672;
const LICH_DYNAMICS_SIZE_DECAY: usize = 12;
const PARTICLE_TYPE_SIZE_DECAY_RATE: usize = 676;
const LICH_DYNAMICS_OPACITY_DECAY: usize = 16;
const PARTICLE_TYPE_OPACITY_DECAY_RATE: usize = 680;
const LICH_DYNAMICS_RAMP: usize = 20;
const PARTICLE_TYPE_OPACITY_RAMP_TIME: usize = 684;
const LICH_DYNAMICS_EXPANSION: usize = 24;
const PARTICLE_TYPE_QE_SPEED: usize = 692;
const LICH_DYNAMICS_DISPERSION: usize = 28;
const PARTICLE_TYPE_QD_MULT: usize = 700;
const LICH_DYNAMICS_EXPAND: usize = 32;
const PARTICLE_TYPE_QUADRATIC_EXPANSION: usize = 688;
const LICH_DYNAMICS_DISPERSE: usize = 33;
const PARTICLE_TYPE_QUADRATIC_DISPERSION: usize = 696;
const LICH_DYNAMICS_COLLISION: usize = 34;
const PARTICLE_TYPE_COLLISION: usize = 714;
const LICH_DYNAMICS_CHARACTERS: usize = 35;
const PARTICLE_TYPE_CHARACTER_COLLIDE: usize = 716;
const LICH_DYNAMICS_DESTROY: usize = 36;
const PARTICLE_TYPE_COLLISION_DESTROY: usize = 715;
const PHYSICS_GRAVITY: usize = 0;
const LICH_PARTICLE_HIT_KIND: usize = 28;
const PARTICLE_HIT_KIND: usize = 254;
const LICH_PARTICLE_HIT_FIRST: usize = 29;
const PARTICLE_HIT_FIRST: usize = 255;
const LICH_PARTICLE_HIT_CHARACTER: usize = 24;
const PARTICLE_HIT_CHAR: usize = 256;
const PARTICLE_HIT_POINT: usize = 260;
const LICH_PARTICLE_HIT_POINT: usize = 0;
const PARTICLE_HIT_NORMAL: usize = 272;
const LICH_PARTICLE_HIT_NORMAL: usize = 12;
const PARTICLE_HAS_LAST_CONNECTED: usize = 252;
const PARTICLE_LAST_CONNECTED_POS: usize = 240;
const PARTICLE_TYPE_COLLISION_DECAL: usize = 720;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT: usize = 752;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const DECAL_OBJECT_DECAL_FILE_REF: usize = 704;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const GRAPHICS_CONFIG: usize = 100;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const PARTICLE_TYPE_COLLISION_EVENT: usize = 760;
const MATERIAL_EVENT_SOUNDGROUP: usize = 8;
const SOUND_GROUP_PLAY_INFO_GAIN: usize = 24;
const SOUND_GROUP_PLAY_INFO_PRIORITY: usize = 149;
const PARTICLE_TYPE_CHARACTER_ADD_BLOOD: usize = 717;
const PARTICLE_SYSTEM_PARTICLES: usize = 16248;
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const PARTICLE_CAM_DIST: usize = 164;
const LICH_PARTICLE_DRAW_ASSET: usize = 0;
const ASSET_ASSET_ID: usize = 8;
const LICH_PARTICLE_DRAW_ID: usize = 4;
const LICH_PARTICLE_DRAW_DISTANCE: usize = 8;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const PARTICLE_SYSTEM_SCRIPT_CONTEXT: usize = 8;
const PARTICLE_SYSTEM_AS_FUNCS: usize = 16240;
const UPDATE: usize = 0;
const PARTICLE_SYSTEM_LAST_ID_CREATED: usize = 16244;
const PARTICLE_SYSTEM_PARTICLE_MAP: usize = 16272;
const PARTICLE_CONNECTED_FROM: usize = 216;
const PARTICLE_TYPE_AE_REF: usize = 600;
const LICH_EMITTER_SIZE: usize = 0;
const PARTICLE_TYPE_SIZE_RANGE: usize = 616;
const LICH_EMITTER_SPEED: usize = 8;
const PARTICLE_TYPE_ROTATION_RANGE: usize = 624;
const LICH_EMITTER_LOW: usize = 16;
const PARTICLE_TYPE_COLOR_RANGE: usize = 632;
const LICH_EMITTER_HIGH: usize = 32;
const LICH_EMITTER_RAMP: usize = 48;
const LICH_EMITTER_NO_ROTATION: usize = 52;
const PARTICLE_TYPE_NO_ROTATION: usize = 713;
const PAIR_SECOND: usize = 8;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const COLOR: u32 = 1u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FRAME: u32 = 64u32;
const K_HIT_NONE: u8 = 0u8;
const K_HIT_CHARACTER: u8 = 2u8;
const K_HIT_SURFACE: u8 = 1u8;
const CAN_SELECT: u32 = 8u32;
const ERROR: u32 = 16u32;
const SOUND_PRIORITY_LOW: u32 = 4u32;
const FATAL: u32 = 32u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;

// (anonymous namespace)::LichParticleDraw::operator->
pub(crate) unsafe extern "C" fn lich_particle_draw_get(this: Ptr) -> Ptr {
    unsafe { *this.add(LICH_PARTICLE_DRAW_PTR).cast::<Ptr>() }
}

// (anonymous namespace)::ParticleNow
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_now(output: Ptr, p: Ptr) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 36);
            copy_bytes(
                p.add(PARTICLE_POSITION),
                output.add(LICH_PARTICLE_SAMPLE_POS),
                12,
            );
            *output.add(LICH_PARTICLE_SAMPLE_SIZE).cast::<f32>() =
                *p.add(PARTICLE_SIZE).cast::<f32>();
            copy_bytes(
                p.add(PARTICLE_COLOR),
                output.add(LICH_PARTICLE_SAMPLE_COLOR),
                16,
            );
            *output.add(LICH_PARTICLE_SAMPLE_ROTATION).cast::<f32>() =
                *p.add(PARTICLE_ROTATION).cast::<f32>();
        };
        output
    }
}

// (anonymous namespace)::ParticleDisplay
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_display(output: Ptr, p: Ptr) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 36);
            copy_bytes(
                p.add(PARTICLE_INTERP_POSITION),
                output.add(LICH_PARTICLE_SAMPLE_POS),
                12,
            );
            *output.add(LICH_PARTICLE_SAMPLE_SIZE).cast::<f32>() =
                *p.add(PARTICLE_INTERP_SIZE).cast::<f32>();
            copy_bytes(
                p.add(PARTICLE_INTERP_COLOR),
                output.add(LICH_PARTICLE_SAMPLE_COLOR),
                16,
            );
            *output.add(LICH_PARTICLE_SAMPLE_ROTATION).cast::<f32>() =
                *p.add(PARTICLE_INTERP_ROTATION).cast::<f32>();
        };
        output
    }
}

// (anonymous namespace)::ParticleStyle
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_style(
    output: Ptr,
    type_value: Ptr,
) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 8);
            *output.add(LICH_PARTICLE_STYLE_SPEED).cast::<f32>() =
                *type_value.add(PARTICLE_TYPE_SPEED_MULT).cast::<f32>();
            *output.add(LICH_PARTICLE_STYLE_VELOCITY_AXIS).cast::<bool>() =
                *type_value.add(PARTICLE_TYPE_VELOCITY_AXIS).cast::<bool>();
            *output.add(LICH_PARTICLE_STYLE_STRETCH).cast::<bool>() =
                *type_value.add(PARTICLE_TYPE_SPEED_STRETCH).cast::<bool>();
            *output.add(LICH_PARTICLE_STYLE_SQUASH).cast::<bool>() =
                *type_value.add(PARTICLE_TYPE_MIN_SQUASH).cast::<bool>();
        };
        output
    }
}

// (anonymous namespace)::ParticleView
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_view(
    output: Ptr,
    cam: Ptr,
    scene: Ptr,
) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 48);
            ffi::camera_get_pos(cam).store(output.add(LICH_PARTICLE_VIEW_POS));
            copy_bytes(
                ffi::camera_get_facing(cam),
                output.add(LICH_PARTICLE_VIEW_FACING),
                12,
            );
            copy_bytes(
                ffi::camera_get_up_vector(cam),
                output.add(LICH_PARTICLE_VIEW_UP),
                12,
            );
            copy_bytes(
                scene.add(SCENE_GRAPH_PRIMARY_LIGHT).add(SCENE_LIGHT_POS),
                output.add(LICH_PARTICLE_VIEW_LIGHT),
                12,
            );
        };
        output
    }
}

// (anonymous namespace)::SetParticle
pub(crate) unsafe extern "C" fn anonymous_namespace_set_particle(p: Ptr, s: Ptr) {
    unsafe {
        view::Components::<3>::load(
            s.add(LICH_PARTICLE_STATE_CURRENT)
                .add(LICH_PARTICLE_SAMPLE_POS),
        )
        .store(p.add(PARTICLE_POSITION));
        view::Components::<4>::load(
            s.add(LICH_PARTICLE_STATE_CURRENT)
                .add(LICH_PARTICLE_SAMPLE_COLOR),
        )
        .store(p.add(PARTICLE_COLOR));
        *p.add(PARTICLE_SIZE).cast::<f32>() = *s
            .add(LICH_PARTICLE_STATE_CURRENT)
            .add(LICH_PARTICLE_SAMPLE_SIZE)
            .cast::<f32>();
        *p.add(PARTICLE_ROTATION).cast::<f32>() = *s
            .add(LICH_PARTICLE_STATE_CURRENT)
            .add(LICH_PARTICLE_SAMPLE_ROTATION)
            .cast::<f32>();
        view::Components::<3>::load(
            s.add(LICH_PARTICLE_STATE_PREVIOUS)
                .add(LICH_PARTICLE_SAMPLE_POS),
        )
        .store(p.add(PARTICLE_OLD_POSITION));
        view::Components::<4>::load(
            s.add(LICH_PARTICLE_STATE_PREVIOUS)
                .add(LICH_PARTICLE_SAMPLE_COLOR),
        )
        .store(p.add(PARTICLE_OLD_COLOR));
        *p.add(PARTICLE_OLD_SIZE).cast::<f32>() = *s
            .add(LICH_PARTICLE_STATE_PREVIOUS)
            .add(LICH_PARTICLE_SAMPLE_SIZE)
            .cast::<f32>();
        *p.add(PARTICLE_OLD_ROTATION).cast::<f32>() = *s
            .add(LICH_PARTICLE_STATE_PREVIOUS)
            .add(LICH_PARTICLE_SAMPLE_ROTATION)
            .cast::<f32>();
        view::Components::<3>::load(s.add(LICH_PARTICLE_STATE_VELOCITY))
            .store(p.add(PARTICLE_VELOCITY));
        *p.add(PARTICLE_ALIVE_TIME).cast::<f32>() = *s.add(LICH_PARTICLE_STATE_AGE).cast::<f32>();
        *p.add(PARTICLE_ROTATE_SPEED).cast::<f32>() =
            *s.add(LICH_PARTICLE_STATE_SPIN).cast::<f32>();
        *p.add(PARTICLE_INITIAL_SIZE).cast::<f32>() =
            *s.add(LICH_PARTICLE_STATE_INITIAL_SIZE).cast::<f32>();
        *p.add(PARTICLE_INITIAL_OPACITY).cast::<f32>() =
            *s.add(LICH_PARTICLE_STATE_INITIAL_OPACITY).cast::<f32>();
        *p.add(PARTICLE_COLLIDED).cast::<bool>() =
            *s.add(LICH_PARTICLE_STATE_COLLIDED).cast::<bool>();
    }
}

// (anonymous namespace)::ParticleWind
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_wind(
    p: Ptr,
    time: f32,
    out_value: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::physics_get_wind(
                    dst,
                    ffi::physics_instance(),
                    tmp.create(|dst| {
                        copy_bytes(p, dst, 12);
                    }),
                    time,
                    1.0f32,
                );
            }))
            .store(out_value);
        }
    }
}

// (anonymous namespace)::ParticleRay
pub(crate) unsafe extern "C" fn anonymous_namespace_particle_ray(
    graph: Ptr,
    characters: bool,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        let scene: Ptr = graph;
        if characters {
            return ffi::scene_graph_check_ray_collision_characters(
                scene, start, end, point, normal, NULL,
            );
        }
        if !(ffi::bullet_world_check_ray_collision(
            *scene.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
            start,
            end,
            point,
            normal,
        ))
        .is_null()
        {
            0i32
        } else {
            1i32.wrapping_neg()
        }
    }
}

static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout)); // DrawGPUParticleField
pub(crate) unsafe extern "C" fn draw_gpu_particle_field(scenegraph: Ptr, type_value: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_gpu_particle_field_draw().cast::<bool>() {
            return;
        }
        static mut initialized: bool = false;
        if (initialized as i32) == (false as i32) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    ffi::global_smoke_texture(),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Textures/smoke.tga"));
                            }),
                        );
                    }),
                );
            }
            initialized = true;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let textures: Ptr = ffi::textures_instance();
        let proj_view_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_view_matrix = {
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            proj_view_matrix_storage.create(|dst| {
                ffi::mat4_star(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, cam);
                    }),
                    tmp_4.create(|dst| {
                        ffi::camera_get_view_matrix(dst, cam);
                    }),
                );
            })
        };
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        ffi::graphics_set_additive_blend(graphics, false);
        ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), false);
        let mut shader_id: i32 = 0i32;
        {
            // Get shader id with flags
            let shader_name_storage = std::pin::pin!(Storage::<512>::new(None));
            let shader_name = shader_name_storage.zeroed();
            if *ffi::global_g_particle_field_simple().cast::<bool>() {
                ffi::format_string(
                    shader_name,
                    512i32,
                    c_text(c"envobject #GPU_PARTICLE_FIELD #GPU_PARTICLE_FIELD_SIMPLE %s %s"),
                    type_value,
                    *ffi::global_global_shader_suffix().cast::<Ptr>(),
                );
            } else {
                ffi::format_string(
                    shader_name,
                    512i32,
                    c_text(c"envobject #GPU_PARTICLE_FIELD %s %s"),
                    type_value,
                    *ffi::global_global_shader_suffix().cast::<Ptr>(),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                shader_id = ffi::shaders_return_program(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, shader_name);
                    }),
                );
            }
        }
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_matrix"));
                }),
                ffi::mat4_as_const_float(tmp_8.create(|dst| {
                    ffi::camera_get_proj_matrix(dst, cam);
                })),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"view_matrix"));
                }),
                ffi::mat4_as_const_float(tmp_10.create(|dst| {
                    ffi::camera_get_view_matrix(dst, cam);
                })),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                tmp_12.put(ffi::timer_get_render_time(ffi::global_game_timer())),
            );
        }
        if *ffi::engine_instance().add(ENGINE_PAUSED).cast::<bool>() {
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_13.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time_scale"));
                    }),
                    tmp_14.put(0.05_f32),
                );
            }
        } else {
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_15.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time_scale"));
                    }),
                    ffi::global_game_timer().add(TIMER_TIME_SCALE),
                );
            }
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_16.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"haze_mult"));
                }),
                scenegraph.add(SCENE_GRAPH_HAZE_MULT),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture(
                textures,
                tmp_17.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get(ffi::global_smoke_texture()),
                    );
                }),
            );
        }
        {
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
                            let tmp_18 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                view::elements::<64>(shadow_matrix).get(i as u64),
                                tmp_18.create(|dst| {
                                    ffi::mat4_star(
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
            let temp_shadow_matrix_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let temp_shadow_matrix = temp_shadow_matrix_storage.create(|dst| {
                ffi::init_vector_2(dst, shadow_matrix);
            });
            if *ffi::global_g_simple_shadows().cast::<bool>()
                || !(*ffi::global_g_level_shadows().cast::<bool>())
            {
                {
                    let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        view::elements::<64>(temp_shadow_matrix).get(3i32 as u64),
                        tmp_19.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                cam.add(CAMERA_BIAS_MATRIX),
                                graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                            );
                        }),
                    );
                }
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                    }),
                    temp_shadow_matrix,
                );
            }
        }
        // Bind shadow texture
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
        {
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_21.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ws_light"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                    .add(SCENE_LIGHT_POS),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_22.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                }),
                tmp_23.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(
                            scenegraph
                                .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                .add(SCENE_LIGHT_COLOR),
                        )
                        .0;
                        view::Components::<4>([
                            v[0],
                            v[1],
                            v[2],
                            *scenegraph
                                .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                .add(SCENE_LIGHT_INTENSITY)
                                .cast::<f32>(),
                        ])
                    })
                    .store(dst);
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_24.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_pos"));
                }),
                tmp_25.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_26.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_dir"));
                }),
                ffi::camera_get_facing(cam),
            );
        }
        ffi::scene_graph_bind_lights(scenegraph, shader_id);
        let viewport_dims_storage = std::pin::pin!(Storage::<8>::new(None));
        let viewport_dims = viewport_dims_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 2i32 {
                {
                    *(viewport_dims.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                        .cast::<f32>() = *(array_element::<4>(
                        graphics.add(GRAPHICS_VIEWPORT_DIM),
                        i_2.wrapping_add(2i32) as isize,
                    ))
                    .cast::<i32>() as f32;
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec2(
                shaders,
                tmp_27.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"viewport_dims"));
                }),
                viewport_dims,
            );
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture_2(
                textures,
                tmp_28.create(|dst| {
                    ffi::sky_get_specular_cube_map_texture(
                        dst,
                        *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                    );
                }),
                2i32,
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::textures_bind_texture_2(
                textures,
                tmp_29.create(|dst| {
                    ffi::sky_get_specular_cube_map_texture(
                        dst,
                        *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                    );
                }),
                3i32,
            );
        }
        ffi::graphics_set_blend_func(
            graphics,
            ffi::shaders_get_program_blend_src(shaders, shader_id),
            ffi::shaders_get_program_blend_dst(shaders, shader_id),
        );
        ffi::textures_bind_texture_2(textures, graphics.add(GRAPHICS_SCREEN_DEPTH_TEX), 5i32);
        ffi::scene_graph_bind_lights(scenegraph, shader_id);
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_30.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                }),
                tmp_31.put(
                    view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).len() as i32,
                ),
            );
        }
        if !(view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).is_empty()) {
            {};
            {
                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                    }),
                    scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                );
            }
            {
                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_33.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix_inverse"));
                    }),
                    scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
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
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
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
                            let tmp_34 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::vector_push_back_2(
                                light_volume_matrix_inverse,
                                tmp_34.create(|dst| {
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
            let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_36 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_35.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                }),
                tmp_36.put(view::elements::<64>(light_volume_matrix).len() as i32),
            );
        }
        if !(view::elements::<64>(light_volume_matrix).is_empty()) {
            {};
            {
                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_37.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                    }),
                    light_volume_matrix,
                );
            }
            {
                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_38.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                    }),
                    light_volume_matrix_inverse,
                );
            }
        }
        if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
            ffi::textures_bind_texture_2(textures, scenegraph.add(SCENE_GRAPH_CUBEMAPS), 19i32);
        }
        {
            let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_39.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                }),
                tmp_40.put(ffi::light_probe_collection_shader_num_tetrahedra(
                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                )),
            );
        }
        {
            let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_41.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                }),
                tmp_42.put(ffi::light_probe_collection_shader_num_light_probes(
                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                )),
            );
        }
        {
            let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_43.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS),
            );
        }
        {
            let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_44.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"grid_bounds_max"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS)
                    .wrapping_add(12),
            );
        }
        {
            let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_45.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS),
            );
        }
        {
            let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_46.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_y"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS)
                    .wrapping_add(4),
            );
        }
        {
            let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_int(
                shaders,
                tmp_47.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"subdivisions_z"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS)
                    .wrapping_add(8),
            );
        }
        {
            let tmp_48 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 12i32),
                tmp_48.put(12i32),
            );
        }
        {
            let tmp_49 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 11i32),
                tmp_49.put(11i32),
            );
        }
        if *scenegraph
            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
            .cast::<bool>()
            && ffi::texture_ref_valid(
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
            )
        {
            ffi::textures_bind_texture_2(
                textures,
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                16i32,
            );
        }
        static ONCE_DATA_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let data_vbo = ONCE_DATA_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if !ffi::vbo_container_valid(data_vbo) {
            static ONCE_DATA: OnceValue<80> = OnceValue::new(None);
            let data = ONCE_DATA.get(|dst| {
                {
                    zero_bytes(dst, 80);
                    *dst.add(0).cast::<f32>() = 1_f32;
                    *dst.add(4).cast::<f32>() = 1_f32;
                    *dst.add(8).cast::<f32>() = 1_f32;
                    *dst.add(12).cast::<f32>() = 1_f32;
                    *dst.add(16).cast::<f32>() = 0i32 as f32;
                    *dst.add(20).cast::<f32>() = 0i32 as f32;
                    *dst.add(24).cast::<f32>() = 1_f32;
                    *dst.add(28).cast::<f32>() = 1i32.wrapping_neg() as f32;
                    *dst.add(32).cast::<f32>() = 1_f32;
                    *dst.add(36).cast::<f32>() = 0i32 as f32;
                    *dst.add(40).cast::<f32>() = 0i32 as f32;
                    *dst.add(44).cast::<f32>() = 0i32 as f32;
                    *dst.add(48).cast::<f32>() = 1i32.wrapping_neg() as f32;
                    *dst.add(52).cast::<f32>() = 1i32.wrapping_neg() as f32;
                    *dst.add(56).cast::<f32>() = 0i32 as f32;
                    *dst.add(60).cast::<f32>() = 1_f32;
                    *dst.add(64).cast::<f32>() = 0i32 as f32;
                    *dst.add(68).cast::<f32>() = 1_f32;
                    *dst.add(72).cast::<f32>() = 1i32.wrapping_neg() as f32;
                    *dst.add(76).cast::<f32>() = 0i32 as f32;
                };
            });
            static ONCE_DATA_VEC: OnceValue<80000> = OnceValue::new(None);
            let data_vec = ONCE_DATA_VEC.get(|_dst| {});
            let mut val: i32 = 0i32;
            {
                let mut i_3: i32 = 0i32;
                while i_3 < 1000i32 {
                    {
                        {
                            let range3: Ptr = data;
                            let mut begin3: Ptr = range3;
                            let end3: Ptr = range3.wrapping_offset((20i64 as isize) * 4);
                            while begin3 != end3 {
                                {
                                    let j: f32 = *begin3.cast::<f32>();
                                    {
                                        *(array_element::<4>(data_vec, {
                                            let previous = val;
                                            val = val.wrapping_add(1i32);
                                            previous
                                        }
                                            as isize))
                                        .cast::<f32>() = j;
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
            ffi::vbo_container_fill(
                data_vbo,
                ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                80000u64 as u32,
                data_vec,
            );
        }
        static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let index_vbo = ONCE_INDEX_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if !ffi::vbo_container_valid(index_vbo) {
            static ONCE_INDEX: OnceValue<24> = OnceValue::new(None);
            let index = ONCE_INDEX.get(|dst| {
                {
                    zero_bytes(dst, 24);
                    *dst.add(0).cast::<u32>() = 0i32 as u32;
                    *dst.add(4).cast::<u32>() = 1i32 as u32;
                    *dst.add(8).cast::<u32>() = 2i32 as u32;
                    *dst.add(12).cast::<u32>() = 0i32 as u32;
                    *dst.add(16).cast::<u32>() = 3i32 as u32;
                    *dst.add(20).cast::<u32>() = 2i32 as u32;
                };
            });
            static ONCE_INDEX_VEC: OnceValue<24000> = OnceValue::new(None);
            let index_vec = ONCE_INDEX_VEC.get(|_dst| {});
            let mut val_2: i32 = 0i32;
            let mut val2: i32 = 0i32;
            {
                let mut i_4: i32 = 0i32;
                while i_4 < 1000i32 {
                    {
                        {
                            let range3_2: Ptr = index;
                            let mut begin3_2: Ptr = range3_2;
                            let end3_2: Ptr = range3_2.wrapping_offset((6i64 as isize) * 4);
                            while begin3_2 != end3_2 {
                                {
                                    let j_2: u32 = *begin3_2.cast::<u32>();
                                    {
                                        *(array_element::<4>(index_vec, {
                                            let previous = val2;
                                            val2 = val2.wrapping_add(1i32);
                                            previous
                                        }
                                            as isize))
                                        .cast::<u32>() = j_2.wrapping_add(val_2 as u32);
                                    }
                                }
                                begin3_2 = begin3_2.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        val_2 = val_2.wrapping_add(4i32);
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
            ffi::vbo_container_fill(
                index_vbo,
                ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                24000u64 as u32,
                index_vec,
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the field's quads, interleaved
        // (tex coord 2, vertex 3)
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(
                layout,
                c_text(c"vertex_attrib"),
                0i32 as u32,
                3i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add_2(layout, c_text(c"tex_coord_attrib"), 0i32 as u32, 2i32);
        }
        {
            let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<u32>() = ffi::vbo_container_id(data_vbo);
                    *dst.add(4).cast::<u32>() = ffi::vbo_container_id(data_vbo);
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() = ffi::vbo_container_offset(data_vbo) as i64;
                    *dst.add(8).cast::<i64>() = ffi::vbo_container_offset(data_vbo) as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<8>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = (5i32 as u64).wrapping_mul(4u64) as i32;
                    *dst.add(4).cast::<i32>() = (5i32 as u64).wrapping_mul(4u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                shader_id,
                3i32 as u32,
                buffers,
                offsets,
                strides,
                ffi::vbo_container_id(index_vbo),
            );
        }
        {
            let _p380 = crate::graphics::frame_timers::zone(c"glDrawElementsInstanced");
            ffi::graphics_draw_elements_instanced(
                graphics,
                4i32 as u32,
                6000i32 as u32,
                5125i32 as u32,
                NULL,
                1000i32 as u32,
            );
        }
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

static ONCE_LAYOUT_2: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout)); // Particle::Draw

// Draw a particle
pub(crate) unsafe extern "C" fn particle_draw(
    this: Ptr,
    scenegraph: Ptr,
    draw_type: u32,
    proj_view_matrix: Ptr,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_particle_draw().cast::<bool>() {
            return;
        }
        let _p393 = crate::graphics::frame_timers::gpu_zone(c"Particle::Draw");
        let mut graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let textures: Ptr = ffi::textures_instance();
        let mut shader_id: i32 = 0i32;
        {
            // Get shader id with flags
            let shader_name_storage = std::pin::pin!(Storage::<512>::new(None));
            let shader_name = shader_name_storage.zeroed();
            ffi::format_string_2(
                shader_name,
                512i32,
                c_text(c"%s %s"),
                (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                    .add(PARTICLE_TYPE_SHADER_NAME),
                *ffi::global_global_shader_suffix().cast::<Ptr>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                shader_id = ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, shader_name);
                    }),
                );
            }
        }
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_tint"));
                }),
                this.add(PARTICLE_INTERP_COLOR),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                tmp_5.put(ffi::timer_get_render_time(ffi::global_game_timer())),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"haze_mult"));
                }),
                scenegraph.add(SCENE_GRAPH_HAZE_MULT),
            );
        }
        if ffi::asset_ref_valid(
            (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE))).add(PARTICLE_TYPE_COLOR_MAP),
        ) {
            {
                let tmp_7 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture(
                    textures,
                    tmp_7.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(
                                (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                                    .add(PARTICLE_TYPE_COLOR_MAP),
                            ),
                        );
                    }),
                );
            }
        } else {
            if ffi::animation_effect_reader_valid(this.add(PARTICLE_AE_READER)) {
                ffi::textures_bind_texture(
                    textures,
                    ffi::animation_effect_reader_get_texture_asset_ref(
                        this.add(PARTICLE_AE_READER),
                    ),
                );
            }
        }
        if (draw_type as i32) == (COLOR as i32) {
            {
                let shadow_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let shadow_matrix = shadow_matrix_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                ffi::vector_resize(shadow_matrix, 4i32 as u64);
                {
                    let mut i: i32 = 0i32;
                    while i < 4i32 {
                        {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::mat4_assign(
                                    view::elements::<64>(shadow_matrix).get(i as u64),
                                    tmp_8.create(|dst| {
                                        ffi::mat4_star(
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
                let temp_shadow_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let temp_shadow_matrix = temp_shadow_matrix_storage.create(|dst| {
                    ffi::init_vector_2(dst, shadow_matrix);
                });
                if *ffi::global_g_simple_shadows().cast::<bool>()
                    || !(*ffi::global_g_level_shadows().cast::<bool>())
                {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(temp_shadow_matrix).get(3i32 as u64),
                            tmp_9.create(|dst| {
                                ffi::mat4_star(
                                    dst,
                                    cam.add(CAMERA_BIAS_MATRIX),
                                    graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                                );
                            }),
                        );
                    }
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                        }),
                        temp_shadow_matrix,
                    );
                }
            }
            // Bind shadow texture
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
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"ws_light"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_PRIMARY_LIGHT)
                        .add(SCENE_LIGHT_POS),
                );
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                    }),
                    tmp_13.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(
                                scenegraph
                                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                    .add(SCENE_LIGHT_COLOR),
                            )
                            .0;
                            view::Components::<4>([
                                v[0],
                                v[1],
                                v[2],
                                *scenegraph
                                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                    .add(SCENE_LIGHT_INTENSITY)
                                    .cast::<f32>(),
                            ])
                        })
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_14.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"cam_pos"));
                    }),
                    tmp_15.create(|dst| {
                        ffi::camera_get_pos(cam).store(dst);
                    }),
                );
            }
            ffi::scene_graph_bind_lights(scenegraph, shader_id);
            let viewport_dims_storage = std::pin::pin!(Storage::<8>::new(None));
            let viewport_dims = viewport_dims_storage.create(|dst| {
                (view::Components::<2>::splat(0.0)).store(dst);
            });
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 2i32 {
                    {
                        *(viewport_dims.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                            .cast::<f32>() = *(array_element::<4>(
                            graphics.add(GRAPHICS_VIEWPORT_DIM),
                            i_2.wrapping_add(2i32) as isize,
                        ))
                        .cast::<i32>() as f32;
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec2(
                    shaders,
                    tmp_16.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"viewport_dims"));
                    }),
                    viewport_dims,
                );
            }
            if ffi::asset_ref_valid(
                (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                    .add(PARTICLE_TYPE_NORMAL_MAP),
            ) {
                {
                    let tmp_17 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::textures_bind_texture_2(
                        textures,
                        tmp_17.create(|dst| {
                            ffi::texture_asset_get_texture_ref(
                                dst,
                                ffi::asset_ref_get(
                                    (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                                        .add(PARTICLE_TYPE_NORMAL_MAP),
                                ),
                            );
                        }),
                        1i32,
                    );
                }
            }
            {
                let tmp_18 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture_2(
                    textures,
                    tmp_18.create(|dst| {
                        ffi::sky_get_specular_cube_map_texture(
                            dst,
                            *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                        );
                    }),
                    2i32,
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture_2(
                    textures,
                    tmp_19.create(|dst| {
                        ffi::sky_get_specular_cube_map_texture(
                            dst,
                            *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                        );
                    }),
                    3i32,
                );
            }
            ffi::graphics_set_blend_func(
                graphics,
                ffi::shaders_get_program_blend_src(shaders, shader_id),
                ffi::shaders_get_program_blend_dst(shaders, shader_id),
            );
            ffi::textures_bind_texture_2(textures, graphics.add(GRAPHICS_SCREEN_DEPTH_TEX), 5i32);
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"size"));
                    }),
                    this.add(PARTICLE_INTERP_SIZE),
                );
            }
            ffi::scene_graph_bind_lights(scenegraph, shader_id);
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_21.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                    }),
                    tmp_22.put(
                        view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).len()
                            as i32,
                    ),
                );
            }
            if !(view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).is_empty()) {
                {};
                {
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_23.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                        }),
                        scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                    );
                }
                {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_24.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"reflection_capture_matrix_inverse"),
                            );
                        }),
                        scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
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
                let range2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            let mat: Ptr = ffi::object_get_transform(obj);
                            ffi::vector_push_back(light_volume_matrix, mat);
                            {
                                let tmp_25 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::vector_push_back_2(
                                    light_volume_matrix_inverse,
                                    tmp_25.create(|dst| {
                                        ffi::invert(dst, mat);
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_26.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                    }),
                    tmp_27.put(view::elements::<64>(light_volume_matrix).len() as i32),
                );
            }
            if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                {};
                {
                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_28.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                        }),
                        light_volume_matrix,
                    );
                }
                {
                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_29.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                        }),
                        light_volume_matrix_inverse,
                    );
                }
            }
            if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
                ffi::textures_bind_texture_2(textures, scenegraph.add(SCENE_GRAPH_CUBEMAPS), 19i32);
            }
            {
                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_30.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                    }),
                    tmp_31.put(ffi::light_probe_collection_shader_num_tetrahedra(
                        scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    )),
                );
            }
            {
                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                    }),
                    tmp_33.put(ffi::light_probe_collection_shader_num_light_probes(
                        scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    )),
                );
            }
            {
                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_34.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_BOUNDS),
                );
            }
            {
                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_35.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"grid_bounds_max"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_BOUNDS)
                        .wrapping_add(12),
                );
            }
            {
                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_36.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS),
                );
            }
            {
                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_37.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"subdivisions_y"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS)
                        .wrapping_add(4),
                );
            }
            {
                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_38.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"subdivisions_z"));
                    }),
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS)
                        .wrapping_add(8),
                );
            }
            {
                let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int_2(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 12i32),
                    tmp_39.put(12i32),
                );
            }
            {
                let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int_2(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 11i32),
                    tmp_40.put(11i32),
                );
            }
            if *scenegraph
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
                .cast::<bool>()
                && ffi::texture_ref_valid(
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                )
            {
                ffi::textures_bind_texture_2(
                    textures,
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                    16i32,
                );
            }
        }
        // Overgrowth Online (GL 4.6 stage 2.4): a particle quad, interleaved
        // (tex coord 2, vertex 3, tangent 3, normal 3)
        let layout = ONCE_LAYOUT_2.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(
                layout,
                c_text(c"vertex_attrib"),
                0i32 as u32,
                3i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add_2(layout, c_text(c"tex_coord_attrib"), 0i32 as u32, 2i32);
            ffi::vertex_layout_add(
                layout,
                c_text(c"normal_attrib"),
                0i32 as u32,
                3i32,
                5126i32 as u32,
                0i32 as u8,
                (8i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add(
                layout,
                c_text(c"tangent_attrib"),
                0i32 as u32,
                3i32,
                5126i32 as u32,
                0i32 as u8,
                (5i32 as u64).wrapping_mul(4u64) as u32,
            );
        }
        let begin_quad_storage = std::pin::pin!(Storage::<16>::new(None));
        let begin_quad = begin_quad_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = (&raw mut graphics).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = (&raw mut shader_id).cast::<u8>();
            };
        });
        let view_storage = std::pin::pin!(Storage::<48>::new(None));
        let view = view_storage.create(|dst| {
            ffi::anonymous_namespace_particle_view(dst, cam, scenegraph);
        });
        if ffi::list_empty(this.add(PARTICLE_CONNECTED)) {
            let data_storage = std::pin::pin!(Storage::<176>::new(None));
            let data = data_storage.create(|dst| {
                zero_bytes(dst, 176);
            });
            if {
                let tmp_41 = std::pin::pin!(Storage::<36>::new(None));
                let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                !(ffi::anonymous_namespace_lich_particle_quad(
                    tmp_41.create(|dst| {
                        ffi::anonymous_namespace_particle_display(dst, this);
                    }),
                    this.add(PARTICLE_VELOCITY),
                    view,
                    tmp_42.create(|dst| {
                        ffi::anonymous_namespace_particle_style(
                            dst,
                            ffi::asset_ref_star(this.add(PARTICLE_PARTICLE_TYPE)),
                        );
                    }),
                    (draw_type as i32) == (COLOR as i32),
                    data,
                ))
            } {
                return;
            }
            static ONCE_DATA_VBO: OnceValue<64> =
                OnceValue::new(Some(ffi::drop_vbo_ring_container));
            let data_vbo = ONCE_DATA_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    176u64 as u32,
                    (((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) | (K_VBO_FRAME as i32)) as i8,
                );
            });
            ffi::vbo_ring_container_fill(data_vbo, 176u64 as u32, data);
            static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            if !ffi::vbo_container_valid(index_vbo) {
                static ONCE_INDEX: OnceValue<24> = OnceValue::new(None);
                let index = ONCE_INDEX.get(|dst| {
                    {
                        zero_bytes(dst, 24);
                        *dst.add(0).cast::<u32>() = 0i32 as u32;
                        *dst.add(4).cast::<u32>() = 1i32 as u32;
                        *dst.add(8).cast::<u32>() = 2i32 as u32;
                        *dst.add(12).cast::<u32>() = 0i32 as u32;
                        *dst.add(16).cast::<u32>() = 3i32 as u32;
                        *dst.add(20).cast::<u32>() = 2i32 as u32;
                    };
                });
                ffi::vbo_container_fill(
                    index_vbo,
                    ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                    24u64 as u32,
                    index,
                );
            }
            particle_draw_begin_quad(
                begin_quad,
                ffi::vbo_ring_container_id(data_vbo),
                ffi::vbo_ring_container_offset(data_vbo) as i64,
                ffi::vbo_container_id(index_vbo),
            );
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                ffi::vbo_container_offset(index_vbo) as Ptr,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
        }
        {
            let range1: Ptr = this.add(PARTICLE_CONNECTED);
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
                    let iter: Ptr = ffi::list_iterator_star(begin1);
                    {
                        // Use creation order for reciprocal links. Pointer order changes with
                        // the allocator and can even hide a one-way connection altogether.
                        if {
                            let tmp_43 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_44 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                            (*this.add(PARTICLE_ID).cast::<u32>()
                                < *((*iter.cast::<Ptr>()).add(PARTICLE_ID)).cast::<u32>())
                                || ffi::std_equal(
                                    tmp_46.create(|dst| {
                                        ffi::std_find(
                                            dst,
                                            tmp_43.create(|dst| {
                                                ffi::list_begin(
                                                    dst,
                                                    (*iter.cast::<Ptr>()).add(PARTICLE_CONNECTED),
                                                );
                                            }),
                                            tmp_44.create(|dst| {
                                                ffi::list_end(
                                                    dst,
                                                    (*iter.cast::<Ptr>()).add(PARTICLE_CONNECTED),
                                                );
                                            }),
                                            tmp_45.put(this),
                                        );
                                    }),
                                    tmp_47.create(|dst| {
                                        ffi::list_end(
                                            dst,
                                            (*iter.cast::<Ptr>()).add(PARTICLE_CONNECTED),
                                        );
                                    }),
                                )
                        } {
                            let data_2_storage = std::pin::pin!(Storage::<176>::new(None));
                            let data_2 = data_2_storage.create(|dst| {
                                zero_bytes(dst, 176);
                            });
                            if !(ffi::anonymous_namespace_lich_particle_ribbon(
                                this.add(PARTICLE_INTERP_POSITION),
                                (*iter.cast::<Ptr>()).add(PARTICLE_INTERP_POSITION),
                                *this.add(PARTICLE_INTERP_SIZE).cast::<f32>(),
                                view,
                                (draw_type as i32) == (COLOR as i32),
                                data_2,
                            )) {
                                return;
                            }
                            static ONCE_DATA_VBO_2: OnceValue<20> =
                                OnceValue::new(Some(ffi::drop_vbo_container));
                            let data_vbo_2 = ONCE_DATA_VBO_2.get(|dst| {
                                ffi::init_vbo_container(dst);
                            });
                            ffi::vbo_container_fill(
                                data_vbo_2,
                                ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                                176u64 as u32,
                                data_2,
                            );
                            static ONCE_INDEX_VBO_2: OnceValue<20> =
                                OnceValue::new(Some(ffi::drop_vbo_container));
                            let index_vbo_2 = ONCE_INDEX_VBO_2.get(|dst| {
                                ffi::init_vbo_container(dst);
                            });
                            if !ffi::vbo_container_valid(index_vbo_2) {
                                static ONCE_INDEX_2: OnceValue<24> = OnceValue::new(None);
                                let index_2 = ONCE_INDEX_2.get(|dst| {
                                    {
                                        zero_bytes(dst, 24);
                                        *dst.add(0).cast::<u32>() = 0i32 as u32;
                                        *dst.add(4).cast::<u32>() = 1i32 as u32;
                                        *dst.add(8).cast::<u32>() = 2i32 as u32;
                                        *dst.add(12).cast::<u32>() = 0i32 as u32;
                                        *dst.add(16).cast::<u32>() = 3i32 as u32;
                                        *dst.add(20).cast::<u32>() = 2i32 as u32;
                                    };
                                });
                                ffi::vbo_container_fill(
                                    index_vbo_2,
                                    ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                                    24u64 as u32,
                                    index_2,
                                );
                            }
                            particle_draw_begin_quad(
                                begin_quad,
                                ffi::vbo_container_id(data_vbo_2),
                                0i32 as i64,
                                ffi::vbo_container_id(index_vbo_2),
                            );
                            ffi::graphics_draw_elements(
                                graphics,
                                4i32 as u32,
                                6i32 as u32,
                                5125i32 as u32,
                                NULL,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                            ffi::graphics_reset_vertex_attrib_arrays(graphics);
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn particle_draw_begin_quad(
    environment: Ptr,
    buffer: u32,
    offset: i64,
    element_buffer: u32,
) {
    unsafe {
        let graphics = *environment.add(0).cast::<Ptr>();
        let shader_id = *environment.add(8).cast::<Ptr>();
        {
            let k_stride: i32 = (11i32 as u64).wrapping_mul(4u64) as i32;
            let buffers_storage = std::pin::pin!(Storage::<16>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<u32>() = buffer;
                    *dst.add(4).cast::<u32>() = buffer;
                    *dst.add(8).cast::<u32>() = buffer;
                    *dst.add(12).cast::<u32>() = buffer;
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<32>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<i64>() = offset;
                    *dst.add(8).cast::<i64>() = offset;
                    *dst.add(16).cast::<i64>() = offset;
                    *dst.add(24).cast::<i64>() = offset;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<16>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i32>() = k_stride;
                    *dst.add(4).cast::<i32>() = k_stride;
                    *dst.add(8).cast::<i32>() = k_stride;
                    *dst.add(12).cast::<i32>() = k_stride;
                };
            });
            ffi::graphics_begin_vertex_layout(
                *graphics.cast::<Ptr>(),
                ONCE_LAYOUT_2.get(|_| unreachable!()),
                *shader_id.cast::<i32>(),
                15i32 as u32,
                buffers,
                offsets,
                strides,
                element_buffer,
            );
        }
    }
}

// Particle::Update

// Update particle
pub(crate) unsafe extern "C" fn particle_update(
    this: Ptr,
    scenegraph: Ptr,
    timestep: f32,
    curr_game_time: f32,
) {
    unsafe {
        ffi::particle_step(this, scenegraph, timestep, curr_game_time);
        ffi::particle_apply_hits(this, scenegraph);
    }
}

// Particle::Step

// (Overgrowth Online, perf B4: see particles.h. Nothing here may touch another particle, the
// scene's objects, assets or sounds: it runs on the job system's workers)
pub(crate) unsafe extern "C" fn particle_step(
    this: Ptr,
    scenegraph: Ptr,
    timestep: f32,
    curr_game_time: f32,
) {
    unsafe {
        let a: Ptr = ffi::asset_ref_star(this.add(PARTICLE_PARTICLE_TYPE));
        let dynamics_storage = std::pin::pin!(Storage::<40>::new(None));
        let dynamics = dynamics_storage.create(|dst| {
            {
                zero_bytes(dst, 40);
                *dst.add(LICH_DYNAMICS_INERTIA).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_INERTIA).cast::<f32>();
                *dst.add(LICH_DYNAMICS_GRAVITY).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_GRAVITY).cast::<f32>();
                *dst.add(LICH_DYNAMICS_WIND).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_WIND).cast::<f32>();
                *dst.add(LICH_DYNAMICS_SIZE_DECAY).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_SIZE_DECAY_RATE).cast::<f32>();
                *dst.add(LICH_DYNAMICS_OPACITY_DECAY).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_OPACITY_DECAY_RATE).cast::<f32>();
                *dst.add(LICH_DYNAMICS_RAMP).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_OPACITY_RAMP_TIME).cast::<f32>();
                *dst.add(LICH_DYNAMICS_EXPANSION).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_QE_SPEED).cast::<f32>();
                *dst.add(LICH_DYNAMICS_DISPERSION).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_QD_MULT).cast::<f32>();
                *dst.add(LICH_DYNAMICS_EXPAND).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_QUADRATIC_EXPANSION).cast::<bool>();
                *dst.add(LICH_DYNAMICS_DISPERSE).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_QUADRATIC_DISPERSION).cast::<bool>();
                *dst.add(LICH_DYNAMICS_COLLISION).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_COLLISION).cast::<bool>();
                *dst.add(LICH_DYNAMICS_CHARACTERS).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_CHARACTER_COLLIDE).cast::<bool>();
                *dst.add(LICH_DYNAMICS_DESTROY).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_COLLISION_DESTROY).cast::<bool>();
            };
        });
        let sample_storage = std::pin::pin!(Storage::<36>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::anonymous_namespace_particle_now(dst, this);
        });
        let state_storage = std::pin::pin!(Storage::<104>::new(None));
        let state = state_storage.create(|dst| {
            {
                zero_bytes(dst, 104);
                copy_bytes(sample, dst.add(LICH_PARTICLE_STATE_CURRENT), 36);
                copy_bytes(sample, dst.add(LICH_PARTICLE_STATE_PREVIOUS), 36);
                copy_bytes(
                    this.add(PARTICLE_VELOCITY),
                    dst.add(LICH_PARTICLE_STATE_VELOCITY),
                    12,
                );
                *dst.add(LICH_PARTICLE_STATE_AGE).cast::<f32>() =
                    *this.add(PARTICLE_ALIVE_TIME).cast::<f32>();
                *dst.add(LICH_PARTICLE_STATE_SPIN).cast::<f32>() =
                    *this.add(PARTICLE_ROTATE_SPEED).cast::<f32>();
                *dst.add(LICH_PARTICLE_STATE_INITIAL_SIZE).cast::<f32>() =
                    *this.add(PARTICLE_INITIAL_SIZE).cast::<f32>();
                *dst.add(LICH_PARTICLE_STATE_INITIAL_OPACITY).cast::<f32>() =
                    *this.add(PARTICLE_INITIAL_OPACITY).cast::<f32>();
                *dst.add(LICH_PARTICLE_STATE_COLLIDED).cast::<bool>() =
                    *this.add(PARTICLE_COLLIDED).cast::<bool>();
            };
        });
        let mut ended: bool = false;
        if ffi::animation_effect_reader_valid(this.add(PARTICLE_AE_READER)) {
            ffi::animation_effect_reader_update(this.add(PARTICLE_AE_READER), timestep);
            ended = ffi::animation_effect_reader_done(this.add(PARTICLE_AE_READER));
        }
        let hit_storage = std::pin::pin!(Storage::<32>::new(None));
        let hit = hit_storage.create(|dst| {
            ffi::init_lich_particle_hit(dst);
        });
        ffi::anonymous_namespace_lich_particle_step(
            state,
            dynamics,
            ffi::physics_instance().add(PHYSICS_GRAVITY),
            timestep,
            curr_game_time,
            ended,
            hit,
            scenegraph,
            crate::graphics::particles::anonymous_namespace_particle_wind as *const () as Ptr,
            self::anonymous_namespace_particle_ray as *const () as Ptr,
        );
        ffi::anonymous_namespace_set_particle(this, state);
        *this.add(PARTICLE_HIT_KIND).cast::<u8>() = *hit.add(LICH_PARTICLE_HIT_KIND).cast::<u8>();
        if (*this.add(PARTICLE_HIT_KIND).cast::<u8>() as i32) != (K_HIT_NONE as i32) {
            *this.add(PARTICLE_HIT_FIRST).cast::<bool>() =
                *hit.add(LICH_PARTICLE_HIT_FIRST).cast::<bool>();
            if (*this.add(PARTICLE_HIT_KIND).cast::<u8>() as i32) == (K_HIT_CHARACTER as i32) {
                *this.add(PARTICLE_HIT_CHAR).cast::<i32>() =
                    *hit.add(LICH_PARTICLE_HIT_CHARACTER).cast::<i32>();
            }
            view::Components::<3>::load(hit.add(LICH_PARTICLE_HIT_POINT))
                .store(this.add(PARTICLE_HIT_POINT));
            view::Components::<3>::load(hit.add(LICH_PARTICLE_HIT_NORMAL))
                .store(this.add(PARTICLE_HIT_NORMAL));
        }
    }
}

// Particle::ApplyHits

// (Overgrowth Online, perf B4: the main thread's part. The connected particle's position is read
// here, after every particle has moved: before, it depended on the two's order in the list)
pub(crate) unsafe extern "C" fn particle_apply_hits(this: Ptr, scenegraph: Ptr) {
    unsafe {
        if !(ffi::list_empty(this.add(PARTICLE_CONNECTED))) {
            *this.add(PARTICLE_HAS_LAST_CONNECTED).cast::<bool>() = true;
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<3>::load(
                    (*(ffi::list_iterator_star(tmp.create(|dst| {
                        ffi::list_begin(dst, this.add(PARTICLE_CONNECTED));
                    })))
                    .cast::<Ptr>())
                    .add(PARTICLE_POSITION),
                )
                .store(this.add(PARTICLE_LAST_CONNECTED_POS));
            }
        }
        if ((*this.add(PARTICLE_HIT_KIND).cast::<u8>() as i32) != (K_HIT_NONE as i32))
            && *this.add(PARTICLE_HIT_FIRST).cast::<bool>()
        {
            let point_storage = std::pin::pin!(Storage::<12>::new(None));
            let point = point_storage.create(|dst| {
                copy_bytes(this.add(PARTICLE_HIT_POINT), dst, 12);
            });
            let normal_storage = std::pin::pin!(Storage::<12>::new(None));
            let normal = normal_storage.create(|dst| {
                copy_bytes(this.add(PARTICLE_HIT_NORMAL), dst, 12);
            });
            let char_id: i32 = *this.add(PARTICLE_HIT_CHAR).cast::<i32>();
            if (*this.add(PARTICLE_HIT_KIND).cast::<u8>() as i32) == (K_HIT_SURFACE as i32) {
                if !(view::characters(
                    (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                        .add(PARTICLE_TYPE_COLLISION_DECAL),
                )
                .is_empty())
                {
                    let _p627 = crate::graphics::frame_timers::zone(c"Particle decal");
                    // Create decal at collision point
                    let desc_list_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                    let desc_list = desc_list_storage.create(|dst| {
                        ffi::init_vector_3(dst);
                    });
                    let file_type_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let file_type = file_type_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    let source_storage = std::pin::pin!(Storage::<4108>::new(None));
                    let source = source_storage.create(|dst| {
                        ffi::init_path(dst);
                    });
                    ffi::actors_editor_load_entities_from_file(
                        (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                            .add(PARTICLE_TYPE_COLLISION_DECAL),
                        desc_list,
                        file_type,
                        source,
                    );
                    let obj: Ptr = ffi::create_object_from_desc(
                        view::elements::<48>(desc_list).get(0i32 as u64),
                    );
                    if !obj.is_null() {
                        *obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() =
                            *obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() & !(CAN_SELECT as i32);
                        let rot_storage = std::pin::pin!(Storage::<16>::new(None));
                        let rot = rot_storage.create(|dst| {
                            ffi::init_quaternion(dst);
                        });
                        ffi::anonymous_namespace_lich_particle_normal(normal, rot);
                        ffi::object_set_rotation(obj, rot);
                        let mult: f32 = *((ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                            .add(PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT))
                        .cast::<f32>();
                        if *this.add(PARTICLE_HAS_LAST_CONNECTED).cast::<bool>() {
                            let center_storage = std::pin::pin!(Storage::<12>::new(None));
                            let center = center_storage.create(|dst| {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                            let scale_storage = std::pin::pin!(Storage::<12>::new(None));
                            let scale = scale_storage.create(|dst| {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                            ffi::anonymous_namespace_lich_particle_decal(
                                this.add(PARTICLE_POSITION),
                                this.add(PARTICLE_LAST_CONNECTED_POS),
                                normal,
                                *this.add(PARTICLE_SIZE).cast::<f32>(),
                                mult,
                                center,
                                scale,
                                rot,
                            );
                            ffi::object_set_translation(obj, center);
                            ffi::object_set_scale(obj, scale);
                            ffi::object_set_rotation(obj, rot);
                        } else {
                            ffi::object_set_translation(obj, point);
                            ffi::anonymous_namespace_lich_particle_spin(
                                ffi::object_get_rotation(obj),
                                ffi::ranged_random_float(0.0f32, std::f32::consts::PI * 2.0f32),
                                rot,
                            );
                            ffi::object_set_rotation(obj, rot);
                            {
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::object_set_scale(
                                    obj,
                                    tmp_2.create(|dst| {
                                        (view::Components::<3>::splat(
                                            *this.add(PARTICLE_SIZE).cast::<f32>() * mult,
                                        ))
                                        .store(dst);
                                    }),
                                );
                            }
                        }
                        *obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                        *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                        let dec: Ptr = obj;
                        if *((ffi::asset_ref_get_3(dec.add(DECAL_OBJECT_DECAL_FILE_REF)))
                            .add(DECAL_FILE_SPECIAL_TYPE))
                        .cast::<i32>()
                            == 2i32
                        {
                            // Only blood decals should use user specified color tint
                            let blood_color_storage = std::pin::pin!(Storage::<12>::new(None));
                            let blood_color = blood_color_storage.create(|dst| {
                                copy_bytes(
                                    ffi::graphics_config_blood_color(
                                        ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                    ),
                                    dst,
                                    12,
                                );
                            });
                            view::Components::<3>::load(blood_color).store(
                                dec.add(DECAL_OBJECT_COLOR_TINT_COMPONENT)
                                    .add(COLOR_TINT_COMPONENT_TINT),
                            );
                        }
                        if ffi::scene_graph_add_dynamic_decal(scenegraph, dec) {
                        } else {
                            ffi::delete_decal_object(dec);
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"particles.cpp", 668)
                                .bytes(b"Failed at loading object for particle system.")
                                .newline();
                        }
                    }
                }
                if !(view::characters(
                    (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                        .add(PARTICLE_TYPE_COLLISION_EVENT),
                )
                .is_empty())
                {
                    let _p680 = crate::graphics::frame_timers::zone(c"Particle sound");
                    let me: Ptr = ffi::scene_graph_get_material_event(
                        scenegraph,
                        (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                            .add(PARTICLE_TYPE_COLLISION_EVENT),
                        point,
                    );
                    if !me.is_null()
                        && !(view::characters(me.add(MATERIAL_EVENT_SOUNDGROUP)).is_empty())
                    {
                        let sgr_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                        let sgr = sgr_storage.create(|dst| {
                            ffi::asset_manager_load_sync_2(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                me.add(MATERIAL_EVENT_SOUNDGROUP),
                            );
                        });
                        let sgpi_storage = std::pin::pin!(Storage::<208>::new(Some(
                            ffi::drop_sound_group_play_info
                        )));
                        let sgpi = sgpi_storage.create(|dst| {
                            ffi::init_sound_group_play_info(dst, ffi::asset_ref_star_2(sgr), point);
                        });
                        *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() =
                            ffi::anonymous_namespace_lich_particle_gain(
                                this.add(PARTICLE_VELOCITY),
                                *this.add(PARTICLE_SIZE).cast::<f32>(),
                            );
                        *sgpi.add(SOUND_GROUP_PLAY_INFO_PRIORITY).cast::<u8>() =
                            SOUND_PRIORITY_LOW as u8;
                        let mut handle: u64 = ffi::threaded_sound_create_handle(
                            ffi::engine_get_sound(ffi::engine_instance()),
                            c_text(c"ApplyHits"),
                        );
                        ffi::threaded_sound_play_group(
                            ffi::engine_get_sound(ffi::engine_instance()),
                            (&raw mut handle).cast::<u8>(),
                            sgpi,
                        );
                    }
                }
            } else {
                if !(view::characters(
                    (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                        .add(PARTICLE_TYPE_COLLISION_EVENT),
                )
                .is_empty())
                {
                    let _p694 = crate::graphics::frame_timers::zone(c"Particle sound");
                    let o: Ptr = ffi::scene_graph_get_object_from_id(scenegraph, char_id);
                    let me_2: Ptr = ffi::object_get_material_event(
                        o,
                        (ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                            .add(PARTICLE_TYPE_COLLISION_EVENT),
                        point,
                    );
                    if !(view::characters(me_2.add(MATERIAL_EVENT_SOUNDGROUP)).is_empty()) {
                        let sgr_2_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                        let sgr_2 = sgr_2_storage.create(|dst| {
                            ffi::asset_manager_load_sync_2(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                me_2.add(MATERIAL_EVENT_SOUNDGROUP),
                            );
                        });
                        let sgpi_2_storage = std::pin::pin!(Storage::<208>::new(Some(
                            ffi::drop_sound_group_play_info
                        )));
                        let sgpi_2 = sgpi_2_storage.create(|dst| {
                            ffi::init_sound_group_play_info(
                                dst,
                                ffi::asset_ref_star_2(sgr_2),
                                point,
                            );
                        });
                        *sgpi_2.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() =
                            ffi::anonymous_namespace_lich_particle_gain(
                                this.add(PARTICLE_VELOCITY),
                                *this.add(PARTICLE_SIZE).cast::<f32>(),
                            );
                        *sgpi_2.add(SOUND_GROUP_PLAY_INFO_PRIORITY).cast::<u8>() =
                            SOUND_PRIORITY_LOW as u8;
                        let mut handle_2: u64 = ffi::threaded_sound_create_handle(
                            ffi::engine_get_sound(ffi::engine_instance()),
                            c_text(c"ApplyHits"),
                        );
                        ffi::threaded_sound_play_group(
                            ffi::engine_get_sound(ffi::engine_instance()),
                            (&raw mut handle_2).cast::<u8>(),
                            sgpi_2,
                        );
                    }
                }
                if *((ffi::asset_ref_get_2(this.add(PARTICLE_PARTICLE_TYPE)))
                    .add(PARTICLE_TYPE_CHARACTER_ADD_BLOOD))
                .cast::<bool>()
                {
                    let _p708 = crate::graphics::frame_timers::zone(c"Particle blood");
                    let mo: Ptr = ffi::scene_graph_get_object_from_id(scenegraph, char_id);
                    ffi::rigged_object_add_blood_at_point(
                        ffi::movement_object_rigged_object(mo),
                        point,
                    );
                }
            }
        }
        *this.add(PARTICLE_HIT_KIND).cast::<u8>() = K_HIT_NONE;
    }
}

static ONCE_LAYOUT_3: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout)); // ParticleSystem::Draw

// Draw all particles
pub(crate) unsafe extern "C" fn particle_system_draw(this: Ptr, scenegraph: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_particle_system_draw().cast::<bool>() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        if !(view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).is_empty())
            && !(*graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>())
        {
            let cam: Ptr = ffi::active_cameras_get();
            let mut block_buffer_memory = vec![0u32; ((16384i32 as u64) as usize).div_ceil(4)];
            let block_buffer: Ptr = block_buffer_memory.as_mut_ptr().cast();
            let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
            let gl_state = gl_state_storage.create(|dst| {
                ffi::init_gl_state(dst);
            });
            *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
            *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
            *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
            *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
            ffi::graphics_set_gl_state(graphics, gl_state);
            ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), false);
            let viewport_dims_storage = std::pin::pin!(Storage::<8>::new(None));
            let viewport_dims = viewport_dims_storage.create(|dst| {
                (view::Components::<2>::splat(0.0)).store(dst);
            });
            {
                let mut i: i32 = 0i32;
                while i < 2i32 {
                    {
                        *(viewport_dims.wrapping_offset((i as isize).wrapping_mul(4)))
                            .cast::<f32>() = *(array_element::<4>(
                            graphics.add(GRAPHICS_VIEWPORT_DIM),
                            i.wrapping_add(2i32) as isize,
                        ))
                        .cast::<i32>() as f32;
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            static ONCE_SHADOW_MATRIX: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector));
            let shadow_matrix = ONCE_SHADOW_MATRIX.get(|dst| {
                ffi::init_vector(dst);
            });
            ffi::vector_resize(shadow_matrix, 4i32 as u64);
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 4i32 {
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                view::elements::<64>(shadow_matrix).get(i_2 as u64),
                                tmp.create(|dst| {
                                    ffi::mat4_star(
                                        dst,
                                        cam.add(CAMERA_BIAS_MATRIX),
                                        array_element::<64>(
                                            graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                                            i_2 as isize,
                                        ),
                                    );
                                }),
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            static ONCE_TEMP_SHADOW_MATRIX: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector));
            let temp_shadow_matrix = ONCE_TEMP_SHADOW_MATRIX.get(|dst| {
                ffi::init_vector(dst);
            });
            ffi::vector_assign(temp_shadow_matrix, shadow_matrix);
            if *ffi::global_g_simple_shadows().cast::<bool>()
                || !(*ffi::global_g_level_shadows().cast::<bool>())
            {
                {
                    let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        view::elements::<64>(temp_shadow_matrix).get(3i32 as u64),
                        tmp_2.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                cam.add(CAMERA_BIAS_MATRIX),
                                graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                            );
                        }),
                    );
                }
            }
            let interp: f32 = ffi::timer_get_interp_weight(ffi::global_game_timer());
            let camera_position_storage = std::pin::pin!(Storage::<12>::new(None));
            let camera_position = camera_position_storage.create(|dst| {
                ffi::camera_get_pos(cam).store(dst);
            });
            // Keep view-dependent sorting out of the next Step/ApplyHits pass.
            let draw_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let draw_list = draw_list_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            ffi::vector_reserve(
                draw_list,
                view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).len(),
            );
            {
                let range2: Ptr = this.add(PARTICLE_SYSTEM_PARTICLES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let particle: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            let p: Ptr = particle;
                            let display_storage = std::pin::pin!(Storage::<36>::new(None));
                            let display = display_storage.create(|dst| {
                                ffi::init_lich_particle_sample(dst);
                            });
                            {
                                let tmp_3 = std::pin::pin!(Storage::<36>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<36>::new(None));
                                *p.add(PARTICLE_CAM_DIST).cast::<f32>() =
                                    ffi::anonymous_namespace_lich_particle_interpolate(
                                        tmp_3.create(|dst| {
                                            {
                                                zero_bytes(dst, 36);
                                                copy_bytes(
                                                    p.add(PARTICLE_OLD_POSITION),
                                                    dst.add(LICH_PARTICLE_SAMPLE_POS),
                                                    12,
                                                );
                                                *dst.add(LICH_PARTICLE_SAMPLE_SIZE).cast::<f32>() =
                                                    *p.add(PARTICLE_OLD_SIZE).cast::<f32>();
                                                copy_bytes(
                                                    p.add(PARTICLE_OLD_COLOR),
                                                    dst.add(LICH_PARTICLE_SAMPLE_COLOR),
                                                    16,
                                                );
                                                *dst.add(LICH_PARTICLE_SAMPLE_ROTATION)
                                                    .cast::<f32>() =
                                                    *p.add(PARTICLE_OLD_ROTATION).cast::<f32>();
                                            };
                                        }),
                                        tmp_4.create(|dst| {
                                            ffi::anonymous_namespace_particle_now(dst, p);
                                        }),
                                        interp,
                                        camera_position,
                                        display,
                                    );
                            }
                            view::Components::<3>::load(display.add(LICH_PARTICLE_SAMPLE_POS))
                                .store(p.add(PARTICLE_INTERP_POSITION));
                            *p.add(PARTICLE_INTERP_ROTATION).cast::<f32>() =
                                *display.add(LICH_PARTICLE_SAMPLE_ROTATION).cast::<f32>();
                            *p.add(PARTICLE_INTERP_SIZE).cast::<f32>() =
                                *display.add(LICH_PARTICLE_SAMPLE_SIZE).cast::<f32>();
                            view::Components::<4>::load(display.add(LICH_PARTICLE_SAMPLE_COLOR))
                                .store(p.add(PARTICLE_INTERP_COLOR));
                            {
                                let tmp_5 = std::pin::pin!(Storage::<24>::new(None));
                                ffi::vector_push_back_3(
                                    draw_list,
                                    tmp_5.create(|dst| {
                                        {
                                            zero_bytes(dst, 24);
                                            *dst.add(LICH_PARTICLE_DRAW_ASSET).cast::<i32>() =
                                                *((ffi::asset_ref_get_2(
                                                    p.add(PARTICLE_PARTICLE_TYPE),
                                                ))
                                                .add(ASSET_ASSET_ID))
                                                .cast::<i32>();
                                            *dst.add(LICH_PARTICLE_DRAW_ID).cast::<u32>() =
                                                *p.add(PARTICLE_ID).cast::<u32>();
                                            *dst.add(LICH_PARTICLE_DRAW_DISTANCE).cast::<f32>() =
                                                *p.add(PARTICLE_CAM_DIST).cast::<f32>();
                                            *dst.add(LICH_PARTICLE_DRAW_PTR).cast::<Ptr>() =
                                                particle;
                                        };
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            ffi::anonymous_namespace_lich_particle_sort(
                view::elements::<24>(draw_list).first,
                view::elements::<24>(draw_list).len(),
            );
            let proj_view_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
            let proj_view_matrix = {
                let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
                proj_view_matrix_storage.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_6.create(|dst| {
                            ffi::camera_get_proj_matrix(dst, cam);
                        }),
                        tmp_7.create(|dst| {
                            ffi::camera_get_view_matrix(dst, cam);
                        }),
                    );
                })
            };
            let curr_type_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            let curr_type = curr_type_storage.create(|dst| {
                ffi::init_asset_ref(
                    dst,
                    (ffi::lich_particle_draw_get(view::elements::<24>(draw_list).get(0i32 as u64)))
                        .add(PARTICLE_PARTICLE_TYPE),
                );
            });
            let mut unconnected: bool = ffi::list_empty(
                (ffi::lich_particle_draw_get(view::elements::<24>(draw_list).get(0i32 as u64)))
                    .add(PARTICLE_CONNECTED),
            );
            let mut start: u32 = 0i32 as u32;
            {
                let mut i_3: u32 = 0i32 as u32;
                let len: u32 = view::elements::<24>(draw_list).len() as u32;
                while i_3 <= len {
                    {
                        if (((i_3 as u64) == view::elements::<24>(draw_list).len())
                            || ffi::asset_ref_different(
                                (ffi::lich_particle_draw_get(
                                    view::elements::<24>(draw_list).get(i_3 as u64),
                                ))
                                .add(PARTICLE_PARTICLE_TYPE),
                                curr_type,
                            ))
                            || ((ffi::list_empty(
                                (ffi::lich_particle_draw_get(
                                    view::elements::<24>(draw_list).get(i_3 as u64),
                                ))
                                .add(PARTICLE_CONNECTED),
                            ) as i32)
                                != (unconnected as i32))
                        {
                            let particle_type_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                            let particle_type = particle_type_storage.create(|dst| {
                                ffi::init_asset_ref(
                                    dst,
                                    (ffi::lich_particle_draw_get(
                                        view::elements::<24>(draw_list)
                                            .get(i_3.wrapping_sub(1i32 as u32) as u64),
                                    ))
                                    .add(PARTICLE_PARTICLE_TYPE),
                                );
                            });
                            if !(ffi::asset_ref_valid(
                                ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_COLOR_MAP),
                            )) || !(ffi::list_empty(
                                (ffi::lich_particle_draw_get(
                                    view::elements::<24>(draw_list)
                                        .get(i_3.wrapping_sub(1i32 as u32) as u64),
                                ))
                                .add(PARTICLE_CONNECTED),
                            )) {
                                {
                                    let mut index: u32 = start;
                                    while index < i_3 {
                                        {
                                            ffi::particle_draw(
                                                ffi::lich_particle_draw_get(
                                                    view::elements::<24>(draw_list)
                                                        .get(index as u64),
                                                ),
                                                scenegraph,
                                                COLOR,
                                                proj_view_matrix,
                                            );
                                        }
                                        index = index.wrapping_add(1u32);
                                    }
                                }
                            } else {
                                let graphics_2: Ptr = ffi::graphics_instance();
                                let shaders: Ptr = ffi::shaders_instance();
                                let cam_2: Ptr = ffi::active_cameras_get();
                                let textures: Ptr = ffi::textures_instance();
                                let mut shader_id: i32 = 0i32;
                                {
                                    // Get shader id with flags
                                    let shader_name_storage =
                                        std::pin::pin!(Storage::<512>::new(None));
                                    let shader_name = shader_name_storage.zeroed();
                                    ffi::format_string_2(
                                        shader_name,
                                        512i32,
                                        c_text(c"%s #INSTANCED %s"),
                                        ffi::asset_ref_get_2(particle_type)
                                            .add(PARTICLE_TYPE_SHADER_NAME),
                                        *ffi::global_global_shader_suffix().cast::<Ptr>(),
                                    );
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        shader_id = ffi::shaders_return_program(
                                            shaders,
                                            tmp_8.create(|dst| {
                                                ffi::init_basic_string(dst, shader_name);
                                            }),
                                        );
                                    }
                                }
                                ffi::shaders_set_program(shaders, shader_id);
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::shaders_set_uniform_mat4(
                                        shaders,
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"mvp"));
                                        }),
                                        ffi::mat4_as_const_float(proj_view_matrix),
                                    );
                                }
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::shaders_set_uniform_float(
                                        shaders,
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"time"));
                                        }),
                                        tmp_11.put(ffi::timer_get_render_time(
                                            ffi::global_game_timer(),
                                        )),
                                    );
                                }
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::shaders_set_uniform_float(
                                        shaders,
                                        tmp_12.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"haze_mult"));
                                        }),
                                        scenegraph.add(SCENE_GRAPH_HAZE_MULT),
                                    );
                                }
                                {
                                    {
                                        let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_mat4_array(
                                            shaders,
                                            tmp_13.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"shadow_matrix"),
                                                );
                                            }),
                                            temp_shadow_matrix,
                                        );
                                    }
                                }
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::shaders_set_uniform_vec3(
                                        shaders,
                                        tmp_14.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"ws_light"));
                                        }),
                                        scenegraph
                                            .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                            .add(SCENE_LIGHT_POS),
                                    );
                                }
                                {
                                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4(
                                        shaders,
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"primary_light_color"),
                                            );
                                        }),
                                        tmp_16.create(|dst| {
                                            ({
                                                let v = view::Components::<3>::load(
                                                    scenegraph
                                                        .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                                        .add(SCENE_LIGHT_COLOR),
                                                )
                                                .0;
                                                view::Components::<4>([
                                                    v[0],
                                                    v[1],
                                                    v[2],
                                                    *scenegraph
                                                        .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                                        .add(SCENE_LIGHT_INTENSITY)
                                                        .cast::<f32>(),
                                                ])
                                            })
                                            .store(dst);
                                        }),
                                    );
                                }
                                {
                                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::shaders_set_uniform_vec3(
                                        shaders,
                                        tmp_17.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"cam_pos"));
                                        }),
                                        tmp_18.create(|dst| {
                                            ffi::camera_get_pos(cam_2).store(dst);
                                        }),
                                    );
                                }
                                {
                                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::shaders_set_uniform_vec2(
                                        shaders,
                                        tmp_19.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"viewport_dims"));
                                        }),
                                        viewport_dims,
                                    );
                                }
                                ffi::scene_graph_bind_lights(scenegraph, shader_id);
                                if ffi::light_probe_collection_shader_num_light_probes(
                                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                ) == 0i32
                                {
                                    {
                                        let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_20.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"light_volume_num"),
                                                );
                                            }),
                                            tmp_21.put(0i32),
                                        );
                                    }
                                    {
                                        let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_22.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"num_tetrahedra"),
                                                );
                                            }),
                                            tmp_23.put(0i32),
                                        );
                                    }
                                    {
                                        let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_24.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"num_light_probes"),
                                                );
                                            }),
                                            tmp_25.put(0i32),
                                        );
                                    }
                                } else {
                                    let light_volume_matrix_storage =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                    let light_volume_matrix =
                                        light_volume_matrix_storage.create(|dst| {
                                            ffi::init_vector(dst);
                                        });
                                    let light_volume_matrix_inverse_storage =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                    let light_volume_matrix_inverse =
                                        light_volume_matrix_inverse_storage.create(|dst| {
                                            ffi::init_vector(dst);
                                        });
                                    {
                                        let range6: Ptr =
                                            scenegraph.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
                                        let begin6_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin6 = begin6_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(range6).first,
                                            );
                                        });
                                        let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end6 = end6_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(range6).last,
                                            );
                                        });
                                        while view::cursor(begin6) != view::cursor(end6) {
                                            {
                                                let obj: Ptr = *view::cursor(begin6).cast::<Ptr>();
                                                {
                                                    let mat: Ptr = ffi::object_get_transform(obj);
                                                    ffi::vector_push_back(light_volume_matrix, mat);
                                                    {
                                                        let tmp_26 = std::pin::pin!(
                                                            Storage::<64>::new(None)
                                                        );
                                                        ffi::vector_push_back_2(
                                                            light_volume_matrix_inverse,
                                                            tmp_26.create(|dst| {
                                                                ffi::invert(dst, mat);
                                                            }),
                                                        );
                                                    }
                                                }
                                            }
                                            view::advance_cursor(begin6, 8);
                                        }
                                    }
                                    {
                                        let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_27.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"light_volume_num"),
                                                );
                                            }),
                                            tmp_28.put(
                                                view::elements::<64>(light_volume_matrix).len()
                                                    as i32,
                                            ),
                                        );
                                    }
                                    if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                                        {};
                                        {
                                            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::shaders_set_uniform_mat4_array(
                                                shaders,
                                                tmp_29.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"light_volume_matrix"),
                                                    );
                                                }),
                                                light_volume_matrix,
                                            );
                                        }
                                        {
                                            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::shaders_set_uniform_mat4_array(
                                                shaders,
                                                tmp_30.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"light_volume_matrix_inverse"),
                                                    );
                                                }),
                                                light_volume_matrix_inverse,
                                            );
                                        }
                                    }
                                    {
                                        let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_31.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"num_tetrahedra"),
                                                );
                                            }),
                                            tmp_32.put(
                                                ffi::light_probe_collection_shader_num_tetrahedra(
                                                    scenegraph
                                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                                ),
                                            ),
                                        );
                                    }
                                    {
                                        let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_33.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"num_light_probes"),
                                                );
                                            }),
                                            tmp_34.put(
                                                ffi::light_probe_collection_shader_num_light_probes(
                                                    scenegraph
                                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                                ),
                                            ),
                                        );
                                    }
                                    {
                                        let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_vec3(
                                            shaders,
                                            tmp_35.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"grid_bounds_min"),
                                                );
                                            }),
                                            scenegraph
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                                .add(GRID_LOOKUP_BOUNDS),
                                        );
                                    }
                                    {
                                        let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_vec3(
                                            shaders,
                                            tmp_36.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"grid_bounds_max"),
                                                );
                                            }),
                                            scenegraph
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                                .add(GRID_LOOKUP_BOUNDS)
                                                .wrapping_add(12),
                                        );
                                    }
                                    {
                                        let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_37.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"subdivisions_x"),
                                                );
                                            }),
                                            scenegraph
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                                .add(GRID_LOOKUP_SUBDIVISIONS),
                                        );
                                    }
                                    {
                                        let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_38.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"subdivisions_y"),
                                                );
                                            }),
                                            scenegraph
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                                .add(GRID_LOOKUP_SUBDIVISIONS)
                                                .wrapping_add(4),
                                        );
                                    }
                                    {
                                        let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_int(
                                            shaders,
                                            tmp_39.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"subdivisions_z"),
                                                );
                                            }),
                                            scenegraph
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                                .add(GRID_LOOKUP_SUBDIVISIONS)
                                                .wrapping_add(8),
                                        );
                                    }
                                    {
                                        let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int_2(
                                            shaders,
                                            ffi::shaders_get_tex_uniform(shaders, 12i32),
                                            tmp_40.put(12i32),
                                        );
                                    }
                                    {
                                        let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::shaders_set_uniform_int_2(
                                            shaders,
                                            ffi::shaders_get_tex_uniform(shaders, 11i32),
                                            tmp_41.put(11i32),
                                        );
                                    }
                                }
                                {
                                    let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::shaders_set_uniform_int(
                                        shaders,
                                        tmp_42.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"reflection_capture_num"),
                                            );
                                        }),
                                        tmp_43.put(
                                            view::elements::<64>(
                                                scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                                            )
                                            .len()
                                                as i32,
                                        ),
                                    );
                                }
                                if !(view::elements::<64>(
                                    scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                                )
                                .is_empty())
                                {
                                    {};
                                    {
                                        let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_mat4_array(
                                            shaders,
                                            tmp_44.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"reflection_capture_matrix"),
                                                );
                                            }),
                                            scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                                        );
                                    }
                                    {
                                        let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::shaders_set_uniform_mat4_array(
                                            shaders,
                                            tmp_45.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"reflection_capture_matrix_inverse"),
                                                );
                                            }),
                                            scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                                        );
                                    }
                                }
                                ffi::graphics_set_blend_func(
                                    graphics_2,
                                    ffi::shaders_get_program_blend_src(shaders, shader_id),
                                    ffi::shaders_get_program_blend_dst(shaders, shader_id),
                                );
                                if ffi::asset_ref_valid(
                                    ffi::asset_ref_get_2(particle_type)
                                        .add(PARTICLE_TYPE_COLOR_MAP),
                                ) {
                                    ffi::textures_bind_texture_3(
                                        textures,
                                        ffi::asset_ref_get_2(particle_type)
                                            .add(PARTICLE_TYPE_COLOR_MAP),
                                    );
                                }
                                if *ffi::global_g_simple_shadows().cast::<bool>()
                                    || !(*ffi::global_g_level_shadows().cast::<bool>())
                                {
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        graphics_2.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                                        4i32,
                                    );
                                } else {
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        graphics_2.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                                        4i32,
                                    );
                                }
                                if ffi::asset_ref_valid(
                                    ffi::asset_ref_get_2(particle_type)
                                        .add(PARTICLE_TYPE_NORMAL_MAP),
                                ) {
                                    ffi::textures_bind_texture_4(
                                        textures,
                                        ffi::asset_ref_get_2(particle_type)
                                            .add(PARTICLE_TYPE_NORMAL_MAP),
                                        1i32,
                                    );
                                }
                                {
                                    let tmp_46 = std::pin::pin!(Storage::<4>::new(Some(
                                        ffi::drop_texture_ref
                                    )));
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        tmp_46.create(|dst| {
                                            ffi::sky_get_specular_cube_map_texture(
                                                dst,
                                                *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                                            );
                                        }),
                                        2i32,
                                    );
                                }
                                {
                                    let tmp_47 = std::pin::pin!(Storage::<4>::new(Some(
                                        ffi::drop_texture_ref
                                    )));
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        tmp_47.create(|dst| {
                                            ffi::sky_get_specular_cube_map_texture(
                                                dst,
                                                *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                                            );
                                        }),
                                        3i32,
                                    );
                                }
                                ffi::textures_bind_texture_2(
                                    textures,
                                    graphics_2.add(GRAPHICS_SCREEN_DEPTH_TEX),
                                    5i32,
                                );
                                if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32)
                                    == (false as i32)
                                {
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        scenegraph.add(SCENE_GRAPH_CUBEMAPS),
                                        19i32,
                                    );
                                }
                                if *scenegraph
                                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                    .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
                                    .cast::<bool>()
                                    && ffi::texture_ref_valid(
                                        scenegraph
                                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                            .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                                    )
                                {
                                    ffi::textures_bind_texture_2(
                                        textures,
                                        scenegraph
                                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                            .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                                        16i32,
                                    );
                                }
                                let instance_block_index: i32 = ffi::shaders_get_ubo_bind_index(
                                    shaders,
                                    shader_id,
                                    c_text(c"InstanceInfo"),
                                );
                                if (instance_block_index as u32) != 4294967295u32 {
                                    let names_storage = std::pin::pin!(Storage::<32>::new(None));
                                    let names = names_storage.create(|dst| {
                                        {
                                            zero_bytes(dst, 32);
                                            *dst.add(0).cast::<Ptr>() =
                                                c_text(c"instance_color[0]");
                                            *dst.add(8).cast::<Ptr>() =
                                                c_text(c"instance_transform[0]");
                                            *dst.add(16).cast::<Ptr>() =
                                                c_text(c"InstanceInfo.instance_color[0]");
                                            *dst.add(24).cast::<Ptr>() =
                                                c_text(c"InstanceInfo.instance_transform[0]");
                                        };
                                    });
                                    let indices_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let indices = indices_storage.zeroed();
                                    {
                                        let mut i_4: i32 = 0i32;
                                        while i_4 < 2i32 {
                                            {
                                                {
                                                    let tmp_48 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    *(array_element::<4>(indices, i_4 as isize))
                                                        .cast::<u32>() =
                                                        ffi::shaders_return_shader_variable_index(
                                                            shaders,
                                                            tmp_48.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    *(array_element::<8>(
                                                                        names,
                                                                        i_4 as isize,
                                                                    ))
                                                                    .cast::<Ptr>(),
                                                                );
                                                            }),
                                                            shader_id,
                                                        )
                                                            as u32;
                                                }
                                                if *(array_element::<4>(indices, i_4 as isize))
                                                    .cast::<u32>()
                                                    == 4294967295u32
                                                {
                                                    {
                                                        let tmp_49 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        *(array_element::<4>(indices, i_4 as isize)).cast::<u32>() = ffi::shaders_return_shader_variable_index(
                                                            shaders,
                                                             tmp_49.create(|dst|{
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                     *(array_element::<8>(names, i_4.wrapping_add(2i32) as isize)).cast::<Ptr>()
                                                                );
                                                            }),
                                                             shader_id
                                                        ) as u32;
                                                    }
                                                }
                                            }
                                            i_4 = i_4.wrapping_add(1i32);
                                        }
                                    }
                                    let offset_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let offset = offset_storage.zeroed();
                                    {
                                        let mut i_5: i32 = 0i32;
                                        while i_5 < 2i32 {
                                            {
                                                if *(array_element::<4>(indices, i_5 as isize))
                                                    .cast::<u32>()
                                                    != 4294967295u32
                                                {
                                                    *(array_element::<4>(offset, i_5 as isize))
                                                        .cast::<i32>() =
                                                        ffi::shaders_return_shader_variable_offset(
                                                            shaders,
                                                            *(array_element::<4>(
                                                                indices,
                                                                i_5 as isize,
                                                            ))
                                                            .cast::<u32>()
                                                                as i32,
                                                            shader_id,
                                                        );
                                                }
                                            }
                                            i_5 = i_5.wrapping_add(1i32);
                                        }
                                    }
                                    let block_size: i32 = ffi::shaders_return_shader_block_size(
                                        shaders,
                                        instance_block_index,
                                        shader_id,
                                    );
                                    if !(block_size > 0i32) {
                                        {
                                            crate::logging::Line::new(
                                                FATAL,
                                                b"__",
                                                b"particles.cpp",
                                                922,
                                            )
                                            .bytes(b"Failed assert: \x22block_size(value: ")
                                            .number((block_size) as i32)
                                            .bytes(b")")
                                            .bytes(b" > ")
                                            .bytes(b"0")
                                            .bytes(b"(value:")
                                            .number((0i32) as i32)
                                            .bytes(b")\x22")
                                            .newline();
                                        }
                                    }
                                    if !(block_size < 32i32.wrapping_mul(1024i32)) {
                                        {
                                            crate::logging::Line::new(
                                                FATAL,
                                                b"__",
                                                b"particles.cpp",
                                                923,
                                            )
                                            .bytes(b"Failed assert: \x22block_size(value: ")
                                            .number((block_size) as i32)
                                            .bytes(b")")
                                            .bytes(b" < ")
                                            .bytes(b"32 * 1024")
                                            .bytes(b"(value:")
                                            .number((32i32.wrapping_mul(1024i32)) as i32)
                                            .bytes(b")\x22")
                                            .newline();
                                        }
                                    }
                                    if *ffi::global_particle_uniform_buffer()
                                        .add(UNIFORM_RING_BUFFER_GL_ID)
                                        .cast::<i32>()
                                        == 1i32.wrapping_neg()
                                    {
                                        ffi::uniform_ring_buffer_create(
                                            ffi::global_particle_uniform_buffer(),
                                            128i32.wrapping_mul(1024i32),
                                        );
                                    }
                                    let instance_color: Ptr = (block_buffer as u64)
                                        .wrapping_add(*offset.cast::<i32>() as u64)
                                        as Ptr;
                                    let instance_transform: Ptr = (block_buffer as u64)
                                        .wrapping_add(*offset.wrapping_add(4).cast::<i32>() as u64)
                                        as Ptr;
                                    let k_batch_size: u32 = 100i32 as u32;
                                    let view_storage = std::pin::pin!(Storage::<48>::new(None));
                                    let view = view_storage.create(|dst| {
                                        ffi::anonymous_namespace_particle_view(
                                            dst, cam_2, scenegraph,
                                        );
                                    });
                                    let style_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let style = style_storage.create(|dst| {
                                        ffi::anonymous_namespace_particle_style(
                                            dst,
                                            ffi::asset_ref_star(particle_type),
                                        );
                                    });
                                    {
                                        let mut index_2: u32 = start;
                                        while index_2 < i_3 {
                                            {
                                                let to_draw: u32 = {
                                                    crate::math::scalar::minimum::<u32>(
                                                        k_batch_size,
                                                        ((i_3 as i32) as u32).wrapping_sub(index_2),
                                                    )
                                                };
                                                {
                                                    let mut j: u32 = 0i32 as u32;
                                                    while j < to_draw {
                                                        {
                                                            let particle_2: Ptr =
                                                                *((view::elements::<24>(
                                                                    draw_list,
                                                                )
                                                                .get(
                                                                    index_2.wrapping_add(j)
                                                                        as u64,
                                                                ))
                                                                .add(LICH_PARTICLE_DRAW_PTR))
                                                                .cast::<Ptr>();
                                                            let transform_storage = std::pin::pin!(
                                                                Storage::<64>::new(None)
                                                            );
                                                            let transform = transform_storage
                                                                .create(|dst| {
                                                                    ffi::init_mat4(dst);
                                                                });
                                                            {
                                                                let tmp_55 = std::pin::pin!(
                                                                    Storage::<36>::new(None)
                                                                );
                                                                ffi::anonymous_namespace_lich_particle_instance(
                                                                    tmp_55.create(|dst|{
                                                                        ffi::anonymous_namespace_particle_display(dst, particle_2);
                                                                    }),
                                                                     particle_2.add(PARTICLE_VELOCITY),
                                                                     view,
                                                                     style,
                                                                     transform
                                                                );
                                                            }
                                                            if *indices.cast::<u32>()
                                                                != 4294967295u32
                                                            {
                                                                view::Components::<4>::load(
                                                                    particle_2
                                                                        .add(PARTICLE_INTERP_COLOR),
                                                                )
                                                                .store(array_element::<16>(
                                                                    instance_color,
                                                                    j as isize,
                                                                ));
                                                            }
                                                            if *indices
                                                                .wrapping_add(4)
                                                                .cast::<u32>()
                                                                != 4294967295u32
                                                            {
                                                                ffi::mat4_assign(
                                                                    array_element::<64>(
                                                                        instance_transform,
                                                                        j as isize,
                                                                    ),
                                                                    transform,
                                                                );
                                                            }
                                                        }
                                                        j = j.wrapping_add(1u32);
                                                    }
                                                }
                                                {
                                                    ffi::uniform_ring_buffer_fill(
                                                        ffi::global_particle_uniform_buffer(),
                                                        16384i32.wrapping_sub(1i32),
                                                        block_buffer,
                                                    );
                                                    // (Overgrowth Online stage 5.0: InstanceInfo gets UBO_INSTANCE_INFO at link)
                                                    ffi::graphics_bind_uniform_ring(
                                                        graphics_2,
                                                        0i32,
                                                        ffi::global_particle_uniform_buffer(),
                                                    );
                                                }
                                                {
                                                    static ONCE_DATA_VBO: OnceValue<20> =
                                                        OnceValue::new(Some(
                                                            ffi::drop_vbo_container,
                                                        ));
                                                    let data_vbo = ONCE_DATA_VBO.get(|dst| {
                                                        ffi::init_vbo_container(dst);
                                                    });
                                                    if !ffi::vbo_container_valid(data_vbo) {
                                                        static ONCE_DATA: OnceValue<80> =
                                                            OnceValue::new(None);
                                                        let data = ONCE_DATA.get(|dst| {
                                                            {
                                                                zero_bytes(dst, 80);
                                                                *dst.add(0).cast::<f32>() = 1_f32;
                                                                *dst.add(4).cast::<f32>() = 1_f32;
                                                                *dst.add(8).cast::<f32>() = 1_f32;
                                                                *dst.add(12).cast::<f32>() = 1_f32;
                                                                *dst.add(16).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(20).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(24).cast::<f32>() = 1_f32;
                                                                *dst.add(28).cast::<f32>() =
                                                                    1i32.wrapping_neg() as f32;
                                                                *dst.add(32).cast::<f32>() = 1_f32;
                                                                *dst.add(36).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(40).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(44).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(48).cast::<f32>() =
                                                                    1i32.wrapping_neg() as f32;
                                                                *dst.add(52).cast::<f32>() =
                                                                    1i32.wrapping_neg() as f32;
                                                                *dst.add(56).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(60).cast::<f32>() = 1_f32;
                                                                *dst.add(64).cast::<f32>() =
                                                                    0i32 as f32;
                                                                *dst.add(68).cast::<f32>() = 1_f32;
                                                                *dst.add(72).cast::<f32>() =
                                                                    1i32.wrapping_neg() as f32;
                                                                *dst.add(76).cast::<f32>() =
                                                                    0i32 as f32;
                                                            };
                                                        });
                                                        ffi::vbo_container_fill(
                                                            data_vbo,
                                                            ((K_VBO_STATIC as i32)
                                                                | (K_VBO_FLOAT as i32))
                                                                as i8,
                                                            80u64 as u32,
                                                            data,
                                                        );
                                                    }
                                                    static ONCE_INDEX_VBO: OnceValue<20> =
                                                        OnceValue::new(Some(
                                                            ffi::drop_vbo_container,
                                                        ));
                                                    let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                                                        ffi::init_vbo_container(dst);
                                                    });
                                                    if !ffi::vbo_container_valid(index_vbo) {
                                                        static ONCE_INDEX_3: OnceValue<24> =
                                                            OnceValue::new(None);
                                                        let index_3 = ONCE_INDEX_3.get(|dst| {
                                                            {
                                                                zero_bytes(dst, 24);
                                                                *dst.add(0).cast::<u32>() =
                                                                    0i32 as u32;
                                                                *dst.add(4).cast::<u32>() =
                                                                    1i32 as u32;
                                                                *dst.add(8).cast::<u32>() =
                                                                    2i32 as u32;
                                                                *dst.add(12).cast::<u32>() =
                                                                    0i32 as u32;
                                                                *dst.add(16).cast::<u32>() =
                                                                    3i32 as u32;
                                                                *dst.add(20).cast::<u32>() =
                                                                    2i32 as u32;
                                                            };
                                                        });
                                                        ffi::vbo_container_fill(
                                                            index_vbo,
                                                            ((K_VBO_STATIC as i32)
                                                                | (K_VBO_ELEMENT as i32))
                                                                as i8,
                                                            24u64 as u32,
                                                            index_3,
                                                        );
                                                    }
                                                    // Overgrowth Online (GL 4.6 stage 2.4): the quad, interleaved
                                                    // (tex coord 2, vertex 3)
                                                    let layout = ONCE_LAYOUT_3.get(|dst| {
                                                        ffi::init_vertex_layout(dst);
                                                    });
                                                    if ffi::vertex_layout_count(layout) == 0i32 {
                                                        ffi::vertex_layout_add(
                                                            layout,
                                                            c_text(c"vertex_attrib"),
                                                            0i32 as u32,
                                                            3i32,
                                                            5126i32 as u32,
                                                            0i32 as u8,
                                                            (2i32 as u64).wrapping_mul(4u64) as u32,
                                                        );
                                                        ffi::vertex_layout_add_2(
                                                            layout,
                                                            c_text(c"tex_coord_attrib"),
                                                            0i32 as u32,
                                                            2i32,
                                                        );
                                                    }
                                                    {
                                                        let buffers_storage =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        let buffers =
                                                            buffers_storage.create(|dst| {
                                                                {
                                                                    zero_bytes(dst, 8);
                                                                    *dst.add(0).cast::<u32>() =
                                                                        ffi::vbo_container_id(
                                                                            data_vbo,
                                                                        );
                                                                    *dst.add(4).cast::<u32>() =
                                                                        ffi::vbo_container_id(
                                                                            data_vbo,
                                                                        );
                                                                };
                                                            });
                                                        let offsets_storage = std::pin::pin!(
                                                            Storage::<16>::new(None)
                                                        );
                                                        let offsets =
                                                            offsets_storage.create(|dst| {
                                                                {
                                                                    zero_bytes(dst, 16);
                                                                    *dst.add(0).cast::<i64>() =
                                                                        ffi::vbo_container_offset(
                                                                            data_vbo,
                                                                        )
                                                                            as i64;
                                                                    *dst.add(8).cast::<i64>() =
                                                                        ffi::vbo_container_offset(
                                                                            data_vbo,
                                                                        )
                                                                            as i64;
                                                                };
                                                            });
                                                        let strides_storage =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        let strides =
                                                            strides_storage.create(|dst| {
                                                                {
                                                                    zero_bytes(dst, 8);
                                                                    *dst.add(0).cast::<i32>() =
                                                                        (5i32 as u64)
                                                                            .wrapping_mul(4u64)
                                                                            as i32;
                                                                    *dst.add(4).cast::<i32>() =
                                                                        (5i32 as u64)
                                                                            .wrapping_mul(4u64)
                                                                            as i32;
                                                                };
                                                            });
                                                        ffi::graphics_begin_vertex_layout(
                                                            graphics_2,
                                                            layout,
                                                            shader_id,
                                                            3i32 as u32,
                                                            buffers,
                                                            offsets,
                                                            strides,
                                                            ffi::vbo_container_id(index_vbo),
                                                        );
                                                    }
                                                    {
                                                        let _p992 =
                                                            crate::graphics::frame_timers::zone(
                                                                c"glDrawElementsInstanced",
                                                            );
                                                        ffi::graphics_draw_elements_instanced(
                                                            graphics_2,
                                                            4i32 as u32,
                                                            6i32 as u32,
                                                            5125i32 as u32,
                                                            NULL,
                                                            to_draw,
                                                        );
                                                    }
                                                    ffi::graphics_reset_vertex_attrib_arrays(
                                                        graphics_2,
                                                    );
                                                }
                                            }
                                            index_2 = index_2.wrapping_add(k_batch_size);
                                        }
                                    }
                                    ffi::graphics_end_vertex_layout(graphics_2);
                                }
                            }
                            if (i_3 as u64) != view::elements::<24>(draw_list).len() {
                                ffi::asset_ref_assign_2(
                                    curr_type,
                                    (ffi::lich_particle_draw_get(
                                        view::elements::<24>(draw_list).get(i_3 as u64),
                                    ))
                                    .add(PARTICLE_PARTICLE_TYPE),
                                );
                                unconnected = ffi::list_empty(
                                    (ffi::lich_particle_draw_get(
                                        view::elements::<24>(draw_list).get(i_3 as u64),
                                    ))
                                    .add(PARTICLE_CONNECTED),
                                );
                                start = i_3;
                            }
                        }
                    }
                    i_3 = i_3.wrapping_add(1u32);
                }
            }
        }
    }
}

// ParticleSystem::Update
// Only the particle's own state changes during a Step. ApplyHits (including
// scripts and effects) and the video reader both require the game thread.
#[repr(transparent)]
struct Slot(Ptr);
struct Queries(Ptr);
// SAFETY: The list has one slot per particle, each processed exactly once.
// No insertion or deletion occurs until all steps have joined. The only
// concurrent access to the scene is through read-only collision queries.
unsafe impl Sync for Slot {}
unsafe impl Sync for Queries {}

impl Queries {
    unsafe fn step(&self, slot: &Slot, dt: f32, time: f32) {
        unsafe {
            if !ffi::animation_effect_reader_valid(slot.0.add(PARTICLE_AE_READER)) {
                ffi::particle_step(slot.0, self.0, dt, time);
            }
        }
    }
}

pub(crate) unsafe fn update<S: crate::SceneDriver>(this: Ptr, graph: Ptr, dt: f32, time: f32) {
    use super::frame_timers::zone;
    unsafe {
        {
            let _zone = zone(c"Particle script update");
            ffi::as_context_call_script_function(
                this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT),
                *this.add(PARTICLE_SYSTEM_AS_FUNCS).add(UPDATE).cast::<i32>(),
            );
        }
        let _zone = zone(c"Looping through all particles");
        let list = this.add(PARTICLE_SYSTEM_PARTICLES);
        let count = {
            let entries = view::elements::<8>(list);
            let n = entries.len() as usize;
            if n == 0 {
                return;
            }
            let collision = Queries(graph);
            let slots = std::slice::from_raw_parts(entries.first.cast::<Slot>(), n);
            S::batch(slots, 4, |slot| collision.step(slot, dt, time));
            n
        };
        // Re-read the vector after each callback. It can grow as a result
        // of handling a hit, but new particles wait until the next tick.
        for i in (0..count).rev() {
            let slot = || *view::elements::<8>(list).get(i as u64).cast::<Ptr>();
            let particle = slot();
            if ffi::animation_effect_reader_valid(particle.add(PARTICLE_AE_READER)) {
                ffi::particle_update(particle, graph, dt, time);
            } else {
                ffi::particle_apply_hits(particle, graph);
            }
            let particle = slot();
            if ffi::anonymous_namespace_lich_particle_expired(
                *particle.add(PARTICLE_SIZE).cast::<f32>(),
                *particle.add(PARTICLE_COLOR).cast::<f32>().add(3),
            ) {
                ffi::particle_system_delete_particle(this, i as u32);
            }
        }
    }
}

// ParticleSystem::ParticleSystem
pub(crate) unsafe fn initialize_particle_system_particle_system(this: Ptr, as_data: Ptr) {
    unsafe {
        ffi::init_as_context(
            this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT),
            c_text(c"particle_system"),
            as_data,
        );
        zero_bytes(this.add(PARTICLE_SYSTEM_AS_FUNCS), 4);
        *this.add(PARTICLE_SYSTEM_LAST_ID_CREATED).cast::<u32>() = 0i32 as u32;
        ffi::init_vector_5(this.add(PARTICLE_SYSTEM_PARTICLES));
        ffi::init_map(this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
        let script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let script_path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            script_path_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    tmp.create(|dst| {
                        ffi::std_add(
                            dst,
                            ffi::global_script_dir_path(),
                            c_text(c"particle_system.as"),
                        );
                    }),
                    (K_MOD_PATHS as i32) | (K_DATA_PATHS as i32),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(PARTICLE_SYSTEM_AS_FUNCS).add(UPDATE).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void Update()"));
                    }),
                    false,
                );
        }
        ffi::as_context_load_script(this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT), script_path);
    }
}

// ParticleSystem::deleteParticle

// Delete particles
pub(crate) unsafe extern "C" fn particle_system_delete_particle(this: Ptr, which: u32) {
    unsafe {
        if (which as u64) < view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).len() {
            let mut deleted_particle: Ptr =
                *(view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).get(which as u64))
                    .cast::<Ptr>();
            {
                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter = iter_storage.create(|dst| {
                    ffi::list_begin(dst, deleted_particle.add(PARTICLE_CONNECTED_FROM));
                });
                while {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different(
                        iter,
                        tmp.create(|dst| {
                            ffi::list_end(dst, deleted_particle.add(PARTICLE_CONNECTED_FROM));
                        }),
                    )
                } {
                    {
                        ffi::list_remove(
                            (*ffi::list_iterator_star(iter).cast::<Ptr>()).add(PARTICLE_CONNECTED),
                            (&raw mut deleted_particle).cast::<u8>(),
                        );
                    }
                    ffi::list_iterator_next(iter);
                }
            }
            {
                let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter_2 = iter_2_storage.create(|dst| {
                    ffi::list_begin(dst, deleted_particle.add(PARTICLE_CONNECTED));
                });
                while {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different(
                        iter_2,
                        tmp_2.create(|dst| {
                            ffi::list_end(dst, deleted_particle.add(PARTICLE_CONNECTED));
                        }),
                    )
                } {
                    {
                        ffi::list_remove(
                            (*ffi::list_iterator_star(iter_2).cast::<Ptr>())
                                .add(PARTICLE_CONNECTED_FROM),
                            (&raw mut deleted_particle).cast::<u8>(),
                        );
                    }
                    ffi::list_iterator_next(iter_2);
                }
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
                        tmp_3.create(|dst| {
                            ffi::map_find(
                                dst,
                                this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
                                (*(view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES))
                                    .get(which as u64))
                                .cast::<Ptr>())
                                .add(PARTICLE_ID),
                            );
                        }),
                    );
                });
            }
            let live = view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES));
            std::ptr::swap(
                live.get(which as u64).cast::<Ptr>(),
                live.back().cast::<Ptr>(),
            );
            ffi::delete_particle(
                *(view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).back()).cast::<Ptr>(),
            );
            ffi::vector_pop_back(this.add(PARTICLE_SYSTEM_PARTICLES));
        }
    }
}

// ParticleSystem::CreateID
pub(crate) unsafe extern "C" fn particle_system_create_id(this: Ptr) -> u32 {
    unsafe {
        {
            let place = this.add(PARTICLE_SYSTEM_LAST_ID_CREATED);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        *this.add(PARTICLE_SYSTEM_LAST_ID_CREATED).cast::<u32>()
    }
}

// ParticleSystem::MakeParticle
pub(crate) unsafe extern "C" fn particle_system_make_particle(
    this: Ptr,
    _scenegraph: Ptr,
    path: Ptr,
    pos: Ptr,
    vel: Ptr,
    tint: Ptr,
) -> u32 {
    unsafe {
        crate::job::check("MakeParticle");
        let particle_type_ref_storage =
            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
        let particle_type_ref = particle_type_ref_storage.create(|dst| {
            ffi::asset_manager_load_sync_3(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let mut particle: Ptr = ffi::new_particle();
        if ffi::asset_ref_valid_2(ffi::asset_ref_get_2(particle_type_ref).add(PARTICLE_TYPE_AE_REF))
        {
            ffi::animation_effect_reader_attach_to(
                particle.add(PARTICLE_AE_READER),
                ffi::asset_ref_get_2(particle_type_ref).add(PARTICLE_TYPE_AE_REF),
            );
        }
        let a: Ptr = ffi::asset_ref_star(particle_type_ref);
        let emitter_storage = std::pin::pin!(Storage::<56>::new(None));
        let emitter = emitter_storage.create(|dst| {
            {
                zero_bytes(dst, 56);
                {
                    zero_bytes(dst.add(LICH_EMITTER_SIZE), 8);
                    *dst.add(LICH_EMITTER_SIZE).add(0).cast::<f32>() =
                        *a.add(PARTICLE_TYPE_SIZE_RANGE).cast::<f32>();
                    *dst.add(LICH_EMITTER_SIZE).add(4).cast::<f32>() = *a
                        .add(PARTICLE_TYPE_SIZE_RANGE)
                        .wrapping_add(4)
                        .cast::<f32>();
                };
                {
                    zero_bytes(dst.add(LICH_EMITTER_SPEED), 8);
                    *dst.add(LICH_EMITTER_SPEED).add(0).cast::<f32>() =
                        *a.add(PARTICLE_TYPE_ROTATION_RANGE).cast::<f32>();
                    *dst.add(LICH_EMITTER_SPEED).add(4).cast::<f32>() = *a
                        .add(PARTICLE_TYPE_ROTATION_RANGE)
                        .wrapping_add(4)
                        .cast::<f32>();
                };
                copy_bytes(
                    a.add(PARTICLE_TYPE_COLOR_RANGE),
                    dst.add(LICH_EMITTER_LOW),
                    16,
                );
                copy_bytes(
                    a.add(PARTICLE_TYPE_COLOR_RANGE).wrapping_add(16),
                    dst.add(LICH_EMITTER_HIGH),
                    16,
                );
                *dst.add(LICH_EMITTER_RAMP).cast::<f32>() =
                    *a.add(PARTICLE_TYPE_OPACITY_RAMP_TIME).cast::<f32>();
                *dst.add(LICH_EMITTER_NO_ROTATION).cast::<bool>() =
                    *a.add(PARTICLE_TYPE_NO_ROTATION).cast::<bool>();
            };
        });
        let state_storage = std::pin::pin!(Storage::<104>::new(None));
        let state = state_storage.create(|dst| {
            ffi::init_lich_particle_state(dst);
        });
        {
            let _tmp = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_particle_emit(
                state,
                emitter,
                pos,
                vel,
                tint,
                crate::host_callbacks::ranged_random_float as *const () as Ptr,
                particle_system_make_particle_callback as *const () as Ptr,
            );
        }
        ffi::anonymous_namespace_set_particle(particle, state);
        ffi::asset_ref_assign_2(particle.add(PARTICLE_PARTICLE_TYPE), particle_type_ref);
        *particle.add(PARTICLE_HAS_LAST_CONNECTED).cast::<bool>() = false;
        let id: i32 = ffi::particle_system_create_id(this) as i32;
        *particle.add(PARTICLE_ID).cast::<u32>() = id as u32;
        ffi::vector_push_back_4(
            this.add(PARTICLE_SYSTEM_PARTICLES),
            (&raw mut particle).cast::<u8>(),
        );
        *(ffi::map_at(
            this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
            particle.add(PARTICLE_ID),
        ))
        .cast::<Ptr>() = particle;
        // Only allow one theora-reading particle at any given time
        if ffi::animation_effect_reader_valid(particle.add(PARTICLE_AE_READER)) {
            {
                let mut i: i32 = (view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES)).len()
                    as i32)
                    .wrapping_sub(2i32);
                while i >= 0i32 {
                    {
                        if ffi::animation_effect_reader_valid(
                            (*(view::elements::<8>(this.add(PARTICLE_SYSTEM_PARTICLES))
                                .get(i as u64))
                            .cast::<Ptr>())
                            .add(PARTICLE_AE_READER),
                        ) {
                            ffi::particle_system_delete_particle(this, i as u32);
                        }
                    }
                    i = i.wrapping_sub(1i32);
                }
            }
        }
        id as u32
    }
}
pub(crate) unsafe extern "C" fn particle_system_make_particle_callback() -> i32 {
    crate::random::draw()
}

// ParticleSystem::Dispose

// Dispose of particle system
pub(crate) unsafe extern "C" fn particle_system_dispose(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(PARTICLE_SYSTEM_PARTICLES);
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
                    let particle: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_particle(*particle.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_clear(this.add(PARTICLE_SYSTEM_PARTICLES));
        ffi::map_clear(this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
    }
}

// ParticleSystem::ConnectParticles
pub(crate) unsafe extern "C" fn particle_system_connect_particles(
    this: Ptr,
    mut a: u32,
    mut b: u32,
) {
    unsafe {
        let a_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let a_iter = a_iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
                (&raw mut a).cast::<u8>(),
            );
        });
        let b_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let b_iter = b_iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
                (&raw mut b).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                a_iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
                }),
            ) || ffi::std_equal_2(
                b_iter,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
                }),
            )
        } {
            return;
        }
        ffi::list_push_back(
            (*ffi::rb_tree_iterator_get(a_iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>())
            .add(PARTICLE_CONNECTED),
            ffi::rb_tree_iterator_get(b_iter).add(PAIR_SECOND),
        );
        ffi::list_push_back(
            (*ffi::rb_tree_iterator_get(b_iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>())
            .add(PARTICLE_CONNECTED_FROM),
            ffi::rb_tree_iterator_get(a_iter).add(PAIR_SECOND),
        );
    }
}

// ParticleSystem::TintParticle
pub(crate) unsafe extern "C" fn particle_system_tint_particle(this: Ptr, mut id: u32, color: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(PARTICLE_SYSTEM_PARTICLE_MAP),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
                }),
            )
        } {
            let particle: Ptr = *ffi::rb_tree_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<Ptr>();
            ffi::anonymous_namespace_lich_particle_tint(particle.add(PARTICLE_COLOR), color);
            view::Components::<4>::load(particle.add(PARTICLE_COLOR))
                .store(particle.add(PARTICLE_OLD_COLOR));
        }
    }
}

// ParticleSystem::~ParticleSystem
#[unsafe(export_name = "_ZN14ParticleSystemD1Ev")]
pub(crate) unsafe extern "C" fn destroy_particle_system_particle_system(this: Ptr) {
    unsafe {
        ffi::particle_system_dispose(this);
        // The particle vector only owns pointer storage. Dispose has already
        // dismantled any links and removed the particles themselves.
        crate::view::nodes::Pair::<crate::view::nodes::Int, crate::view::nodes::Word>::COPY
            .free(this.add(PARTICLE_SYSTEM_PARTICLE_MAP));
        crate::view::records::WIDE.free(this.add(PARTICLE_SYSTEM_PARTICLES));
        release_context(this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT));
    }
}
unsafe extern "C" {
    #[link_name = "_ZN9ASContextD1Ev"]
    fn release_context(p: Ptr);
}

unsafe fn new_particle() -> Ptr {
    unsafe {
        let p = crate::view::allocations::new_scalar::<288>();
        crate::asset::asset::animationeffect::initialize_animation_effect_reader_animation_effect_reader(p.add(PARTICLE_AE_READER));
        crate::asset::assetmanager::sync::particle_type::init(p.add(PARTICLE_PARTICLE_TYPE));
        crate::view::owners::list(p.add(PARTICLE_CONNECTED));
        crate::view::owners::list(p.add(PARTICLE_CONNECTED_FROM));
        p.add(PARTICLE_HIT_CHAR).cast::<i32>().write(-1);
        p
    }
}

unsafe fn delete_particle(p: Ptr) {
    if p.is_null() {
        return;
    }
    unsafe {
        crate::view::records::WIDE.list_clear(p.add(PARTICLE_CONNECTED_FROM));
        crate::view::records::WIDE.list_clear(p.add(PARTICLE_CONNECTED));
        crate::asset::assetref::release(p.add(PARTICLE_PARTICLE_TYPE));
        crate::asset::asset::animationeffect::destroy_animation_effect_reader_animation_effect_reader(p.add(PARTICLE_AE_READER));
        crate::view::allocations::delete_scalar::<288>(p);
    }
}

// Physics::GetWind is provided by the Rust math kernel. vec3 travels
// in SSE registers at this boundary, unlike the aligned storage above.
unsafe fn wind_sample(dst: Ptr, physics: Ptr, point: Ptr, time: f32, rate: f32) {
    use crate::movement::Vec3;
    unsafe extern "C" {
        #[link_name = "_ZN7Physics7GetWindE4vec3ff"]
        fn wind(physics: Ptr, point: Vec3, time: f32, rate: f32) -> Vec3;
    }
    unsafe {
        dst.cast::<Vec3>()
            .write(wind(physics, point.cast::<Vec3>().read(), time, rate));
    }
}
