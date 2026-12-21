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
use crate::graphics::vertex_layout::{self, Source as VertexSource};
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const PARTICLE_TYPE_SPEED_MULT: usize = 708;
const PARTICLE_TYPE_VELOCITY_AXIS: usize = 704;
const PARTICLE_TYPE_SPEED_STRETCH: usize = 705;
const PARTICLE_TYPE_MIN_SQUASH: usize = 712;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_CULL_FACE: usize = 1;
const ENGINE_PAUSED: usize = 47;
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
const PARTICLE_TYPE_SHADER_NAME: usize = 56;
const PARTICLE_TYPE_COLOR_MAP: usize = 568;
const PARTICLE_TYPE_NORMAL_MAP: usize = 584;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const PARTICLE_TYPE_INERTIA: usize = 664;
const PARTICLE_TYPE_GRAVITY: usize = 668;
const PARTICLE_TYPE_WIND: usize = 672;
const PARTICLE_TYPE_SIZE_DECAY_RATE: usize = 676;
const PARTICLE_TYPE_OPACITY_DECAY_RATE: usize = 680;
const PARTICLE_TYPE_OPACITY_RAMP_TIME: usize = 684;
const PARTICLE_TYPE_QE_SPEED: usize = 692;
const PARTICLE_TYPE_QD_MULT: usize = 700;
const PARTICLE_TYPE_QUADRATIC_EXPANSION: usize = 688;
const PARTICLE_TYPE_QUADRATIC_DISPERSION: usize = 696;
const PARTICLE_TYPE_COLLISION: usize = 714;
const PARTICLE_TYPE_CHARACTER_COLLIDE: usize = 716;
const PARTICLE_TYPE_COLLISION_DESTROY: usize = 715;
const PHYSICS_GRAVITY: usize = 0;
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
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const ASSET_ASSET_ID: usize = 8;
const PARTICLE_SYSTEM_SCRIPT_CONTEXT: usize = 8;
const PARTICLE_SYSTEM_AS_FUNCS: usize = 16240;
const UPDATE: usize = 0;
const PARTICLE_TYPE_AE_REF: usize = 600;
const PARTICLE_TYPE_SIZE_RANGE: usize = 616;
const PARTICLE_TYPE_ROTATION_RANGE: usize = 624;
const PARTICLE_TYPE_COLOR_RANGE: usize = 632;
const PARTICLE_TYPE_NO_ROTATION: usize = 713;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const COLOR: u32 = 1u32;
const K_HIT_SURFACE: u8 = 1u8;
const CAN_SELECT: u32 = 8u32;
const ERROR: u32 = 16u32;
const SOUND_PRIORITY_LOW: u32 = 4u32;
const FATAL: u32 = 32u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;

mod animation;
mod cloud;
mod geometry;
mod model;
use crate::movement::{Quaternion, Vec3};
use cloud::{Cloud, Impact, Sprite};
pub use model::wind_at;
use model::{Dynamics, Field};
use std::{cell::UnsafeCell, rc::Rc};

// Only the script context, ParticleType service and AS function slot have
// external users. Keep those offsets. The old list and map storage now hold
// one owned Box. No particle pointers are published to the script VM.
type Effects = Cloud<Rc<Media>>;
const CLOUD: usize = 16248;

/// # Safety
/// The caller owns the live ParticleSystem on the current thread. No
/// callback into scripts or asset loading may occur during the borrow.
unsafe fn with_cloud<T>(system: Ptr, run: impl FnOnce(&mut Effects) -> T) -> T {
    // SAFETY: initialized once by the constructor, dropped by the matching
    // destructor. The rank of the closure prevents a borrow escaping.
    unsafe { run(&mut *system.add(CLOUD).cast::<Box<Effects>>()) }
}

// The asset handle stays in its final location for its entire lifetime.
// A frame snapshot keeps the lease and any movie alive across callbacks.
struct Media {
    animation: Option<Box<animation::Animation>>,
    lease: UnsafeCell<[u64; 2]>,
}
impl Media {
    fn lease(&self) -> Ptr {
        self.lease.get().cast()
    }

    unsafe fn acquire(asset: Ptr) -> Rc<Self> {
        let animation = unsafe {
            let handle = ffi::asset_ref_get_2(asset).add(PARTICLE_TYPE_AE_REF);
            crate::asset::asset::animationeffect::clip(handle)
                .map(|clip| Box::new(animation::Animation::new(clip)))
        };
        let media = Rc::new(Self {
            animation,
            lease: UnsafeCell::new([0; 2]),
        });
        unsafe {
            crate::asset::assetmanager::sync::particle_type::init(media.lease());
            ffi::asset_ref_assign_2(media.lease(), asset);
        }
        media
    }

    fn dynamics(&self) -> Dynamics {
        // SAFETY: the lease is alive throughout this read on the owner.
        unsafe {
            let a = ffi::asset_ref_star(self.lease());
            let float = |at| a.add(at).cast::<f32>().read();
            let flag = |at| a.add(at).read() != 0;
            Dynamics {
                inertia: float(PARTICLE_TYPE_INERTIA),
                gravity: float(PARTICLE_TYPE_GRAVITY),
                wind: float(PARTICLE_TYPE_WIND),
                size_decay: float(PARTICLE_TYPE_SIZE_DECAY_RATE),
                opacity_decay: float(PARTICLE_TYPE_OPACITY_DECAY_RATE),
                ramp: float(PARTICLE_TYPE_OPACITY_RAMP_TIME),
                expansion: float(PARTICLE_TYPE_QE_SPEED),
                dispersion: float(PARTICLE_TYPE_QD_MULT),
                expand: flag(PARTICLE_TYPE_QUADRATIC_EXPANSION),
                disperse: flag(PARTICLE_TYPE_QUADRATIC_DISPERSION),
                collision: flag(PARTICLE_TYPE_COLLISION),
                characters: flag(PARTICLE_TYPE_CHARACTER_COLLIDE),
                destroy: flag(PARTICLE_TYPE_COLLISION_DESTROY),
            }
        }
    }

    fn asset_id(&self) -> i32 {
        // SAFETY: the lease is alive throughout the read.
        unsafe {
            ffi::asset_ref_get_2(self.lease())
                .add(ASSET_ASSET_ID)
                .cast::<i32>()
                .read()
        }
    }
}
impl Drop for Media {
    fn drop(&mut self) {
        // SAFETY: the type lease was initialized at this address in acquire.
        unsafe { crate::asset::assetref::release(self.lease()) }
    }
}

unsafe fn style(a: Ptr) -> model::Style {
    unsafe {
        model::Style {
            speed: a.add(PARTICLE_TYPE_SPEED_MULT).cast::<f32>().read(),
            velocity_axis: a.add(PARTICLE_TYPE_VELOCITY_AXIS).read() != 0,
            stretch: a.add(PARTICLE_TYPE_SPEED_STRETCH).read() != 0,
            squash: a.add(PARTICLE_TYPE_MIN_SQUASH).read() != 0,
        }
    }
}

unsafe fn view_for(cam: Ptr, scene: Ptr) -> model::View {
    unsafe {
        let [x, y, z] = ffi::camera_get_pos(cam).0;
        model::View {
            position: Vec3(x, y, z),
            facing: ffi::camera_get_facing(cam).cast::<Vec3>().read(),
            up: ffi::camera_get_up_vector(cam).cast::<Vec3>().read(),
            light: scene
                .add(SCENE_GRAPH_PRIMARY_LIGHT + SCENE_LIGHT_POS)
                .cast::<Vec3>()
                .read(),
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

pub(crate) unsafe extern "C" fn draw_gpu_particle_field(scenegraph: Ptr, type_value: Ptr) {
    unsafe {
        let shader_options = crate::graphics::suffix::current();
        if crate::graphics::passes::Pass::GpuParticleFieldDraw.disabled() {
            return;
        }
        if !ffi::asset_ref_valid(ffi::global_smoke_texture()) {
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
            if crate::globals::PARTICLE_FIELD_SIMPLE.get() {
                ffi::format_string(
                    shader_name,
                    512i32,
                    c_text(c"envobject #GPU_PARTICLE_FIELD #GPU_PARTICLE_FIELD_SIMPLE %s %s"),
                    type_value,
                    shader_options.ptr(),
                );
            } else {
                ffi::format_string(
                    shader_name,
                    512i32,
                    c_text(c"envobject #GPU_PARTICLE_FIELD %s %s"),
                    type_value,
                    shader_options.ptr(),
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
            ffi::shaders_set_uniform_mat4(
                shaders,
                c"mvp",
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                c"projection_matrix",
                ffi::mat4_as_const_float(tmp_8.create(|dst| {
                    ffi::camera_get_proj_matrix(dst, cam);
                })),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                c"view_matrix",
                ffi::mat4_as_const_float(tmp_10.create(|dst| {
                    ffi::camera_get_view_matrix(dst, cam);
                })),
            );
        }
        {
            ffi::shaders_set_uniform_float(
                shaders,
                c"time",
                crate::internal::timer::GAME.render_time(),
            );
        }
        if *ffi::engine_instance().add(ENGINE_PAUSED).cast::<bool>() {
            ffi::shaders_set_uniform_float(shaders, c"time_scale", 0.05_f32);
        } else {
            {
                ffi::shaders_set_uniform_float(
                    shaders,
                    c"time_scale",
                    crate::internal::timer::GAME.scale.get(),
                );
            }
        }
        {
            ffi::shaders_set_uniform_float(
                shaders,
                c"haze_mult",
                (scenegraph.add(SCENE_GRAPH_HAZE_MULT))
                    .cast::<f32>()
                    .read_unaligned(),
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
            if crate::globals::SIMPLE_SHADOWS.get()
                || !(crate::globals::LEVEL_SHADOWS.get())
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
            ffi::shaders_set_uniform_mat4_array(shaders, c"shadow_matrix", temp_shadow_matrix);
        }
        // Bind shadow texture
        if crate::globals::SIMPLE_SHADOWS.get()
            || !(crate::globals::LEVEL_SHADOWS.get())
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
            ffi::shaders_set_uniform_vec3(
                shaders,
                c"ws_light",
                scenegraph
                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                    .add(SCENE_LIGHT_POS),
            );
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                c"primary_light_color",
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
            let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                c"cam_pos",
                tmp_25.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                }),
            );
        }
        ffi::shaders_set_uniform_vec3(shaders, c"cam_dir", ffi::camera_get_facing(cam));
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
        ffi::shaders_set_uniform_vec2(shaders, c"viewport_dims", viewport_dims);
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
            ffi::shaders_set_uniform_int(
                shaders,
                c"reflection_capture_num",
                view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).len() as i32,
            );
        }
        if !(view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).is_empty()) {
            {};
            {
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    c"reflection_capture_matrix",
                    scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                );
            }
            {
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    c"reflection_capture_matrix_inverse",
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
            ffi::shaders_set_uniform_int(
                shaders,
                c"light_volume_num",
                view::elements::<64>(light_volume_matrix).len() as i32,
            );
        }
        if !(view::elements::<64>(light_volume_matrix).is_empty()) {
            {};
            {
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    c"light_volume_matrix",
                    light_volume_matrix,
                );
            }
            {
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    c"light_volume_matrix_inverse",
                    light_volume_matrix_inverse,
                );
            }
        }
        if (crate::globals::NO_REFLECTION_CAPTURE.get() as i32) == (false as i32) {
            ffi::textures_bind_texture_2(textures, scenegraph.add(SCENE_GRAPH_CUBEMAPS), 19i32);
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                c"num_tetrahedra",
                ffi::light_probe_collection_shader_num_tetrahedra(
                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                ),
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                c"num_light_probes",
                ffi::light_probe_collection_shader_num_light_probes(
                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                ),
            );
        }
        {
            ffi::shaders_set_uniform_vec3(
                shaders,
                c"grid_bounds_min",
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS),
            );
        }
        {
            ffi::shaders_set_uniform_vec3(
                shaders,
                c"grid_bounds_max",
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_BOUNDS)
                    .wrapping_add(12),
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                c"subdivisions_x",
                (scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS))
                .cast::<i32>()
                .read_unaligned(),
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                c"subdivisions_y",
                (scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS)
                    .wrapping_add(4))
                .cast::<i32>()
                .read_unaligned(),
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                c"subdivisions_z",
                (scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                    .add(GRID_LOOKUP_SUBDIVISIONS)
                    .wrapping_add(8))
                .cast::<i32>()
                .read_unaligned(),
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 12i32),
                12i32,
            );
        }
        {
            ffi::shaders_set_uniform_int(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 11i32),
                11i32,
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
        geometry::billboard(graphics, shader_id, true, 1000);
    }
}


// Draw a particle
unsafe fn particle_draw(
    sprite: &Sprite<Rc<Media>>,
    scenegraph: Ptr,
    draw_type: u32,
    proj_view_matrix: Ptr,
) {
    unsafe {
        let shader_options = crate::graphics::suffix::current();
        if crate::graphics::passes::Pass::ParticleDraw.disabled() {
            return;
        }
        let _p393 = crate::graphics::frame_timers::gpu_zone(c"Particle::Draw");
        let graphics: Ptr = ffi::graphics_instance();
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
                (ffi::asset_ref_get_2(sprite.media.lease())).add(PARTICLE_TYPE_SHADER_NAME),
                shader_options.ptr(),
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
            ffi::shaders_set_uniform_mat4(
                shaders,
                c"mvp",
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            ffi::shaders_set_uniform_vec4(
                shaders,
                c"color_tint",
                sprite.display.color.as_ptr().cast_mut().cast(),
            );
        }
        {
            ffi::shaders_set_uniform_float(
                shaders,
                c"time",
                crate::internal::timer::GAME.render_time(),
            );
        }
        {
            ffi::shaders_set_uniform_float(
                shaders,
                c"haze_mult",
                (scenegraph.add(SCENE_GRAPH_HAZE_MULT))
                    .cast::<f32>()
                    .read_unaligned(),
            );
        }
        if ffi::asset_ref_valid(
            (ffi::asset_ref_get_2(sprite.media.lease())).add(PARTICLE_TYPE_COLOR_MAP),
        ) {
            {
                let tmp_7 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture(
                    textures,
                    tmp_7.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(
                                (ffi::asset_ref_get_2(sprite.media.lease()))
                                    .add(PARTICLE_TYPE_COLOR_MAP),
                            ),
                        );
                    }),
                );
            }
        } else if let Some(animation) = &sprite.media.animation
            && !animation.bind(&sprite.media)
        {
            return;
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
                if crate::globals::SIMPLE_SHADOWS.get()
                    || !(crate::globals::LEVEL_SHADOWS.get())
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
                ffi::shaders_set_uniform_mat4_array(shaders, c"shadow_matrix", temp_shadow_matrix);
            }
            // Bind shadow texture
            if crate::globals::SIMPLE_SHADOWS.get()
                || !(crate::globals::LEVEL_SHADOWS.get())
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
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    c"ws_light",
                    scenegraph
                        .add(SCENE_GRAPH_PRIMARY_LIGHT)
                        .add(SCENE_LIGHT_POS),
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    c"primary_light_color",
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
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    c"cam_pos",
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
            ffi::shaders_set_uniform_vec2(shaders, c"viewport_dims", viewport_dims);
            if ffi::asset_ref_valid(
                (ffi::asset_ref_get_2(sprite.media.lease())).add(PARTICLE_TYPE_NORMAL_MAP),
            ) {
                {
                    let tmp_17 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::textures_bind_texture_2(
                        textures,
                        tmp_17.create(|dst| {
                            ffi::texture_asset_get_texture_ref(
                                dst,
                                ffi::asset_ref_get(
                                    (ffi::asset_ref_get_2(sprite.media.lease()))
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
            ffi::shaders_set_uniform_float(shaders, c"size", sprite.display.size);
            ffi::scene_graph_bind_lights(scenegraph, shader_id);
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"reflection_capture_num",
                    view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).len() as i32,
                );
            }
            if !(view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).is_empty()) {
                {};
                {
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        c"reflection_capture_matrix",
                        scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                    );
                }
                {
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        c"reflection_capture_matrix_inverse",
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
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"light_volume_num",
                    view::elements::<64>(light_volume_matrix).len() as i32,
                );
            }
            if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                {};
                {
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        c"light_volume_matrix",
                        light_volume_matrix,
                    );
                }
                {
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        c"light_volume_matrix_inverse",
                        light_volume_matrix_inverse,
                    );
                }
            }
            if (crate::globals::NO_REFLECTION_CAPTURE.get() as i32) == (false as i32) {
                ffi::textures_bind_texture_2(textures, scenegraph.add(SCENE_GRAPH_CUBEMAPS), 19i32);
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"num_tetrahedra",
                    ffi::light_probe_collection_shader_num_tetrahedra(
                        scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    ),
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"num_light_probes",
                    ffi::light_probe_collection_shader_num_light_probes(
                        scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    ),
                );
            }
            {
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    c"grid_bounds_min",
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_BOUNDS),
                );
            }
            {
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    c"grid_bounds_max",
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_BOUNDS)
                        .wrapping_add(12),
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"subdivisions_x",
                    (scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS))
                    .cast::<i32>()
                    .read_unaligned(),
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"subdivisions_y",
                    (scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS)
                        .wrapping_add(4))
                    .cast::<i32>()
                    .read_unaligned(),
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    c"subdivisions_z",
                    (scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                        .add(GRID_LOOKUP_SUBDIVISIONS)
                        .wrapping_add(8))
                    .cast::<i32>()
                    .read_unaligned(),
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 12i32),
                    12i32,
                );
            }
            {
                ffi::shaders_set_uniform_int(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 11i32),
                    11i32,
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
        let view = view_for(cam, scenegraph);
        if !sprite.connected {
            let mut data = [0.; 44];
            if !model::draw_quad(
                &sprite.display,
                &sprite.velocity,
                &view,
                &style(ffi::asset_ref_star(sprite.media.lease())),
                draw_type == COLOR,
                &mut data,
            ) {
                return;
            }
            geometry::dynamic(graphics, shader_id, &data);
        }
        for other in &sprite.lines {
            let mut data = [0.; 44];
            if !model::ribbon(
                &sprite.display.position,
                other,
                sprite.display.size,
                &view,
                draw_type == COLOR,
                &mut data,
            ) {
                return;
            }
            geometry::dynamic(graphics, shader_id, &data);
        }
    }
}
// Consume a copy after the query has joined. A decal or sound may spawn
// new particles, or replace the particle that caused this event.
unsafe fn particle_apply_hits(impact: Impact<Rc<Media>>, scenegraph: Ptr) {
    unsafe {
        let mut pos = impact.hit.point;
        let point: Ptr = std::ptr::from_mut(&mut pos).cast();
        let normal = impact.hit.normal;
        let char_id = impact.hit.character;
        if impact.hit.kind == K_HIT_SURFACE {
            if !(view::characters(
                (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_DECAL),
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
                    (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_DECAL),
                    desc_list,
                    file_type,
                    source,
                );
                let obj: Ptr =
                    ffi::create_object_from_desc(view::elements::<48>(desc_list).get(0i32 as u64));
                if !obj.is_null() {
                    *obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() =
                        *obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() & !(CAN_SELECT as i32);
                    let mut rotation = model::normal(&normal);
                    ffi::object_set_rotation(obj, std::ptr::from_mut(&mut rotation).cast());
                    let mult: f32 = *((ffi::asset_ref_get_2(impact.media.lease()))
                        .add(PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT))
                    .cast::<f32>();
                    if let Some(connected) = impact.connected {
                        let (mut center, mut scale, mut rotation) = model::decal(
                            &impact.sample.position,
                            &connected,
                            &normal,
                            impact.sample.size,
                            mult,
                        );
                        ffi::object_set_translation(obj, std::ptr::from_mut(&mut center).cast());
                        ffi::object_set_scale(obj, std::ptr::from_mut(&mut scale).cast());
                        ffi::object_set_rotation(obj, std::ptr::from_mut(&mut rotation).cast());
                    } else {
                        ffi::object_set_translation(obj, point);
                        let base = ffi::object_get_rotation(obj)
                            .cast::<Quaternion>()
                            .read_unaligned();
                        let mut rotation =
                            model::spin(&base, crate::random::range(0., std::f32::consts::TAU));
                        ffi::object_set_rotation(obj, std::ptr::from_mut(&mut rotation).cast());
                        let mut scale = [impact.sample.size * mult; 3];
                        ffi::object_set_scale(obj, scale.as_mut_ptr().cast());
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
                (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_EVENT),
            )
            .is_empty())
            {
                let _p680 = crate::graphics::frame_timers::zone(c"Particle sound");
                let me: Ptr = ffi::scene_graph_get_material_event(
                    scenegraph,
                    (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_EVENT),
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
                    let sgpi_storage =
                        std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
                    let sgpi = sgpi_storage.create(|dst| {
                        ffi::init_sound_group_play_info(dst, ffi::asset_ref_star_2(sgr), point);
                    });
                    *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() =
                        model::gain(&impact.velocity, impact.sample.size);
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
                (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_EVENT),
            )
            .is_empty())
            {
                let _p694 = crate::graphics::frame_timers::zone(c"Particle sound");
                let Some(o) = crate::main::scenegraph::actor_by_id(scenegraph, char_id) else {
                    return;
                };
                let me_2: Ptr = ffi::object_get_material_event(
                    o,
                    (ffi::asset_ref_get_2(impact.media.lease())).add(PARTICLE_TYPE_COLLISION_EVENT),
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
                    let sgpi_2_storage =
                        std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
                    let sgpi_2 = sgpi_2_storage.create(|dst| {
                        ffi::init_sound_group_play_info(dst, ffi::asset_ref_star_2(sgr_2), point);
                    });
                    *sgpi_2.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() =
                        model::gain(&impact.velocity, impact.sample.size);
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
            if *((ffi::asset_ref_get_2(impact.media.lease()))
                .add(PARTICLE_TYPE_CHARACTER_ADD_BLOOD))
            .cast::<bool>()
            {
                let _p708 = crate::graphics::frame_timers::zone(c"Particle blood");
                let Some(mo) = crate::main::scenegraph::actor_by_id(scenegraph, char_id) else {
                    return;
                };
                ffi::rigged_object_add_blood_at_point(
                    ffi::movement_object_rigged_object(mo),
                    point,
                );
            }
        }
    }
}


// Draw all particles
pub(crate) unsafe extern "C" fn particle_system_draw(this: Ptr, scenegraph: Ptr) {
    unsafe {
        let shader_options = crate::graphics::suffix::current();
        if crate::graphics::passes::Pass::ParticleSystemDraw.disabled() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        if !with_cloud(this, |c| c.is_empty())
            && !(*graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>())
        {
            let cam: Ptr = ffi::active_cameras_get();
            let mut block_buffer_memory = Vec::<f32>::new();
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
            if crate::globals::SIMPLE_SHADOWS.get()
                || !(crate::globals::LEVEL_SHADOWS.get())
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
            let interp: f32 = crate::internal::timer::GAME.error.get();
            let [x, y, z] = ffi::camera_get_pos(cam).0;
            let draw_list =
                with_cloud(this, |c| c.extract(interp, Vec3(x, y, z), |m| m.asset_id()));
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

            for batch in draw_list.chunk_by(|a, b| {
                !ffi::asset_ref_different(a.particle.media.lease(), b.particle.media.lease())
                    && a.particle.connected == b.particle.connected
            }) {
                let sprite = &batch.last().unwrap().particle;
                let particle_type = sprite.media.lease();
                if sprite.connected
                    || !ffi::asset_ref_valid(
                        ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_COLOR_MAP),
                    )
                {
                    for entry in batch {
                        particle_draw(&entry.particle, scenegraph, COLOR, proj_view_matrix);
                    }
                    continue;
                }
                let graphics_2: Ptr = ffi::graphics_instance();
                let shaders: Ptr = ffi::shaders_instance();
                let cam_2: Ptr = ffi::active_cameras_get();
                let textures: Ptr = ffi::textures_instance();
                let mut shader_id: i32 = 0i32;
                {
                    // Get shader id with flags
                    let shader_name_storage = std::pin::pin!(Storage::<512>::new(None));
                    let shader_name = shader_name_storage.zeroed();
                    ffi::format_string_2(
                        shader_name,
                        512i32,
                        c_text(c"%s #INSTANCED %s"),
                        ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_SHADER_NAME),
                        shader_options.ptr(),
                    );
                    {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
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
                    ffi::shaders_set_uniform_mat4(
                        shaders,
                        c"mvp",
                        ffi::mat4_as_const_float(proj_view_matrix),
                    );
                }
                {
                    ffi::shaders_set_uniform_float(
                        shaders,
                        c"time",
                        crate::internal::timer::GAME.render_time(),
                    );
                }
                {
                    ffi::shaders_set_uniform_float(
                        shaders,
                        c"haze_mult",
                        (scenegraph.add(SCENE_GRAPH_HAZE_MULT))
                            .cast::<f32>()
                            .read_unaligned(),
                    );
                }
                {
                    ffi::shaders_set_uniform_mat4_array(shaders, c"shadow_matrix", temp_shadow_matrix);
                }
                {
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        c"ws_light",
                        scenegraph
                            .add(SCENE_GRAPH_PRIMARY_LIGHT)
                            .add(SCENE_LIGHT_POS),
                    );
                }
                {
                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        c"primary_light_color",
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
                    let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        c"cam_pos",
                        tmp_18.create(|dst| {
                            ffi::camera_get_pos(cam_2).store(dst);
                        }),
                    );
                }
                ffi::shaders_set_uniform_vec2(shaders, c"viewport_dims", viewport_dims);
                ffi::scene_graph_bind_lights(scenegraph, shader_id);
                if ffi::light_probe_collection_shader_num_light_probes(
                    scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                ) == 0i32
                {
                    ffi::shaders_set_uniform_int(shaders, c"light_volume_num", 0i32);
                    ffi::shaders_set_uniform_int(shaders, c"num_tetrahedra", 0i32);
                    ffi::shaders_set_uniform_int(shaders, c"num_light_probes", 0i32);
                } else {
                    let light_volume_matrix_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let light_volume_matrix = light_volume_matrix_storage.create(|dst| {
                        ffi::init_vector(dst);
                    });
                    let light_volume_matrix_inverse_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let light_volume_matrix_inverse =
                        light_volume_matrix_inverse_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                    {
                        let range6: Ptr = scenegraph.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
                        let begin6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin6 = begin6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range6).first);
                        });
                        let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end6 = end6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range6).last);
                        });
                        while view::cursor(begin6) != view::cursor(end6) {
                            {
                                let obj: Ptr = *view::cursor(begin6).cast::<Ptr>();
                                {
                                    let mat: Ptr = ffi::object_get_transform(obj);
                                    ffi::vector_push_back(light_volume_matrix, mat);
                                    {
                                        let tmp_26 = std::pin::pin!(Storage::<64>::new(None));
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
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"light_volume_num",
                            view::elements::<64>(light_volume_matrix).len() as i32,
                        );
                    }
                    if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                        {};
                        {
                            ffi::shaders_set_uniform_mat4_array(
                                shaders,
                                c"light_volume_matrix",
                                light_volume_matrix,
                            );
                        }
                        {
                            ffi::shaders_set_uniform_mat4_array(
                                shaders,
                                c"light_volume_matrix_inverse",
                                light_volume_matrix_inverse,
                            );
                        }
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"num_tetrahedra",
                            ffi::light_probe_collection_shader_num_tetrahedra(
                                scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                            ),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"num_light_probes",
                            ffi::light_probe_collection_shader_num_light_probes(
                                scenegraph.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                            ),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            c"grid_bounds_min",
                            scenegraph
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                .add(GRID_LOOKUP_BOUNDS),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            c"grid_bounds_max",
                            scenegraph
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                .add(GRID_LOOKUP_BOUNDS)
                                .wrapping_add(12),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"subdivisions_x",
                            (scenegraph
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                .add(GRID_LOOKUP_SUBDIVISIONS))
                            .cast::<i32>()
                            .read_unaligned(),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"subdivisions_y",
                            (scenegraph
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                .add(GRID_LOOKUP_SUBDIVISIONS)
                                .wrapping_add(4))
                            .cast::<i32>()
                            .read_unaligned(),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            c"subdivisions_z",
                            (scenegraph
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                                .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP)
                                .add(GRID_LOOKUP_SUBDIVISIONS)
                                .wrapping_add(8))
                            .cast::<i32>()
                            .read_unaligned(),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            ffi::shaders_get_tex_uniform(shaders, 12i32),
                            12i32,
                        );
                    }
                    {
                        ffi::shaders_set_uniform_int(
                            shaders,
                            ffi::shaders_get_tex_uniform(shaders, 11i32),
                            11i32,
                        );
                    }
                }
                {
                    ffi::shaders_set_uniform_int(
                        shaders,
                        c"reflection_capture_num",
                        view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).len() as i32,
                    );
                }
                if !(view::elements::<64>(scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX)).is_empty()) {
                    {};
                    {
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            c"reflection_capture_matrix",
                            scenegraph.add(SCENE_GRAPH_REF_CAP_MATRIX),
                        );
                    }
                    {
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            c"reflection_capture_matrix_inverse",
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
                    ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_COLOR_MAP),
                ) {
                    ffi::textures_bind_texture_3(
                        textures,
                        ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_COLOR_MAP),
                    );
                }
                if crate::globals::SIMPLE_SHADOWS.get()
                    || !(crate::globals::LEVEL_SHADOWS.get())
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
                    ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_NORMAL_MAP),
                ) {
                    ffi::textures_bind_texture_4(
                        textures,
                        ffi::asset_ref_get_2(particle_type).add(PARTICLE_TYPE_NORMAL_MAP),
                        1i32,
                    );
                }
                {
                    let tmp_46 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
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
                    let tmp_47 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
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
                if (crate::globals::NO_REFLECTION_CAPTURE.get() as i32) == (false as i32)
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
                let instance_block_index: i32 =
                    ffi::shaders_get_ubo_bind_index(shaders, shader_id, c"InstanceInfo");
                if instance_block_index >= 0 {
                    let size = ffi::shaders_return_shader_block_size(
                        shaders, instance_block_index, shader_id,
                    );
                    let capacity = ffi::graphics_max_uniform_block_size(graphics_2);
                    if size <= 0 || size > capacity || size % 4 != 0 {
                        for entry in batch {
                            particle_draw(&entry.particle, scenegraph, COLOR, proj_view_matrix);
                        }
                        continue;
                    }
                    block_buffer_memory.resize(size as usize / 4, 0.);
                    block_buffer_memory.fill(0.);
                    // Backends report either the bare or the block-qualified name.
                    // Reject absent, unaligned and out-of-range fields before any write.
                    let field = |names: [&'static std::ffi::CStr; 2], width: usize| {
                        let index = names.into_iter().find_map(|name| {
                            let index = ffi::shaders_return_shader_variable_index(shaders, name, shader_id);
                            (index != -1).then_some(index)
                        })?;
                        let bytes =
                            ffi::shaders_return_shader_variable_offset(shaders, index, shader_id);
                        model::uniform_field(bytes, width, block_buffer_memory.len())
                    };
                    let colors =
                        field([c"instance_color[0]", c"InstanceInfo.instance_color[0]"], 4);
                    let transforms = field(
                        [
                            c"instance_transform[0]",
                            c"InstanceInfo.instance_transform[0]",
                        ],
                        16,
                    );
                    if colors.is_none() && transforms.is_none() {
                        for entry in batch {
                            particle_draw(&entry.particle, scenegraph, COLOR, proj_view_matrix);
                        }
                        continue;
                    }
                    let view = view_for(cam_2, scenegraph);
                    let style = style(ffi::asset_ref_star(particle_type));
                    for chunk in batch.chunks(model::INSTANCES) {
                        let to_draw = chunk.len() as u32;
                        for (i, entry) in chunk.iter().enumerate() {
                            let sprite = &entry.particle;
                            if let Some(first) = colors {
                                let at = first + 4 * i;
                                block_buffer_memory[at..at + 4]
                                    .copy_from_slice(&sprite.display.color);
                            }
                            if let Some(first) = transforms {
                                let at = first + 16 * i;
                                let dest =
                                    (&mut block_buffer_memory[at..at + 16]).try_into().unwrap();
                                model::instance(
                                    &sprite.display,
                                    &sprite.velocity,
                                    &view,
                                    &style,
                                    dest,
                                );
                            }
                        }
                        crate::graphics::graphics::bind_words(0, &block_buffer_memory);
                        geometry::billboard(graphics_2, shader_id, false, to_draw);
                    }
                }
            }
            with_cloud(this, |c| c.retire_view(draw_list));
        }
    }
}

// SAFETY: the only shared operation is an immutable world query. The
// owner has stopped physics and script execution for this scope. No
// actor, asset lease or particle itself is shared with a worker.
struct Queries(Ptr);
unsafe impl Sync for Queries {}
impl Queries {
    fn cast(&self, characters: bool, mut start: Vec3, mut end: Vec3) -> Option<(i32, Vec3, Vec3)> {
        let mut point = Vec3::ZERO;
        let mut normal = Vec3::ZERO;
        let id = unsafe {
            anonymous_namespace_particle_ray(
                self.0,
                characters,
                std::ptr::from_mut(&mut start).cast(),
                std::ptr::from_mut(&mut end).cast(),
                std::ptr::from_mut(&mut point).cast(),
                std::ptr::from_mut(&mut normal).cast(),
            )
        };
        (id != -1).then_some((id, point, normal))
    }
}

pub(crate) unsafe fn update(this: Ptr, graph: Ptr, dt: f32, time: f32) {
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
        let field = Field {
            dt,
            time,
            gravity: ffi::physics_instance()
                .add(PHYSICS_GRAVITY)
                .cast::<Vec3>()
                .read(),
        };
        let queries = Queries(graph);
        let ray = |characters, from, to| queries.cast(characters, from, to);
        let pending = with_cloud(this, |cloud| cloud.step(field, |m| m.dynamics(), ray));
        for &entity in &pending {
            if let Some(movie) = with_cloud(this, |cloud| cloud.video(entity)) {
                let done = movie.animation.as_ref().is_none_or(|clip| clip.advance(dt));
                with_cloud(this, |cloud| {
                    cloud.advance_video(entity, done, field, movie.dynamics(), ray)
                });
            }
            if let Some(hit) = with_cloud(this, |cloud| cloud.impact(entity)) {
                particle_apply_hits(hit, graph);
            }
            with_cloud(this, |cloud| cloud.expire(entity));
        }
        with_cloud(this, |cloud| cloud.recycle(pending));
    }
}

pub(crate) unsafe fn initialize_particle_system_particle_system(this: Ptr, as_data: Ptr) {
    unsafe {
        ffi::init_as_context(
            this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT),
            c_text(c"particle_system"),
            as_data,
        );
        zero_bytes(this.add(PARTICLE_SYSTEM_AS_FUNCS), 4);
        this.add(CLOUD).cast::<Box<Effects>>().write(Box::default());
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
        let media = Media::acquire(particle_type_ref);
        let a = ffi::asset_ref_star(particle_type_ref);
        let emitter = model::Emitter {
            size: a.add(PARTICLE_TYPE_SIZE_RANGE).cast::<[f32; 2]>().read(),
            speed: a
                .add(PARTICLE_TYPE_ROTATION_RANGE)
                .cast::<[f32; 2]>()
                .read(),
            low: a.add(PARTICLE_TYPE_COLOR_RANGE).cast::<[f32; 4]>().read(),
            high: a
                .add(PARTICLE_TYPE_COLOR_RANGE + 16)
                .cast::<[f32; 4]>()
                .read(),
            ramp: a.add(PARTICLE_TYPE_OPACITY_RAMP_TIME).cast::<f32>().read(),
            no_rotation: a.add(PARTICLE_TYPE_NO_ROTATION).read() != 0,
        };
        let mut state = model::State::default();
        model::emit(
            &mut state,
            &emitter,
            &pos.cast::<Vec3>().read_unaligned(),
            &vel.cast::<Vec3>().read_unaligned(),
            &tint.cast::<Vec3>().read_unaligned(),
        );
        let video = media.animation.is_some();
        with_cloud(this, |cloud| cloud.spawn(state, media, video))
    }
}

pub(crate) unsafe extern "C" fn particle_system_connect_particles(this: Ptr, a: u32, b: u32) {
    unsafe { with_cloud(this, |cloud| cloud.connect(a, b)) }
}

pub(crate) unsafe extern "C" fn particle_system_tint_particle(this: Ptr, id: u32, color: Ptr) {
    unsafe {
        let tint = color.cast::<Vec3>().read_unaligned();
        with_cloud(this, |cloud| cloud.tint(id, tint))
    }
}

pub(crate) unsafe extern "C" fn destroy_particle_system_particle_system(this: Ptr) {
    unsafe {
        drop(this.add(CLOUD).cast::<Box<Effects>>().read());
        release_context(this.add(PARTICLE_SYSTEM_SCRIPT_CONTEXT));
    }
}
unsafe extern "C" {
    #[link_name = "_ZN9ASContextD1Ev"]
    fn release_context(p: Ptr);
}

fn quad_layout() -> super::vertex_layout::Layout {
    super::vertex_layout::cached!(layout, {
        layout.float_at(c"vertex_attrib", 0, 3, 8);
        layout.float(c"tex_coord_attrib", 0, 2);
    })
}

fn particle_layout() -> super::vertex_layout::Layout {
    super::vertex_layout::cached!(layout, {
        layout.float_at(c"vertex_attrib", 0, 3, 8);
        layout.float(c"tex_coord_attrib", 0, 2);
        layout.float_at(c"normal_attrib", 0, 3, 32);
        layout.float_at(c"tangent_attrib", 0, 3, 20);
    })
}
