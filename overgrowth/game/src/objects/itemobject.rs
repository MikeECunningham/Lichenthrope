//! Objects/itemobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: itemobject.cpp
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
#[path = "bindings/itemobject.rs"]
mod ffi;
mod proxy;
mod sweep;
mod updates;
use crate::item_motion::{self as motion, Matrix};
use crate::movement::Vec3;
use crate::scripting::angelscript::callable::HostCall;

use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

pub(crate) const ITEM_OBJECT_BULLET_OBJECT: usize = 3440;
const ITEM_OBJECT_ITEM_REF: usize = 3368;
const ITEM_OBJECT_STUCK_IN_ENVIRONMENT: usize = 3576;
const ITEM_OBJECT_THROWN: usize = 916;
const OBJECT_SCENEGRAPH: usize = 344;
const ITEM_OBJECT_OLD_LIN_VEL: usize = 3552;
const COLLIDE_INFO_NORMAL: usize = 0;
const COLLIDE_INFO_TRUE_IMPACT: usize = 12;
const ITEM_OBJECT_IMPACT_SOUND_DELAY: usize = 3416;
const MATERIAL_PARTICLE_PARTICLE_PATH: usize = 0;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const MATERIAL_EVENT_SOUNDGROUP: usize = 8;
const SOUND_GROUP_PLAY_INFO_GAIN: usize = 24;
const SOUND_GROUP_PLAY_INFO_PITCH_SHIFT: usize = 36;
const SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK: usize = 200;
const SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION: usize = 12;
const SOUND_GROUP_PLAY_INFO_MAX_GAIN: usize = 28;
const MATERIAL_EVENT_ATTACHED: usize = 40;
const ITEM_OBJECT_ATTACHED_SOUNDS: usize = 3392;
const SOUND_GROUP_PLAY_INFO_FILTER_INFO: usize = 152;
const FILTER_INFO_PATH: usize = 0;
const FILTER_INFO_TYPE: usize = 36;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const ITEM_OBJECT_OFC: usize = 3352;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const ITEM_OBJECT_DISPLAY_PHYS_OFFSET: usize = 3468;
const BULLET_OBJECT_KEEP_HISTORY: usize = 229;
const ITEM_OBJECT_MODEL_ID: usize = 3348;
const ITEM_OBJECT_PHYS_OFFSET: usize = 3456;
const MODEL_OLD_CENTER: usize = 624;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const BULLET_OBJECT_BODY: usize = 152;
const SCENE_GRAPH_ABSTRACT_BULLET_WORLD: usize = 33408;
const ITEM_OBJECT_ABSTRACT_BULLET_OBJECT: usize = 3448;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const SCENE_GRAPH_FLARES: usize = 56;
const ITEM_OBJECT_FLARE: usize = 3680;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const OBJECT_BOX: usize = 64;
const BOX_CENTER: usize = 0;
const BOX_DIMS: usize = 12;
const MODEL_VERTICES: usize = 8;
const ITEM_OBJECT_LAST_HELD_CHAR_ID: usize = 656;
const ITEM_OBJECT_ACTIVE_TIME: usize = 920;
const ITEM_OBJECT_SUN_RAY_CLEAR: usize = 924;
const ITEM_OBJECT_NEW_CLEAR: usize = 928;
const ITEM_OBJECT_SHADOW_GROUP_ID: usize = 1144;
const ITEM_OBJECT_WHOOSH_SOUND_HANDLE: usize = 3384;
const ITEM_OBJECT_WHOOSH_SOUND_DELAY: usize = 3420;
const ITEM_OBJECT_WHOOSH_VOLUME: usize = 3424;
const ITEM_OBJECT_WHOOSH_PITCH: usize = 3428;
const ITEM_OBJECT_USING_PHYSICS: usize = 3432;
const ITEM_OBJECT_INTERP_COUNT: usize = 3480;
const ITEM_OBJECT_INTERP_PERIOD: usize = 3484;
const ITEM_OBJECT_STICKING_COLLISION_OCCURED: usize = 3577;
const ITEM_OBJECT_FLASHING: usize = 3688;
const ITEM_OBJECT_FLASH_PROGRESS: usize = 3692;
const ITEM_OBJECT_FLASH_DELAY: usize = 3696;
const ITEM_OBJECT_CHAR_IMPACT_DELAY: usize = 3728;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const ITEM_OBJECT_BATCH: usize = 1176;
const DRAW_BATCH_GL_STATE: usize = 660;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_BLEND: usize = 2;
const ITEM_OBJECT_DEPTH_BATCH: usize = 2256;
const DRAW_BATCH_USE_CAM_POS: usize = 656;
const DRAW_BATCH_USE_LIGHT: usize = 658;
const DRAW_BATCH_TEXTURE_REF: usize = 920;
const ITEM_OBJECT_TEXTURE_SPATTERDECAL: usize = 3736;
const ITEM_OBJECT_BLOOD_SURFACE: usize = 960;
const OBJECT_ENABLED: usize = 45;
const FLARE_VISIBLE_MULT: usize = 96;
const FLARE_POSITION: usize = 24;
const FLARE_SIZE_MULT: usize = 92;
const FLARE_DISTANT: usize = 56;
const FLARE_COLOR: usize = 68;
const ITEM_OBJECT_NETWORK_ITEM_BUFFER: usize = 3784;
const ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME: usize = 4248;
const ITEM_OBJECT_NETWORK_ITEM_LAST_SRC: usize = 4252;
const ITEM_OBJECT_NETWORK_ITEM_LAST_POSITION: usize = 4256;
const ITEM_OBJECT_TRANSFORM: usize = 672;
const ITEM_OBJECT_OLD_ANG_VEL: usize = 3564;
const ITEM_OBJECT_STUCK_POS: usize = 3580;
const ITEM_OBJECT_STUCK_VERT: usize = 3592;
const ITEM_OBJECT_STUCK_COLLIDE_INFO: usize = 3660;
const ITEM_OBJECT_OLD_TRANSFORM: usize = 3488;
const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_NORMALS: usize = 428;
const MODEL_VBO_FACES: usize = 548;
const MODEL_FACES: usize = 200;
const SCENE_GRAPH_SKY: usize = 48;
const ITEM_OBJECT_LAST_SUN_CHECKED: usize = 932;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const TIMER_UPDATES_SINCE_LAST_FRAME: usize = 28;
const ITEM_OBJECT_READERS: usize = 3704;
const ITEM_OBJECT_SCRIPT_READER_HOLDING: usize = 89;
const ITEM_OBJECT_SCRIPT_READER_STUCK: usize = 90;
const OBJECT_OBJ_FILE: usize = 144;
const ITEM_OBJECT_COLOR_TINT_COMPONENT: usize = 880;
const ITEM_OBJECT_STUCK_TRANSFORM: usize = 3596;
const MODEL_AUX: usize = 176;
const CONTACT_INFO_CALLBACK_CONTACT_INFO: usize = 24;
const CONTACT_INFO_OBJECT: usize = 0;
const ITEM_OBJECT_SCRIPT_READER_CONSTRAINT: usize = 16;
const ITEM_OBJECT_SCRIPT_READER_CHAR_ID: usize = 92;
const GRAPHICS_CONFIG: usize = 100;
const ITEM_OBJECT_STATE: usize = 912;
const MOVEMENT_OBJECT_NETWORK_PROXY: usize = 1584;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const ITEM_OBJECT_USE_TANGENT: usize = 873;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const DRAW_BATCH_SHADER_ID: usize = 916;
const BLOOD_SURFACE_BLOOD_TEX: usize = 4;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER: usize = 136;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const ITEM_OBJECT_TAA_TRANSFORM_FRAME: usize = 864;
const ITEM_OBJECT_TAA_HAVE_PREV: usize = 872;
const ITEM_OBJECT_TAA_TRANSFORMS: usize = 736;
const BULLET_OBJECT_TRANSFORM: usize = 0;
const BULLET_OBJECT_OLD_TRANSFORM: usize = 64;
const TIMER_GAME_TIME: usize = 16;
const OBJECT_SP: usize = 360;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ASSET_PATH: usize = 16;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const ITEM_OBJECT_TEXTURES: usize = 1152;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const OBJECT_FILE_COLOR_MAP: usize = 88;
const OBJECT_FILE_NORMAL_MAP: usize = 120;
const OBJECT_FILE_SHARPNESS_MAP: usize = 248;
const ITEM_OBJECT_SHADER: usize = 3752;
const ITEM_OBJECT_BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER_ITEM_OBJECT: usize = 8;
const K_THROWN: u32 = 1u32;
const K_THROWN_STRAIGHT: u32 = 2u32;
const K_BOUNCED: u32 = 3u32;
const SIMPLE_FILTER: u32 = 0u32;
const BW_ABSTRACT_ITEM: u32 = 32u32;
const CF_NO_CONTACT_RESPONSE: u32 = 4u32;
const K_ALL: u32 = 7u32;
const K_SAFE: u32 = 0u32;
const CAN_SCALE: u32 = 4u32;
const K_FULL_DRAW: u32 = 4u32;
const EDF_FILE_PATH: u32 = 9u32;
const K_LIGHT_WEIGHT: u32 = 0u32;
const K_MEDIUM_WEIGHT: u32 = 1u32;
const K_HEAVY_WEIGHT: u32 = 2u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const K_NONE: u32 = 0u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const WEAPON: u32 = 1u32;
const FADE: u32 = 2u32;
const HEAVY: u32 = 0u32;
const MDL_CENTER: u32 = 1u32;
const MDL_USE_TANGENT: u32 = 8u32;
const PX_SRGB: u32 = 1u32;
const K_PRELOAD_TYPE_ALL: u32 = 127u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;
const AT_SHEATHE: u32 = 1u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;

unsafe fn item_offset(out: Ptr, src: Ptr, offset: Ptr, to_body: bool) {
    unsafe {
        let mut result = [0.; 16];
        motion::transform(&*src.cast(), &*offset.cast(), to_body, &mut result);
        out.cast::<Matrix>().write(result);
    }
}

// ItemObject::WakeUpPhysics
pub(crate) unsafe extern "C" fn item_object_wake_up_physics(this: Ptr) {
    unsafe {
        ffi::bullet_object_activate(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
    }
}

// ItemObject::item_ref
pub(crate) unsafe extern "C" fn item_object_item_ref(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_OBJECT_ITEM_REF) }
}

// ItemObject::Collided
pub(crate) unsafe extern "C" fn item_object_collided(
    this: Ptr,
    pos: Ptr,
    impulse: f32,
    collide_info: Ptr,
    object: Ptr,
) {
    unsafe {
        if *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() {
            return;
        }
        if ((*this.add(ITEM_OBJECT_THROWN).cast::<u32>() as i32) == (K_THROWN as i32))
            || ((*this.add(ITEM_OBJECT_THROWN).cast::<u32>() as i32) == (K_THROWN_STRAIGHT as i32))
        {
            *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_BOUNCED;
        }
        if (ffi::scene_graph_get_material_sharp_penetration(
            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
            pos,
            this,
        ) > 0.0f32)
            && !ffi::item_object_is_constrained(this)
        {
            let vert: i32 = ffi::item_object_get_closest_vert(this, pos);
            if {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                (vert >= 0i32)
                    && motion::embed(
                        ffi::item_object_get_vert_sharpness(this, vert),
                        &*tmp_2
                            .create(|dst| {
                                ffi::item_object_model_to_world_pos(
                                    this,
                                    tmp.create(|dst| {
                                        ffi::item_object_get_vert_pos(this, vert).store(dst);
                                    }),
                                )
                                .store(dst);
                            })
                            .cast::<Vec3>(),
                        &*tmp_3
                            .create(|dst| {
                                ffi::bullet_object_get_position(
                                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                                )
                                .store(dst);
                            })
                            .cast::<Vec3>(),
                        &*this.add(ITEM_OBJECT_OLD_LIN_VEL).cast::<Vec3>(),
                        &*collide_info.add(COLLIDE_INFO_NORMAL).cast::<Vec3>(),
                    )
            } {
                ffi::item_object_sticking_collision_occured(this, pos, vert, collide_info);
                ffi::item_object_play_impact_sound(
                    this,
                    pos,
                    collide_info.add(COLLIDE_INFO_NORMAL),
                    ffi::bullet_object_get_mass(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()),
                );
                return;
            }
        }
        if !(*collide_info.add(COLLIDE_INFO_TRUE_IMPACT).cast::<bool>()) {
            return;
        }
        let effect: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            motion::impact(
                &*tmp_4
                    .create(|dst| {
                        ffi::bullet_object_get_linear_velocity(object).store(dst);
                    })
                    .cast::<Vec3>(),
                *this.add(ITEM_OBJECT_IMPACT_SOUND_DELAY).cast::<f32>(),
                impulse,
            )
        };
        if effect == 0i32 {
            return;
        }
        if effect == 2i32 {
            ffi::item_object_play_impact_sound(
                this,
                pos,
                collide_info.add(COLLIDE_INFO_NORMAL),
                impulse,
            );
        }
        let mp: Ptr = {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::scene_graph_get_material_particle(
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"skid"));
                }),
                pos,
            )
        };
        if mp.is_null() || view::characters(mp.add(MATERIAL_PARTICLE_PARTICLE_PATH)).is_empty() {
            return;
        }
        let particle_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let particle_pos = particle_pos_storage.create(|dst| {
            copy_bytes(pos, dst, 12);
        });
        let vel_storage = std::pin::pin!(Storage::<12>::new(None));
        let vel = vel_storage.create(|dst| {
            (view::Components::<3>([0.0f32, 1.0f32, 0.0f32])).store(dst);
        });
        let tint_storage = std::pin::pin!(Storage::<12>::new(None));
        let tint = tint_storage.create(|dst| {
            ffi::scene_graph_get_color_at_point(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), pos)
                .store(dst);
        });
        ffi::particle_system_make_particle(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                .cast::<Ptr>(),
            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
            mp.add(MATERIAL_PARTICLE_PARTICLE_PATH),
            particle_pos,
            vel,
            tint,
        );
    }
}

// ItemObject::GetLinearVelocity
pub(crate) unsafe extern "C" fn item_object_get_linear_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        ffi::bullet_object_get_linear_velocity(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
    }
}

// ItemObject::GetAngularVelocity
pub(crate) unsafe extern "C" fn item_object_get_angular_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        ffi::bullet_object_get_angular_velocity(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
    }
}

// ItemObject::SetAngularVelocity
pub(crate) unsafe extern "C" fn item_object_set_angular_velocity(
    this: Ptr,
    mut vel: crate::view::Components<3>,
) {
    let vel = (&raw mut vel).cast::<u8>();
    unsafe {
        ffi::bullet_object_set_damping(
            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            0.0f32,
            0.0f32,
        );
        ffi::bullet_object_set_angular_velocity(
            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            vel,
        );
    }
}

// ItemObject::HandleItemObjectMaterialEvent
pub(crate) unsafe extern "C" fn item_object_handle_item_object_material_event(
    this: Ptr,
    the_event: Ptr,
    normal: Ptr,
    event_pos: Ptr,
    gain: f32,
    pitch_shift: f32,
) {
    unsafe {
        let me: Ptr = ffi::scene_graph_get_material_event(
            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
            the_event,
            event_pos,
            ffi::item_get_sound_modifier(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF))),
            this,
        );
        if !me.is_null() && !(view::characters(me.add(MATERIAL_EVENT_SOUNDGROUP)).is_empty()) {
            let occlusion_storage = std::pin::pin!(Storage::<12>::new(None));
            let occlusion = occlusion_storage.create(|dst| {
                (view::Components::<3>::splat(0.0)).store(dst);
            });
            let mut play_delay: u32 = 0i32 as u32;
            let dist_filter: f32 = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                motion::spatial(
                    &*event_pos.cast::<Vec3>(),
                    &*normal.cast::<Vec3>(),
                    &*tmp
                        .create(|dst| {
                            ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                        })
                        .cast::<Vec3>(),
                    &mut play_delay,
                    &mut *occlusion.cast::<Vec3>(),
                )
            };
            let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let sgr = sgr_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    me.add(MATERIAL_EVENT_SOUNDGROUP),
                );
            });
            let sgpi_storage =
                std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
            let sgpi = sgpi_storage.create(|dst| {
                ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(sgr), event_pos);
            });
            *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() = gain;
            *sgpi.add(SOUND_GROUP_PLAY_INFO_PITCH_SHIFT).cast::<f32>() = pitch_shift;
            *sgpi.add(SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>() =
                ffi::sdl_ts_get_ticks().wrapping_add(play_delay);
            view::Components::<3>::load(occlusion)
                .store(sgpi.add(SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION));
            if dist_filter < 1.0f32 {
                *sgpi.add(SOUND_GROUP_PLAY_INFO_MAX_GAIN).cast::<f32>() = 1.0f32 - dist_filter;
                let mut sound_handle: u64 = ffi::threaded_sound_create_handle(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    c_text(c"HandleItemObjectMaterialEvent"),
                );
                ffi::threaded_sound_play_group(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    (&raw mut sound_handle).cast::<u8>(),
                    sgpi,
                );
                if *me.add(MATERIAL_EVENT_ATTACHED).cast::<bool>() {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back(
                            this.add(ITEM_OBJECT_ATTACHED_SOUNDS),
                            tmp_2.put(sound_handle as i32),
                        );
                    }
                }
            }
            if dist_filter > 0.0f32 {
                ffi::basic_string_assign(
                    sgpi.add(SOUND_GROUP_PLAY_INFO_FILTER_INFO)
                        .add(FILTER_INFO_PATH),
                    c_text(c"Data/Sounds/filters/dist_lowpass.wav"),
                );
                *sgpi
                    .add(SOUND_GROUP_PLAY_INFO_FILTER_INFO)
                    .add(FILTER_INFO_TYPE)
                    .cast::<u32>() = SIMPLE_FILTER;
                *sgpi.add(SOUND_GROUP_PLAY_INFO_MAX_GAIN).cast::<f32>() = dist_filter;
                let mut sound_handle_2: u64 = ffi::threaded_sound_create_handle(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    c_text(c"HandleItemObjectMaterialEvent"),
                );
                ffi::threaded_sound_play_group(
                    ffi::engine_get_sound(ffi::engine_instance()),
                    (&raw mut sound_handle_2).cast::<u8>(),
                    sgpi,
                );
                if *me.add(MATERIAL_EVENT_ATTACHED).cast::<bool>() {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back(
                            this.add(ITEM_OBJECT_ATTACHED_SOUNDS),
                            tmp_3.put(sound_handle_2 as i32),
                        );
                    }
                }
            }
        }
    }
}

// ItemObject::MakeBulletObject
pub(crate) unsafe extern "C" fn item_object_make_bullet_object(this: Ptr) {
    unsafe {
        if (*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null()
            && !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
        {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                    ffi::bullet_world_create_convex_model(
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                        tmp.create(|dst| {
                            (view::Components::<3>::splat(0.0f32)).store(dst);
                        }),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(
                                dst,
                                (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC)))
                                    .add(OBJECT_FILE_MODEL_NAME),
                            );
                        }),
                        this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                    );
            }
            *((*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_KEEP_HISTORY))
            .cast::<bool>() = true;
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
            );
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_3.create(|dst| {
                    view::Components::<3>::load(model.add(MODEL_OLD_CENTER))
                        .add(view::Components::<3>::load(
                            this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                        ))
                        .store(dst);
                }))
                .store(this.add(ITEM_OBJECT_PHYS_OFFSET));
            }
            *((*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_OWNER_OBJECT))
            .cast::<Ptr>() = this;
            let new_pos_storage = std::pin::pin!(Storage::<12>::new(None));
            let new_pos = {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                new_pos_storage.create(|dst| {
                    view::Components::<3>::load(ffi::object_get_translation(this))
                        .add(view::Components::<3>::load(tmp_4.create(|dst| {
                            ffi::star(
                                dst,
                                ffi::object_get_rotation(this),
                                this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                            );
                        })))
                        .store(dst);
                })
            };
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bullet_object_set_transform(
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp_5.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(new_pos).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                    tmp_6.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                    }),
                    tmp_7.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    }),
                );
            }
            ffi::bullet_object_set_mass(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                ffi::item_get_mass(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF))),
            );
            ffi::bt_collision_object_set_ccd_motion_threshold(
                *((*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                1E-6_f32,
            );
            ffi::bt_collision_object_set_ccd_swept_sphere_radius(
                *((*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                0.05_f32,
            );
            {
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>() =
                    ffi::bullet_world_create_convex_model_2(
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                        .cast::<Ptr>(),
                        tmp_8.create(|dst| {
                            (view::Components::<3>::splat(0.0f32)).store(dst);
                        }),
                        tmp_9.create(|dst| {
                            ffi::init_basic_string_2(
                                dst,
                                (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC)))
                                    .add(OBJECT_FILE_MODEL_NAME),
                            );
                        }),
                        this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                        BW_ABSTRACT_ITEM as u8,
                    );
            }
            ffi::bt_collision_object_set_collision_flags(
                *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                    .add(BULLET_OBJECT_BODY))
                .cast::<Ptr>(),
                ffi::bt_collision_object_get_collision_flags(
                    *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                        .add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                ) | (CF_NO_CONTACT_RESPONSE as i32),
            );
            *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_KEEP_HISTORY))
            .cast::<bool>() = true;
            *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_OWNER_OBJECT))
            .cast::<Ptr>() = this;
            {
                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bullet_object_set_transform(
                    *this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp_10.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(new_pos).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                    tmp_11.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                    }),
                    tmp_12.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    }),
                );
            }
            ffi::bt_collision_object_set_interpolation_world_transform(
                *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                    .add(BULLET_OBJECT_BODY))
                .cast::<Ptr>(),
                ffi::bt_collision_object_get_world_transform(
                    *((*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>())
                        .add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                ),
            );
            ffi::bullet_object_activate(
                *this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>(),
            );
        }
    }
}

// ItemObject::Initialize
pub(crate) unsafe extern "C" fn item_object_initialize(this: Ptr) -> bool {
    unsafe {
        *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() =
            ffi::scene_graph_link_update_object(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), this);
        ffi::item_object_make_bullet_object(this);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            *this.add(ITEM_OBJECT_FLARE).cast::<Ptr>() = ffi::flares_make_flare(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES),
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(ffi::object_get_translation(this), dst, 12);
                })),
                1.0f32,
                true,
            );
        }
        ffi::item_object_moved(this, K_ALL);
        ffi::bullet_object_update_transform(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
        let item_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let min_storage = std::pin::pin!(Storage::<12>::new(None));
        let min = min_storage.create(|dst| {
            copy_bytes(item_model.add(MODEL_MIN_COORDS), dst, 12);
        });
        let max_storage = std::pin::pin!(Storage::<12>::new(None));
        let max = max_storage.create(|dst| {
            copy_bytes(item_model.add(MODEL_MAX_COORDS), dst, 12);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::star_2(
                    dst,
                    tmp_2.create(|dst| {
                        view::Components::<3>::load(max)
                            .add(view::Components::<3>::load(min))
                            .store(dst);
                    }),
                    0.5f32,
                );
            }))
            .store(this.add(OBJECT_BOX).add(BOX_CENTER));
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_4.create(|dst| {
                view::Components::<3>::load(max)
                    .sub(view::Components::<3>::load(min))
                    .store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        true
    }
}

// ItemObject::GetTransformedVertex
pub(crate) unsafe extern "C" fn item_object_get_transformed_vertex(
    this: Ptr,
    vert_id: i32,
) -> crate::view::Components<3> {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let tmp = std::pin::pin!(Storage::<64>::new(None));
        let transform: Ptr = tmp.create(|dst| {
            ffi::bullet_object_get_transform(
                dst,
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            );
        });
        let vec_storage = std::pin::pin!(Storage::<12>::new(None));
        let vec = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            vec_storage.create(|dst| {
                ffi::mat4_star(
                    transform,
                    tmp_2.create(|dst| {
                        (view::Components::<3>([
                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                .get(vert_id.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>(),
                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                .get(vert_id.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                            .cast::<f32>(),
                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                .get(vert_id.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                            .cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                )
                .store(dst);
            })
        };
        crate::view::Components::<3>::load(vec)
    }
}

// ItemObject::ItemObject
pub(crate) unsafe extern "C" fn initialize_item_object_item_object(this: Ptr) {
    unsafe {
        *this.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_SAFE;
        *this.add(ITEM_OBJECT_ACTIVE_TIME).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_SUN_RAY_CLEAR).cast::<f32>() = -1.0f32;
        *this.add(ITEM_OBJECT_NEW_CLEAR).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_SHADOW_GROUP_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ITEM_OBJECT_WHOOSH_SOUND_HANDLE).cast::<u64>() = 0i32 as u64;
        *this.add(ITEM_OBJECT_IMPACT_SOUND_DELAY).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_WHOOSH_SOUND_DELAY).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_WHOOSH_VOLUME).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_WHOOSH_PITCH).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_USING_PHYSICS).cast::<bool>() = true;
        *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>() = NULL;
        *this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>() = NULL;
        *this.add(ITEM_OBJECT_INTERP_COUNT).cast::<i32>() = 1i32;
        *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>() = 1i32;
        *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() = false;
        *this
            .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
            .cast::<bool>() = false;
        *this.add(ITEM_OBJECT_FLARE).cast::<Ptr>() = NULL;
        *this.add(ITEM_OBJECT_FLASHING).cast::<bool>() = false;
        *this.add(ITEM_OBJECT_FLASH_PROGRESS).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_FLASH_DELAY).cast::<f32>() = 0.0f32;
        *this.add(ITEM_OBJECT_CHAR_IMPACT_DELAY).cast::<f32>() = 0.0f32;
        *this.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
        {
            let place = this.add(OBJECT_PERMISSION_FLAGS);
            *place.cast::<i32>() = *place.cast::<i32>() & !(CAN_SCALE as i32);
        };
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = true;
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = true;
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = true;
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = false;
        ffi::gl_state_assign(
            this.add(ITEM_OBJECT_DEPTH_BATCH).add(DRAW_BATCH_GL_STATE),
            this.add(ITEM_OBJECT_BATCH).add(DRAW_BATCH_GL_STATE),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(ITEM_OBJECT_BATCH),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"fade"));
                }),
                0.0f32,
            );
        }
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_USE_CAM_POS)
            .cast::<bool>() = true;
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_USE_LIGHT)
            .cast::<bool>() = true;
        let ti: Ptr = ffi::textures_instance();
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(16),
                tmp_2.create(|dst| {
                    ffi::textures_get_blank_texture_ref(dst, ti);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(20),
                tmp_3.create(|dst| {
                    ffi::textures_get_blank_texture_ref(dst, ti);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign(
                this.add(ITEM_OBJECT_TEXTURE_SPATTERDECAL),
                tmp_5.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Textures/spatterdecal.tga"));
                        }),
                    );
                }),
            );
        }
    }
}

// ItemObject::~ItemObject
pub(crate) unsafe extern "C" fn destroy_item_object_item_object(this: Ptr) {
    unsafe {
        ffi::item_object_invalidate_readers(this);
        ffi::bullet_world_remove_object(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            this.add(ITEM_OBJECT_BULLET_OBJECT),
        );
        if !(*this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
                this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT),
            );
            *this.add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT).cast::<Ptr>() = NULL;
        }
        if !(*this.add(ITEM_OBJECT_FLARE).cast::<Ptr>()).is_null() {
            ffi::flares_delete_flare(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES),
                *this.add(ITEM_OBJECT_FLARE).cast::<Ptr>(),
            );
        }
        if ffi::threaded_sound_is_handle_valid(
            ffi::engine_get_sound(ffi::engine_instance()),
            this.add(ITEM_OBJECT_WHOOSH_SOUND_HANDLE),
        ) {
            ffi::threaded_sound_stop(
                ffi::engine_get_sound(ffi::engine_instance()),
                this.add(ITEM_OBJECT_WHOOSH_SOUND_HANDLE),
            );
        }
        ffi::blood_surface_dispose(this.add(ITEM_OBJECT_BLOOD_SURFACE));
    }
}

// ItemObject::Moved
pub(crate) unsafe extern "C" fn item_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if !(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            let new_pos_storage = std::pin::pin!(Storage::<12>::new(None));
            let new_pos = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                new_pos_storage.create(|dst| {
                    view::Components::<3>::load(ffi::object_get_translation(this))
                        .add(view::Components::<3>::load(tmp.create(|dst| {
                            ffi::star(
                                dst,
                                ffi::object_get_rotation(this),
                                this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                            );
                        })))
                        .store(dst);
                })
            };
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bullet_object_set_transform(
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp_2.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(new_pos).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                    tmp_3.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                    }),
                    tmp_4.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                ffi::bullet_object_set_linear_velocity(
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp_5.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                ffi::bullet_object_set_angular_velocity(
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp_6.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            }
            ffi::bullet_object_update_transform(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            ffi::bullet_object_activate(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_THROWN;
            if *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() {
                ffi::bullet_world_link_object(
                    *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                );
            }
            *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() = false;
            *this
                .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
                .cast::<bool>() = false;
        }
    }
}

// ItemObject::Reset
pub(crate) unsafe extern "C" fn item_object_reset(this: Ptr) {
    unsafe {
        ffi::item_object_moved(this, K_ALL);
        ffi::blood_surface_clean_blood(this.add(ITEM_OBJECT_BLOOD_SURFACE));
    }
}

// ItemObject::Dispose
pub(crate) unsafe extern "C" fn item_object_dispose(this: Ptr) {
    unsafe {
        ffi::object_dispose(this);
        ffi::item_object_invalidate_readers(this);
    }
}

// ItemObject::CleanBlood
pub(crate) unsafe extern "C" fn item_object_clean_blood(this: Ptr) {
    unsafe {
        ffi::blood_surface_clean_blood(this.add(ITEM_OBJECT_BLOOD_SURFACE));
    }
}

// ItemObject::SetLinearVelocity
pub(crate) unsafe extern "C" fn item_object_set_linear_velocity(
    this: Ptr,
    mut vel: crate::view::Components<3>,
) {
    let vel = (&raw mut vel).cast::<u8>();
    unsafe {
        ffi::bullet_object_set_linear_velocity(
            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            vel,
        );
    }
}

// ItemObject::UpdateGlint

// The glint that runs along a blade now and then. Its flare starts as a
// "distant" one at full strength (a sun): this keeps it hidden between glints

// ItemObject::ReceiveNetworkTransform
pub(crate) unsafe extern "C" fn item_object_receive_network_transform(
    this: Ptr,
    host_walltime: f32,
    model_transform: Ptr,
) {
    unsafe { proxy::receive(this, host_walltime, &*model_transform.cast()) }
}

// ItemObject::Update
pub(crate) unsafe extern "C" fn item_object_update(this: Ptr, timestep: f32) {
    unsafe {
        if ffi::online_is_client(ffi::online_instance()) {
            updates::glint(this, timestep);
            proxy::update(this);
        } else {
            updates::local(this, timestep);
        }
    }
}

// ItemObject::SetThrown
pub(crate) unsafe extern "C" fn item_object_set_thrown(this: Ptr) {
    unsafe {
        *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_THROWN;
        ffi::online_queue_item_launch(ffi::online_instance(), ffi::object_get_id(this));
    }
}

// ItemObject::SetThrownStraight
pub(crate) unsafe extern "C" fn item_object_set_thrown_straight(this: Ptr) {
    unsafe {
        *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_THROWN_STRAIGHT;
        ffi::online_queue_item_launch(ffi::online_instance(), ffi::object_get_id(this));
    }
}

// DrawItemModel
pub(crate) unsafe extern "C" fn draw_item_model(
    model: Ptr,
    graphics: Ptr,
    _shaders: Ptr,
    shader: i32,
) {
    unsafe {
        let _p533 = crate::graphics::frame_timers::gpu_zone(c"DrawItemModel");
        if !(*model.add(MODEL_VBO_LOADED).cast::<bool>()) {
            ffi::model_create_vbo(model);
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the item layout
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vertex_attrib"), 0i32 as u32, 3i32);
            ffi::vertex_layout_add(layout, c_text(c"tex_coord_attrib"), 1i32 as u32, 2i32);
            ffi::vertex_layout_add(layout, c_text(c"normal_attrib"), 2i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<24>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<Ptr>() = model.add(MODEL_VBO_VERTICES);
                *dst.add(8).cast::<Ptr>() = model.add(MODEL_VBO_TEX_COORDS);
                *dst.add(16).cast::<Ptr>() = model.add(MODEL_VBO_NORMALS);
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
            4i32 as u32,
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

// ItemObject::Draw
pub(crate) unsafe extern "C" fn item_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_item_object_draw().cast::<bool>() {
            return;
        }
        let cam: Ptr = ffi::active_cameras_get();
        let proj_view_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_view_matrix = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            proj_view_matrix_storage.create(|dst| {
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
        ffi::item_object_draw_item(this, proj_view_matrix, K_FULL_DRAW);
    }
}

// ItemObject::PreDrawFrame
pub(crate) unsafe extern "C" fn item_object_pre_draw_frame(this: Ptr, _curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_item_object_pre_draw_frame().cast::<bool>() {
            return;
        }
        let _p568 = crate::graphics::frame_timers::gpu_zone(c"ItemObject::PreDrawFrame");
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(8),
                tmp.create(|dst| {
                    ffi::sky_get_specular_cube_map_texture(
                        dst,
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                }),
            );
        }
        *this.add(ITEM_OBJECT_SHADOW_GROUP_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::blood_surface_pre_draw_frame(
            this.add(ITEM_OBJECT_BLOOD_SURFACE),
            (ffi::textures_get_width(
                ffi::textures_instance(),
                this.add(ITEM_OBJECT_BATCH).add(DRAW_BATCH_TEXTURE_REF),
            ))
            .wrapping_div(4i32),
            (ffi::textures_get_height(
                ffi::textures_instance(),
                this.add(ITEM_OBJECT_BATCH).add(DRAW_BATCH_TEXTURE_REF),
            ))
            .wrapping_div(4i32),
        );
        let avg_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let avg_pos = avg_pos_storage.create(|dst| {
            ffi::item_object_get_physics_position(this).store(dst);
        });
        static mut sun_check_threshold: f32 = 0.5f32;
        if view::Components::<3>::load(avg_pos)
            .sub(view::Components::<3>::load(
                this.add(ITEM_OBJECT_LAST_SUN_CHECKED),
            ))
            .length_squared()
            > sun_check_threshold
        {
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                *this.add(ITEM_OBJECT_NEW_CLEAR).cast::<f32>() =
                    if ffi::bullet_world_check_ray_collision(
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                        avg_pos,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(avg_pos)
                                .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::star_2(
                                        dst,
                                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_PRIMARY_LIGHT))
                                        .add(SCENE_LIGHT_POS),
                                        1000_f32,
                                    );
                                })))
                                .store(dst);
                        }),
                    ) == NULL
                    {
                        1.0f32
                    } else {
                        0.0f32
                    };
            }
            view::Components::<3>::load(avg_pos).store(this.add(ITEM_OBJECT_LAST_SUN_CHECKED));
        }
        if *this.add(ITEM_OBJECT_SUN_RAY_CLEAR).cast::<f32>() >= 0.0f32 {
            *this.add(ITEM_OBJECT_SUN_RAY_CLEAR).cast::<f32>() = ffi::mix(
                *this.add(ITEM_OBJECT_NEW_CLEAR).cast::<f32>(),
                *this.add(ITEM_OBJECT_SUN_RAY_CLEAR).cast::<f32>(),
                crate::math::scalar::power(
                    0.95_f32,
                    *ffi::global_game_timer()
                        .add(TIMER_UPDATES_SINCE_LAST_FRAME)
                        .cast::<i32>(),
                ),
            );
        } else {
            *this.add(ITEM_OBJECT_SUN_RAY_CLEAR).cast::<f32>() =
                *this.add(ITEM_OBJECT_NEW_CLEAR).cast::<f32>();
        }
    }
}

// ItemObject::DrawDepthMap
pub(crate) unsafe extern "C" fn item_object_draw_depth_map(
    this: Ptr,
    proj_view_matrix: Ptr,
    _cull_planes: Ptr,
    _num_cull_planes: i32,
    draw_type: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_item_object_draw_depth_map().cast::<bool>() {
            return;
        }
        ffi::item_object_draw_item(this, proj_view_matrix, draw_type);
    }
}

// ItemObject::model_id
pub(crate) unsafe extern "C" fn item_object_model_id(this: Ptr) -> i32 {
    unsafe { *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>() }
}

// ItemObject::AddReader
pub(crate) unsafe extern "C" fn item_object_add_reader(this: Ptr, mut reader: Ptr) {
    unsafe {
        if *reader.add(ITEM_OBJECT_SCRIPT_READER_HOLDING).cast::<bool>() {
            let to_invalidate_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
            let to_invalidate = to_invalidate_storage.create(|dst| {
                ffi::init_list(dst);
            });
            {
                let range2: Ptr = this.add(ITEM_OBJECT_READERS);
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
                        let reader_2: Ptr = ffi::list_iterator_star(begin2);
                        {
                            if *((*reader_2.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_STUCK))
                                .cast::<bool>()
                                || *((*reader_2.cast::<Ptr>())
                                    .add(ITEM_OBJECT_SCRIPT_READER_HOLDING))
                                .cast::<bool>()
                            {
                                ffi::list_push_back(to_invalidate, reader_2);
                            }
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
            {
                let range2_2: Ptr = to_invalidate;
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
                        let iter: Ptr = ffi::list_iterator_star(begin2_2);
                        {
                            ffi::item_object_script_reader_invalidate(*iter.cast::<Ptr>());
                        }
                    }
                    ffi::list_iterator_next(begin2_2);
                }
            }
        }
        ffi::list_push_back(
            this.add(ITEM_OBJECT_READERS),
            (&raw mut reader).cast::<u8>(),
        );
    }
}

// ItemObject::RemoveReader
pub(crate) unsafe extern "C" fn item_object_remove_reader(this: Ptr, mut reader: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            iter_storage.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        ffi::list_begin(dst, this.add(ITEM_OBJECT_READERS));
                    }),
                    tmp_2.create(|dst| {
                        ffi::list_end(dst, this.add(ITEM_OBJECT_READERS));
                    }),
                    (&raw mut reader).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_3.create(|dst| {
                    ffi::list_end(dst, this.add(ITEM_OBJECT_READERS));
                }),
            )
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                tmp_5.create(|dst| {
                    ffi::list_erase(
                        dst,
                        this.add(ITEM_OBJECT_READERS),
                        tmp_4.create(|dst| {
                            ffi::init_list_const_iterator(dst, iter);
                        }),
                    );
                });
            }
        }
    }
}

// ItemObject::SetPosition
pub(crate) unsafe extern "C" fn item_object_set_position(this: Ptr, pos: Ptr) {
    unsafe {
        if !(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            ffi::bullet_object_set_position(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                pos,
            );
        }
    }
}

// ItemObject::GetPhysicsPosition
pub(crate) unsafe extern "C" fn item_object_get_physics_position(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let body = *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>();
        if body.is_null() {
            view::Components::splat(0.0)
        } else {
            ffi::bullet_object_get_position(body)
        }
    }
}

// ItemObject::SetPhysicsTransform
pub(crate) unsafe extern "C" fn item_object_set_physics_transform(this: Ptr, transform: Ptr) {
    unsafe {
        *this.add(ITEM_OBJECT_USING_PHYSICS).cast::<bool>() = false;
        if !(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            let new_pos_storage = std::pin::pin!(Storage::<12>::new(None));
            let new_pos = {
                let tmp = std::pin::pin!(Storage::<64>::new(None));
                new_pos_storage.create(|dst| {
                    ffi::mat4_get_translation_part(tmp.create(|dst| {
                        item_offset(dst, transform, this.add(ITEM_OBJECT_PHYS_OFFSET), true);
                    }))
                    .store(dst);
                })
            };
            ffi::bullet_object_set_rotation_and_vel(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                transform,
                *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>(),
            );
            ffi::bullet_object_set_position_and_vel(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                new_pos,
                *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>(),
            );
            ffi::bullet_object_set_rotation(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                transform,
            );
            ffi::bullet_object_set_position(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                new_pos,
            );
            ffi::bullet_object_sleep(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            ffi::bullet_object_update_transform(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            ffi::bullet_world_unlink_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            );
            if *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() {
                ffi::bullet_world_link_object(
                    *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                );
            }
            *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() = false;
            *this
                .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
                .cast::<bool>() = false;
        }
    }
}

// ItemObject::ActivatePhysics
pub(crate) unsafe extern "C" fn item_object_activate_physics(this: Ptr) {
    unsafe {
        if *this.add(ITEM_OBJECT_USING_PHYSICS).cast::<bool>() {
            return;
        }
        *this.add(ITEM_OBJECT_USING_PHYSICS).cast::<bool>() = true;
        if !(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_SAFE;
            ffi::bullet_object_activate(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>() = 1i32;
            *this.add(ITEM_OBJECT_INTERP_COUNT).cast::<i32>() = 1i32;
            ffi::bullet_world_link_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    this.add(ITEM_OBJECT_OLD_TRANSFORM),
                    tmp.create(|dst| {
                        ffi::bullet_object_get_transform(
                            dst,
                            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                        );
                    }),
                );
            }
        }
    }
}

// ItemObject::SetInterpolation
pub(crate) unsafe extern "C" fn item_object_set_interpolation(this: Ptr, count: i32, period: i32) {
    unsafe {
        *this.add(ITEM_OBJECT_INTERP_COUNT).cast::<i32>() = count;
        *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>() = period;
    }
}

// ItemObject::GetDesc
pub(crate) unsafe extern "C" fn item_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_string(desc, EDF_FILE_PATH, this.add(OBJECT_OBJ_FILE));
        ffi::color_tint_component_add_to_description(
            this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT),
            desc,
        );
    }
}

// ItemObject::StickingCollisionOccured
pub(crate) unsafe extern "C" fn item_object_sticking_collision_occured(
    this: Ptr,
    pos: Ptr,
    vert: i32,
    collide_info: Ptr,
) {
    unsafe {
        *this
            .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
            .cast::<bool>() = true;
        view::Components::<3>::load(pos).store(this.add(ITEM_OBJECT_STUCK_POS));
        *this.add(ITEM_OBJECT_STUCK_VERT).cast::<i32>() = vert;
        ffi::collide_info_assign(this.add(ITEM_OBJECT_STUCK_COLLIDE_INFO), collide_info);
    }
}

// ItemObject::StickToEnvironment
pub(crate) unsafe extern "C" fn item_object_stick_to_environment(
    this: Ptr,
    pos: Ptr,
    vert: i32,
    collide_info: Ptr,
) {
    unsafe {
        *this
            .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
            .cast::<bool>() = false;
        *this.add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT).cast::<bool>() = true;
        let anchor_storage = std::pin::pin!(Storage::<12>::new(None));
        let anchor = anchor_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            motion::anchor(
                &*pos.cast::<Vec3>(),
                &*tmp_2
                    .create(|dst| {
                        ffi::item_object_model_to_world_pos(
                            this,
                            tmp.create(|dst| {
                                ffi::item_object_get_vert_pos(this, vert).store(dst);
                            }),
                        )
                        .store(dst);
                    })
                    .cast::<Vec3>(),
                &*tmp_3
                    .create(|dst| {
                        ffi::bullet_object_get_position(
                            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                        )
                        .store(dst);
                    })
                    .cast::<Vec3>(),
                &*collide_info.add(COLLIDE_INFO_NORMAL).cast::<Vec3>(),
                ffi::item_get_mass(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF))),
                &mut *anchor.cast::<Vec3>(),
            );
        }
        ffi::bullet_object_set_position(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(), anchor);
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_object_set_linear_velocity(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                tmp_4.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_object_set_angular_velocity(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                tmp_5.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }),
            );
        }
        ffi::bullet_object_set_margin(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(), 0.0f32);
        ffi::bullet_world_unlink_object(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
        );
        {
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(ITEM_OBJECT_STUCK_TRANSFORM),
                tmp_6.create(|dst| {
                    ffi::bullet_object_get_transform(
                        dst,
                        *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    );
                }),
            );
        }
    }
}

// ItemObject::WorldToModelPos
pub(crate) unsafe extern "C" fn item_object_world_to_model_pos(
    this: Ptr,
    pos: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            motion::space(
                &*tmp
                    .create(|dst| {
                        ffi::bullet_object_get_transform(
                            dst,
                            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                        );
                    })
                    .cast::<Matrix>(),
                &*this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET).cast::<Vec3>(),
                &*pos.cast::<Vec3>(),
                true,
                &mut *result_2.cast::<Vec3>(),
            );
        }
        crate::view::Components::<3>::load(result_2)
    }
}

// ItemObject::ModelToWorldPos
pub(crate) unsafe extern "C" fn item_object_model_to_world_pos(
    this: Ptr,
    pos: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            motion::space(
                &*tmp
                    .create(|dst| {
                        ffi::bullet_object_get_transform(
                            dst,
                            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                        );
                    })
                    .cast::<Matrix>(),
                &*this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET).cast::<Vec3>(),
                &*pos.cast::<Vec3>(),
                false,
                &mut *result_2.cast::<Vec3>(),
            );
        }
        crate::view::Components::<3>::load(result_2)
    }
}

// ItemObject::GetClosestVert
pub(crate) unsafe extern "C" fn item_object_get_closest_vert(this: Ptr, pos: Ptr) -> i32 {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            motion::closest(
                view::elements::<4>(model.add(MODEL_VERTICES)).read_slice(),
                &*tmp
                    .create(|dst| {
                        ffi::item_object_world_to_model_pos(this, pos).store(dst);
                    })
                    .cast::<Vec3>(),
            )
        }
    }
}

// ItemObject::GetVertPos
pub(crate) unsafe extern "C" fn item_object_get_vert_pos(
    this: Ptr,
    vert: i32,
) -> crate::view::Components<3> {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        view::Components::<3>([
            *(view::elements::<4>(model.add(MODEL_VERTICES))
                .get(vert.wrapping_mul(3i32).wrapping_add(0i32) as u64))
            .cast::<f32>(),
            *(view::elements::<4>(model.add(MODEL_VERTICES))
                .get(vert.wrapping_mul(3i32).wrapping_add(1i32) as u64))
            .cast::<f32>(),
            *(view::elements::<4>(model.add(MODEL_VERTICES))
                .get(vert.wrapping_mul(3i32).wrapping_add(2i32) as u64))
            .cast::<f32>(),
        ])
    }
}

// ItemObject::GetVertSharpness
pub(crate) unsafe extern "C" fn item_object_get_vert_sharpness(this: Ptr, vert: i32) -> f32 {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        if (vert < 0i32)
            || ((vert as u64)
                >= (view::elements::<4>(model.add(MODEL_AUX)).len()).wrapping_div(3i32 as u64))
        {
            return 0.0f32;
        }
        *(view::elements::<4>(model.add(MODEL_AUX))
            .get(vert.wrapping_mul(3i32).wrapping_add(0i32) as u64))
        .cast::<f32>()
    }
}

// ItemObject::GetWeightClass
pub(crate) unsafe extern "C" fn item_object_get_weight_class(this: Ptr) -> u32 {
    unsafe {
        motion::weight(ffi::bullet_object_get_mass(
            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
        )) as u32
    }
}

// ItemObject::PlayImpactSound
pub(crate) unsafe extern "C" fn item_object_play_impact_sound(
    this: Ptr,
    pos: Ptr,
    normal: Ptr,
    impulse: f32,
) {
    unsafe {
        let weight_class: u32 = ffi::item_object_get_weight_class(this);
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_hosting(online) {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send(
                    online,
                    ffi::object_get_id(this),
                    tmp.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(normal, dst, 12);
                    }),
                    impulse,
                );
            }
        }
        {
            match weight_class as i32 {
                key if key == (K_LIGHT_WEIGHT as i32) => {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::item_object_handle_item_object_material_event(
                        this,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"weapon_drop_light"));
                        }),
                        normal,
                        pos,
                        impulse,
                    );
                }
                key if key == (K_MEDIUM_WEIGHT as i32) => {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::item_object_handle_item_object_material_event(
                        this,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"weapon_drop_medium"));
                        }),
                        normal,
                        pos,
                        impulse,
                    );
                }
                key if key == (K_HEAVY_WEIGHT as i32) => {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::item_object_handle_item_object_material_event(
                        this,
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"weapon_drop_heavy"));
                        }),
                        normal,
                        pos,
                        impulse,
                    );
                }
                _ => {}
            }
        }
        {
            let k_buf_size: i32 = 512i32;
            let msg_storage = std::pin::pin!(Storage::<512>::new(None));
            let msg = msg_storage.zeroed();
            ffi::format_string(
                msg,
                k_buf_size,
                c_text(c"nearby_sound %f %f %f %f %d %d"),
                *(pos.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() as f64,
                *(pos.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() as f64,
                *(pos.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() as f64,
                10.0f32 as f64,
                *this.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>(),
                1i32.wrapping_neg(),
            );
            let cb_storage =
                std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
            let cb = cb_storage.create(|dst| {
                ffi::init_contact_info_callback(dst);
            });
            ffi::bullet_world_get_sphere_collisions(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
                pos,
                10.0f32,
                cb,
            );
            {
                let mut i: i32 = 0i32;
                while i < ffi::bt_aligned_object_array_size(
                    cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                ) {
                    {
                        let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                            cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                            i,
                        ))
                        .add(CONTACT_INFO_OBJECT))
                        .cast::<Ptr>();
                        if ((!bo.is_null()
                            && !(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                            && ffi::scene_graph_is_object_sane(
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                            ))
                            && ((ffi::object_get_type(
                                *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                            ) as i32)
                                == (MOVEMENT_OBJECT as i32))
                        {
                            let _id: i32 = ffi::object_get_id(
                                *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                            );
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::object_receive_script_message(
                                    *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(dst, msg);
                                    }),
                                );
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        *this.add(ITEM_OBJECT_IMPACT_SOUND_DELAY).cast::<f32>() = 0.2_f32;
    }
}

// ItemObject::GetPhysicsTransform
pub(crate) unsafe extern "C" fn item_object_get_physics_transform(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let transform = transform_storage.create(|dst| {
            ffi::bullet_object_get_transform(
                dst,
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            );
        });
        ffi::init_mat4_2(output, transform);
        output
    }
}

// ItemObject::GetPhysicsTransformIncludeOffset
pub(crate) unsafe extern "C" fn item_object_get_physics_transform_include_offset(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            item_offset(
                output,
                tmp.create(|dst| {
                    ffi::bullet_object_get_transform(
                        dst,
                        *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    );
                }),
                this.add(ITEM_OBJECT_PHYS_OFFSET),
                false,
            );
            output
        }
    }
}

// ItemObject::IsHeld
pub(crate) unsafe extern "C" fn item_object_is_held(this: Ptr) -> bool {
    unsafe {
        let mut held: bool = false;
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_HOLDING))
                            .cast::<bool>()
                        {
                            held = true;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        held
    }
}

// ItemObject::IsConstrained
pub(crate) unsafe extern "C" fn item_object_is_constrained(this: Ptr) -> bool {
    unsafe {
        let mut constrained: bool = false;
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if !(*((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_CONSTRAINT))
                            .cast::<Ptr>())
                        .is_null()
                        {
                            constrained = true;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        constrained
    }
}

// ItemObject::IsStuckInCharacter
pub(crate) unsafe extern "C" fn item_object_is_stuck_in_character(this: Ptr) -> bool {
    unsafe {
        let mut stuck: bool = false;
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_STUCK))
                            .cast::<bool>()
                        {
                            stuck = true;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        stuck
    }
}

// ItemObject::StuckInWhom
pub(crate) unsafe extern "C" fn item_object_stuck_in_whom(this: Ptr) -> i32 {
    unsafe {
        let mut stuck_id: i32 = 1i32.wrapping_neg();
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_STUCK))
                            .cast::<bool>()
                            && (*((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                                .cast::<i32>()
                                != 1i32.wrapping_neg())
                        {
                            stuck_id = *((*reader.cast::<Ptr>())
                                .add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                            .cast::<i32>();
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        stuck_id
    }
}

// ItemObject::HeldByWhom
pub(crate) unsafe extern "C" fn item_object_held_by_whom(this: Ptr) -> i32 {
    unsafe {
        let mut held_id: i32 = 1i32.wrapping_neg();
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_HOLDING))
                            .cast::<bool>()
                            && (*((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                                .cast::<i32>()
                                != 1i32.wrapping_neg())
                        {
                            held_id = *((*reader.cast::<Ptr>())
                                .add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                            .cast::<i32>();
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        held_id
    }
}

// ItemObject::InvalidateReaders
pub(crate) unsafe extern "C" fn item_object_invalidate_readers(this: Ptr) {
    unsafe {
        let temp_readers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let temp_readers = temp_readers_storage.create(|dst| {
            ffi::init_list_2(dst, this.add(ITEM_OBJECT_READERS));
        });
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, temp_readers);
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp.create(|dst| {
                        ffi::list_end(dst, temp_readers);
                    }),
                )
            } {
                let reader: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
                ffi::item_object_script_reader_invalidate(reader);
                ffi::list_iterator_next(iter);
            }
        }
        ffi::list_clear(this.add(ITEM_OBJECT_READERS));
    }
}

// ItemObject::AddBloodDecal
pub(crate) unsafe extern "C" fn item_object_add_blood_decal(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut dir: crate::view::Components<3>,
    size: f32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let dir = (&raw mut dir).cast::<u8>();
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            == (K_NONE as i32)
        {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            {
                let target = pos;
                view::Components::<3>::load(target)
                    .sub(view::Components::<3>::load(tmp_2.create(|dst| {
                        ffi::mat4_star(
                            tmp.create(|dst| {
                                ffi::bullet_object_get_rotation(
                                    dst,
                                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                                );
                            }),
                            this.add(ITEM_OBJECT_PHYS_OFFSET),
                        )
                        .store(dst);
                    })))
                    .store(target)
            };
        }
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let hit_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let hit_list = hit_list_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize_2(
            hit_list,
            (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
        );
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<4>(hit_list).len() {
                {
                    *(view::elements::<4>(hit_list).get(i as u64)).cast::<i32>() = i as i32;
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::blood_surface_add_decal_to_triangles(
                this.add(ITEM_OBJECT_BLOOD_SURFACE),
                hit_list,
                crate::view::Components::<3>::load(tmp_3.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_4.create(|dst| {
                    copy_bytes(dir, dst, 12);
                })),
                size,
                this.add(ITEM_OBJECT_TEXTURE_SPATTERDECAL),
            );
        }
    }
}

// ItemObject::ConnectTo
pub(crate) unsafe extern "C" fn item_object_connect_to(
    this: Ptr,
    other: Ptr,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::object_connect_to(other, this, true)
        } else {
            if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
                ffi::object_connect_to_2(this, other, checking_other)
            } else {
                (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32)
            }
        }
    }
}

// ItemObject::Disconnect
pub(crate) unsafe extern "C" fn item_object_disconnect(
    this: Ptr,
    other: Ptr,
    from_socket: bool,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::object_disconnect(other, this, from_socket, true)
        } else {
            ffi::object_disconnect_2(this, other, from_socket, checking_other)
        }
    }
}

// ItemObject::SetHolderID
pub(crate) unsafe extern "C" fn item_object_set_holder_id(this: Ptr, char_id: i32) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ((ffi::online_is_hosting(online) && ffi::online_is_survival_mode(online))
            && ffi::asset_ref_valid(this.add(ITEM_OBJECT_ITEM_REF)))
            && ((ffi::item_get_item_type(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)))
                as i32)
                == (WEAPON as i32))
        {
            let carrier_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let carrier = carrier_storage.create(|dst| {
                ffi::init_player_state(dst);
            });
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ((char_id >= 0i32)
                    && !(ffi::script_params_has_param(
                        ffi::object_get_script_params(this),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Survival Party Loot"));
                        }),
                    )))
                    && ffi::online_try_get_player_state(online, carrier, char_id)
            } {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_as_set_int(
                        ffi::object_get_script_params(this),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Survival Party Loot"));
                        }),
                        1i32,
                    );
                }
            }
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (char_id >= 0i32)
                    && ffi::script_params_has_param(
                        ffi::object_get_script_params(this),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Survival Ground Battery"));
                        }),
                    )
            } {
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_as_remove(
                        ffi::object_get_script_params(this),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Survival Ground Battery"));
                        }),
                    );
                }
            }
        }
        *this.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>() = char_id;
    }
}

// ItemObject::state
pub(crate) unsafe extern "C" fn item_object_state(this: Ptr) -> u32 {
    unsafe { *this.add(ITEM_OBJECT_STATE).cast::<u32>() }
}

// ItemObject::SetState
pub(crate) unsafe extern "C" fn item_object_set_state(this: Ptr, state: u32) {
    unsafe {
        *this.add(ITEM_OBJECT_STATE).cast::<u32>() = state;
    }
}

// ItemObject::CheckThrownSafe
pub(crate) unsafe extern "C" fn item_object_check_thrown_safe(this: Ptr) -> bool {
    unsafe { (*this.add(ITEM_OBJECT_THROWN).cast::<u32>() as i32) == (K_SAFE as i32) }
}

// ItemObject::CheckThrownCollisionLine
pub(crate) unsafe extern "C" fn item_object_check_thrown_collision_line(
    this: Ptr,
    line_id: i32,
    cur_transform: Ptr,
    transform: Ptr,
) {
    unsafe {
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let normal = normal_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let start_storage = std::pin::pin!(Storage::<12>::new(None));
        let start = start_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let end_storage = std::pin::pin!(Storage::<12>::new(None));
        let end = end_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_star(
                    transform,
                    ffi::item_get_line_start(
                        ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                        line_id,
                    ),
                )
                .store(dst);
            }))
            .store(start);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::mat4_star(
                    transform,
                    ffi::item_get_line_end(
                        ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                        line_id,
                    ),
                )
                .store(dst);
            }))
            .store(end);
        }
        let mut bone: i32 = 1i32.wrapping_neg();
        let char_id: i32 = ffi::scene_graph_check_ray_collision_characters(
            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
            start,
            end,
            point,
            normal,
            (&raw mut bone).cast::<u8>(),
        );
        if char_id == *this.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>() {
            return;
        }
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<4>::splat(1.0f32)).store(dst);
        });
        if ffi::std_equal(
            ffi::item_get_line_material(
                ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                line_id,
            ),
            c_text(c"wood"),
        ) {
            {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                view::Components::<4>::load(tmp_3.create(|dst| {
                    (view::Components::<4>([
                        (105_f32 / 255.0f32),
                        (77_f32 / 255.0f32),
                        (50_f32 / 255.0f32),
                        1.0f32,
                    ]))
                    .store(dst);
                }))
                .store(color);
            }
        }
        if ((char_id != 1i32.wrapping_neg()) && !ffi::item_object_is_held(this))
            && !ffi::item_object_is_stuck_in_character(this)
        {
            if false {
                ffi::debug_draw_add_wire_sphere(
                    ffi::debug_draw_instance(),
                    point,
                    0.2_f32,
                    color,
                    FADE,
                );
            }
            let obj: Ptr = ffi::scene_graph_get_object_from_id(
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                char_id,
            );
            let mo: Ptr = obj;
            if ((*this.add(ITEM_OBJECT_THROWN).cast::<u32>() as i32) != (K_SAFE as i32))
                && ffi::online_is_client(ffi::online_instance())
            {
                // Overgrowth Online: the host flies thrown items and decides what
                // they hit; its ItemHit sticks it here too. A stick made here from
                // this machine's own copy would stay (stuck items aren't streamed)
                return;
            }
            if (*this.add(ITEM_OBJECT_THROWN).cast::<u32>() as i32) != (K_SAFE as i32) {
                let mut accept_hit: i32 = 1i32;
                // Overgrowth Online: a character another machine runs takes the hit there
                let remote_victim: bool = *mo.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>()
                    && ffi::online_is_active(ffi::online_instance());
                let stick_start_storage = std::pin::pin!(Storage::<12>::new(None));
                let stick_start = stick_start_storage.create(|dst| {
                    (view::Components::<3>::splat(0.0)).store(dst);
                });
                let stick_end_storage = std::pin::pin!(Storage::<12>::new(None));
                let stick_end = stick_end_storage.create(|dst| {
                    (view::Components::<3>::splat(0.0)).store(dst);
                });
                let stick_at_storage = std::pin::pin!(Storage::<64>::new(None));
                let stick_at = stick_at_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                // The host knows the weapon's actual contact, including against a
                // remotely simulated victim. Check physical armor before making
                // cuts, blood decals or sticking the weapon into the character.
                if ffi::movement_object_campaign_armor_deflect_item(
                    mo,
                    ffi::object_get_id(this),
                    point,
                ) {
                    accept_hit = 1i32.wrapping_neg();
                } else {
                    if !remote_victim {
                        accept_hit = ffi::movement_object_about_to_be_hit_by_item(
                            mo,
                            ffi::object_get_id(this),
                        );
                    }
                }
                if accept_hit == 1i32 {
                    let vert: i32 = {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::item_object_get_closest_vert(
                            this,
                            tmp_6.create(|dst| {
                                view::Components::<3>::load(point)
                                    .add(view::Components::<3>::load(tmp_5.create(|dst| {
                                        ffi::normalize(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::item_object_get_linear_velocity(this)
                                                    .store(dst);
                                            }),
                                        );
                                    })))
                                    .store(dst);
                            }),
                        )
                    };
                    let sharpness = ffi::item_object_get_vert_sharpness(this, vert);
                    let material = ffi::item_get_line_material(
                        ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                        line_id,
                    );
                    let metal = ffi::std_equal(material, c_text(c"metal"));
                    let straight = ffi::std_equal(
                        ffi::item_get_label(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF))),
                        c_text(c"spear"),
                    );
                    let contact = motion::Contact {
                        start: start.cast::<Vec3>().read(),
                        end: end.cast::<Vec3>().read(),
                        position: point.cast::<Vec3>().read(),
                        normal: normal.cast::<Vec3>().read(),
                        offset: this.add(ITEM_OBJECT_PHYS_OFFSET).cast::<Vec3>().read(),
                    };
                    let result = motion::hit(
                        sharpness,
                        metal,
                        straight,
                        contact,
                        &*cur_transform.cast(),
                        &*transform.cast(),
                    );
                    // The script callback and the legacy stream share the original
                    // numeric classes for ordinary, cutting and embedded impacts.
                    let type_value = motion::impact_class(result.as_ref());
                    if let Some(mut hit) = result {
                        let direction = (&raw mut hit.direction).cast::<u8>();
                        let decal = (&raw mut hit.decal).cast::<u8>();
                        ffi::rigged_object_stab(
                            ffi::movement_object_rigged_object(mo),
                            point,
                            direction,
                            HEAVY as i32,
                            0i32,
                        );
                        {
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::item_object_add_blood_decal(
                                this,
                                crate::view::Components::<3>::load(tmp_7.create(|dst| {
                                    copy_bytes(decal, dst, 12);
                                })),
                                crate::view::Components::<3>::load(tmp_8.create(|dst| {
                                    copy_bytes(direction, dst, 12);
                                })),
                                0.2_f32,
                            );
                        }
                        if let Some(mut attached) = hit.attached {
                            if bone != 1i32.wrapping_neg() {
                                ffi::rigged_object_stick_item(
                                    ffi::movement_object_rigged_object(mo),
                                    ffi::object_get_id(this),
                                    start,
                                    end,
                                    attached.as_mut_ptr().cast(),
                                );
                            }
                            view::Components::<3>::load(start).store(stick_start);
                            view::Components::<3>::load(end).store(stick_end);
                            stick_at.cast::<Matrix>().write(attached);
                            let path_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let path = path_storage.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Sounds/hit/hit_"));
                            });
                            let weight_class: u32 = ffi::item_object_get_weight_class(this);
                            {
                                match weight_class as i32 {
                                    key if key == (K_LIGHT_WEIGHT as i32) => {
                                        ffi::basic_string_assign(
                                            path,
                                            c_text(
                                                c"Data/Sounds/weapon_foley/impact/weapon_knife_hit",
                                            ),
                                        );
                                    }
                                    key if key == (K_MEDIUM_WEIGHT as i32) => {
                                        ffi::basic_string_add_assign(path, c_text(c"medium"));
                                    }
                                    key if key == (K_HEAVY_WEIGHT as i32) => {
                                        ffi::basic_string_add_assign(path, c_text(c"hard"));
                                    }
                                    _ => {}
                                }
                            }
                            ffi::basic_string_add_assign(path, c_text(c".xml"));
                            if ffi::std_equal(
                                ffi::item_get_label(ffi::asset_ref_get(
                                    this.add(ITEM_OBJECT_ITEM_REF),
                                )),
                                c_text(c"spear"),
                            ) {
                                ffi::basic_string_assign(
                                    path,
                                    c_text(c"Data/Sounds/hit/spear_hit_flesh.xml"),
                                );
                            }
                            let sgr_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            let sgr = sgr_storage.create(|dst| {
                                ffi::asset_manager_load_sync(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    path,
                                );
                            });
                            let sgpi_storage = std::pin::pin!(Storage::<208>::new(Some(
                                ffi::drop_sound_group_play_info
                            )));
                            let sgpi = sgpi_storage.create(|dst| {
                                ffi::init_sound_group_play_info(
                                    dst,
                                    ffi::asset_ref_star(sgr),
                                    point,
                                );
                            });
                            let mut handle: u64 = ffi::threaded_sound_create_handle(
                                ffi::engine_get_sound(ffi::engine_instance()),
                                c_text(c"CheckThrownCollisionLine"),
                            );
                            ffi::threaded_sound_play_group(
                                ffi::engine_get_sound(ffi::engine_instance()),
                                (&raw mut handle).cast::<u8>(),
                                sgpi,
                            );
                        } else {
                            let path_2_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let path_2 = path_2_storage.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Sounds/hit/hit_"));
                            });
                            let weight_class_2: u32 = ffi::item_object_get_weight_class(this);
                            {
                                match weight_class_2 as i32 {
                                    key if key == (K_LIGHT_WEIGHT as i32) => {
                                        ffi::basic_string_assign(
                                        path_2,
                                         c_text(c"Data/Sounds/weapon_foley/impact/weapon_knife_hit_neck")
                                    );
                                    }
                                    key if key == (K_MEDIUM_WEIGHT as i32) => {
                                        ffi::basic_string_add_assign(path_2, c_text(c"medium"));
                                    }
                                    key if key == (K_HEAVY_WEIGHT as i32) => {
                                        ffi::basic_string_add_assign(path_2, c_text(c"hard"));
                                    }
                                    _ => {}
                                }
                            }
                            ffi::basic_string_add_assign(path_2, c_text(c".xml"));
                            let sgr_2_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            let sgr_2 = sgr_2_storage.create(|dst| {
                                ffi::asset_manager_load_sync(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    path_2,
                                );
                            });
                            let sgpi_2_storage = std::pin::pin!(Storage::<208>::new(Some(
                                ffi::drop_sound_group_play_info
                            )));
                            let sgpi_2 = sgpi_2_storage.create(|dst| {
                                ffi::init_sound_group_play_info(
                                    dst,
                                    ffi::asset_ref_star(sgr_2),
                                    point,
                                );
                            });
                            let mut handle_2: u64 = ffi::threaded_sound_create_handle(
                                ffi::engine_get_sound(ffi::engine_instance()),
                                c_text(c"CheckThrownCollisionLine"),
                            );
                            ffi::threaded_sound_play_group(
                                ffi::engine_get_sound(ffi::engine_instance()),
                                (&raw mut handle_2).cast::<u8>(),
                                sgpi_2,
                            );
                        }
                    }
                    if ffi::online_is_hosting(ffi::online_instance()) {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_item_hit(
                                ffi::online_instance(),
                                ffi::object_get_id(mo),
                                ffi::object_get_id(this),
                                point,
                                ffi::item_get_line_material(
                                    ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                                    line_id,
                                ),
                                type_value,
                                tmp_9.create(|dst| {
                                    ffi::item_object_get_linear_velocity(this).store(dst);
                                }),
                                stick_start,
                                stick_end,
                                stick_at,
                            );
                        }
                    }
                    if !remote_victim {
                        ffi::movement_object_hit_by_item(
                            mo,
                            ffi::object_get_id(this),
                            point,
                            ffi::item_get_line_material(
                                ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF)),
                                line_id,
                            ),
                            type_value,
                        );
                    }
                }
            }
            *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_SAFE;
            let velocity_storage = std::pin::pin!(Storage::<12>::new(None));
            let velocity = velocity_storage.create(|dst| {
                (view::Components::<3>::splat(0.0)).store(dst);
            });
            {
                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                let mut stream = crate::random::impact(ffi::object_get_id(this), char_id);
                motion::rebound(
                    &*tmp_10
                        .create(|dst| {
                            ffi::bullet_object_get_linear_velocity(
                                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                            )
                            .store(dst);
                        })
                        .cast::<Vec3>(),
                    |a, b| match &mut stream {
                        Some(rolls) => rolls.between(a, b),
                        None => crate::host_callbacks::ranged_random_float(a, b),
                    },
                    &mut *velocity.cast::<Vec3>(),
                    &mut *this.add(ITEM_OBJECT_CHAR_IMPACT_DELAY).cast::<f32>(),
                );
            }
            ffi::bullet_object_set_linear_velocity(
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                velocity,
            );
            let path_3_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path_3 = path_3_storage.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    c_text(c"Data/Sounds/weapon_foley/impact/weapon_drop_"),
                );
            });
            let weight_class_3: u32 = ffi::item_object_get_weight_class(this);
            {
                match weight_class_3 as i32 {
                    key if key == (K_LIGHT_WEIGHT as i32) => {
                        ffi::basic_string_assign(
                            path_3,
                            c_text(c"Data/Sounds/weapon_foley/impact/weapon_knife_hilt.xml"),
                        );
                    }
                    key if key == (K_MEDIUM_WEIGHT as i32) => {
                        ffi::basic_string_add_assign(path_3, c_text(c"medium_dirt.xml"));
                    }
                    key if key == (K_HEAVY_WEIGHT as i32) => {
                        ffi::basic_string_add_assign(path_3, c_text(c"heavy_dirt.xml"));
                    }
                    _ => {}
                }
            }
            let sgr_3_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let sgr_3 = sgr_3_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    path_3,
                );
            });
            let sgpi_3_storage =
                std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
            let sgpi_3 = sgpi_3_storage.create(|dst| {
                ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(sgr_3), point);
            });
            let mut handle_3: u64 = ffi::threaded_sound_create_handle(
                ffi::engine_get_sound(ffi::engine_instance()),
                c_text(c"CheckThrownCollisionLine"),
            );
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                (&raw mut handle_3).cast::<u8>(),
                sgpi_3,
            );
            if false {
                ffi::debug_draw_add_line(
                    ffi::debug_draw_instance(),
                    ffi::object_get_translation(obj),
                    point,
                    color,
                    FADE,
                );
            }
        }
        if false {
            ffi::debug_draw_add_line(ffi::debug_draw_instance(), start, end, color, FADE);
        }
    }
}

// ItemObject::HolderHidden

// Overgrowth Online: held, sheathed or stuck in a character that is hidden
// (MovementObject::visible: the guests in co-op cutscenes)
pub(crate) unsafe extern "C" fn item_object_holder_hidden(this: Ptr) -> bool {
    unsafe {
        {
            let range1: Ptr = this.add(ITEM_OBJECT_READERS);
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
                    let reader: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if (*((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                            .cast::<i32>()
                            != 1i32.wrapping_neg())
                            && (*((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_HOLDING))
                                .cast::<bool>()
                                || *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_STUCK))
                                    .cast::<bool>())
                        {
                            let o: Ptr = ffi::scene_graph_get_object_from_id(
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                *((*reader.cast::<Ptr>()).add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID))
                                    .cast::<i32>(),
                            );
                            if ((o != NULL)
                                && ((ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32)))
                                && !(*o.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>())
                            {
                                return true;
                            }
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        false
    }
}

// ItemObject::DrawItem
pub(crate) unsafe extern "C" fn item_object_draw_item(
    this: Ptr,
    proj_view_matrix: Ptr,
    type_value: u32,
) {
    unsafe {
        let _p1098 = crate::graphics::frame_timers::zone(c"ItemObject::DrawItem()");
        if ffi::item_object_holder_hidden(this) {
            return;
        }
        let shaders: Ptr = ffi::shaders_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let textures: Ptr = ffi::textures_instance();
        let online: Ptr = ffi::online_instance();
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(8),
                tmp.create(|dst| {
                    ffi::sky_get_specular_cube_map_texture(
                        dst,
                        *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                }),
            );
        }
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
        if *this.add(ITEM_OBJECT_USE_TANGENT).cast::<bool>() {
            ffi::format_string_2(
                *shader_str.cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"envobject #ITEM #TANGENT"),
            );
        } else {
            ffi::format_string_2(
                *shader_str.cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"envobject #ITEM"),
            );
        }
        // (Overgrowth Online TAA: the scene's full draw also writes the motion)
        let temporal_motion: bool =
            ((type_value as i32) == (K_FULL_DRAW as i32)) && ffi::temporal_in_scene();
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string_3(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s %s"),
                *shader_str.cast::<Ptr>(),
                if temporal_motion {
                    view::characters(tmp_2.create(|dst| {
                        ffi::temporal_motion_suffix(
                            dst,
                            *ffi::global_global_shader_suffix().cast::<Ptr>(),
                        );
                    }))
                    .first
                } else {
                    *ffi::global_global_shader_suffix().cast::<Ptr>()
                },
            );
        }
        ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(16),
                graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
            );
        } else {
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(16),
                graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
            );
        }
        let the_shader: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            )
        };
        *this
            .add(ITEM_OBJECT_BATCH)
            .add(DRAW_BATCH_SHADER_ID)
            .cast::<i32>() = the_shader;
        ffi::draw_batch_set_start_state(this.add(ITEM_OBJECT_BATCH));
        if (type_value as i32) == (K_FULL_DRAW as i32) {
            let blood_tex_storage = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            let blood_tex = blood_tex_storage.create(|dst| {
                ffi::init_texture_ref(
                    dst,
                    this.add(ITEM_OBJECT_BLOOD_SURFACE)
                        .add(BLOOD_SURFACE_BLOOD_TEX),
                );
            });
            if ffi::texture_ref_valid(blood_tex) {
                ffi::textures_bind_texture(ffi::textures_instance(), blood_tex, 6i32);
            }
            ffi::scene_graph_bind_lights(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), the_shader);
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"in_light"));
                    }),
                    this.add(ITEM_OBJECT_SUN_RAY_CLEAR),
                );
            }
            // HDR blue on the live objective, including a remote carrier's held model.
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color_tint"));
                    }),
                    if ffi::std_equal(
                        this.add(OBJECT_OBJ_FILE),
                        c_text(c"Data/Items/heavenly_blade.xml"),
                    ) {
                        tmp_6.create(|dst| {
                            (view::Components::<3>([0.24_f32, 2.6_f32, 6.0f32])).store(dst);
                        })
                    } else {
                        tmp_7.create(|dst| {
                            copy_bytes(
                                this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT)
                                    .add(COLOR_TINT_COMPONENT_TINT),
                                dst,
                                12,
                            );
                        })
                    },
                );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"blood_tint"));
                    }),
                    ffi::graphics_config_blood_color(graphics.add(GRAPHICS_CONFIG)),
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"haze_mult"));
                    }),
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_HAZE_MULT),
                );
            }
            let shadow_matrix_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let shadow_matrix = shadow_matrix_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            ffi::vector_resize_3(shadow_matrix, 4i32 as u64);
            {
                let mut i: i32 = 0i32;
                while i < 4i32 {
                    {
                        {
                            let tmp_10 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                view::elements::<64>(shadow_matrix).get(i as u64),
                                tmp_10.create(|dst| {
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
                    let tmp_11 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        view::elements::<64>(shadow_matrix).get(3i32 as u64),
                        tmp_11.create(|dst| {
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
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                    }),
                    shadow_matrix,
                );
            }
            if ffi::texture_ref_valid(
                ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER),
            ) {
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_13.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                        }),
                        tmp_14.put(ffi::light_probe_collection_shader_num_tetrahedra(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                        )),
                    );
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_15.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                        }),
                        tmp_16.put(ffi::light_probe_collection_shader_num_light_probes(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                        )),
                    );
                }
                {
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_17.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                        }),
                        (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_BOUNDS),
                    );
                }
                {
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_18.create(|dst| {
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
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_19.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                        }),
                        (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_SUBDIVISIONS),
                    );
                }
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_20.create(|dst| {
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
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_21.create(|dst| {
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
                    let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int_2(
                        shaders,
                        ffi::shaders_get_tex_uniform(shaders, 12i32),
                        tmp_22.put(12i32),
                    );
                }
                {
                    let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int_2(
                        shaders,
                        ffi::shaders_get_tex_uniform(shaders, 11i32),
                        tmp_23.put(11i32),
                    );
                }
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_24.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                    }),
                    tmp_25.put(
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
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_26.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                        }),
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_REF_CAP_MATRIX),
                    );
                }
                {
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_27.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"reflection_capture_matrix_inverse"),
                            );
                        }),
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                    );
                }
            }
            let light_volume_matrix_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let light_volume_matrix = light_volume_matrix_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            let light_volume_matrix_inverse_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let light_volume_matrix_inverse = light_volume_matrix_inverse_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            {
                let range2: Ptr = (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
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
                            ffi::vector_push_back_2(light_volume_matrix, mat);
                            {
                                let tmp_28 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::vector_push_back_3(
                                    light_volume_matrix_inverse,
                                    tmp_28.create(|dst| {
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
                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_29.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                    }),
                    tmp_30.put(view::elements::<64>(light_volume_matrix).len() as i32),
                );
            }
            if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                {};
                {
                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_31.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                        }),
                        light_volume_matrix,
                    );
                }
                {
                    let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_32.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                        }),
                        light_volume_matrix_inverse,
                    );
                }
            }
            if (*(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED))
            .cast::<bool>()
                && ((type_value as i32) == (K_FULL_DRAW as i32)))
                && ffi::texture_ref_valid(
                    ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                )
            {
                ffi::textures_bind_texture(
                    textures,
                    ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                    16i32,
                );
            }
            if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
                ffi::textures_bind_texture(
                    textures,
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_CUBEMAPS),
                    19i32,
                );
            }
        }
        // Overgrowth Online: a client draws loose items where the host streams them, and
        // held or stuck ones where their character puts the body (no stream for those:
        // they were drawn where they lay before, out of sight)
        if ((!ffi::online_is_client(online) || ffi::item_object_is_held(this))
            || (ffi::item_object_stuck_in_whom(this) != 1i32.wrapping_neg()))
            || !(*this.add(ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME).cast::<bool>())
        {
            {
                let tmp_33 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    this.add(ITEM_OBJECT_TRANSFORM),
                    tmp_33.create(|dst| {
                        ffi::bullet_object_get_interp_rotation_x(
                            dst,
                            *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                            *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>(),
                            (*this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>())
                                .wrapping_sub(*this.add(ITEM_OBJECT_INTERP_COUNT).cast::<i32>()),
                        );
                    }),
                );
            }
            let pos_storage = std::pin::pin!(Storage::<12>::new(None));
            let pos = pos_storage.create(|dst| {
                ffi::bullet_object_get_interp_position_x(
                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    *this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>(),
                    (*this.add(ITEM_OBJECT_INTERP_PERIOD).cast::<i32>())
                        .wrapping_sub(*this.add(ITEM_OBJECT_INTERP_COUNT).cast::<i32>()),
                )
                .store(dst);
            });
            {
                let tmp_34 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                ffi::mat4_set_translation_part(
                    this.add(ITEM_OBJECT_TRANSFORM),
                    tmp_35.create(|dst| {
                        view::Components::<3>::load(pos)
                            .sub(view::Components::<3>::load(tmp_34.create(|dst| {
                                ffi::mat4_star(
                                    this.add(ITEM_OBJECT_TRANSFORM),
                                    this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                                )
                                .store(dst);
                            })))
                            .store(dst);
                    }),
                );
            }
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_36.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_37.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"model_mat"));
                }),
                ffi::mat4_as_const_float(this.add(ITEM_OBJECT_TRANSFORM)),
            );
        }
        if temporal_motion {
            // Overgrowth Online (TAA): where it was drawn last frame (where it is now, if it
            // wasn't drawn then)
            let frame: u64 = ffi::temporal_frame();
            if *this.add(ITEM_OBJECT_TAA_TRANSFORM_FRAME).cast::<u64>() != frame {
                *this.add(ITEM_OBJECT_TAA_HAVE_PREV).cast::<bool>() =
                    (*this.add(ITEM_OBJECT_TAA_TRANSFORM_FRAME).cast::<u64>()
                        != 18446744073709551615u64)
                        && ((*this.add(ITEM_OBJECT_TAA_TRANSFORM_FRAME).cast::<u64>())
                            .wrapping_add(1i32 as u64)
                            == frame);
                ffi::mat4_assign(
                    this.add(ITEM_OBJECT_TAA_TRANSFORMS),
                    this.add(ITEM_OBJECT_TAA_TRANSFORMS).wrapping_add(64),
                );
                ffi::mat4_assign(
                    this.add(ITEM_OBJECT_TAA_TRANSFORMS).wrapping_add(64),
                    this.add(ITEM_OBJECT_TRANSFORM),
                );
                *this.add(ITEM_OBJECT_TAA_TRANSFORM_FRAME).cast::<u64>() = frame;
            }
            {
                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_38.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"taa_prev_model_mat"));
                    }),
                    ffi::mat4_as_const_float(
                        if *this.add(ITEM_OBJECT_TAA_HAVE_PREV).cast::<bool>() {
                            this.add(ITEM_OBJECT_TAA_TRANSFORMS)
                        } else {
                            this.add(ITEM_OBJECT_TRANSFORM)
                        },
                    ),
                );
            }
            crate::graphics::temporal::bind_matrices(shaders);
        }
        {
            let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_41.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"new_vel_mat"));
                }),
                ffi::mat4_as_const_float(
                    (*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                        .add(BULLET_OBJECT_TRANSFORM),
                ),
            );
        }
        {
            let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_42.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"old_vel_mat"));
                }),
                ffi::mat4_as_const_float(
                    (*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                        .add(BULLET_OBJECT_OLD_TRANSFORM),
                ),
            );
        }
        {
            let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_44 = std::pin::pin!(Storage::<36>::new(Some(ffi::drop_mat3)));
            ffi::shaders_set_uniform_mat3(
                shaders,
                tmp_43.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"model_rotation_mat"));
                }),
                ffi::mat3_as_const_float(tmp_44.create(|dst| {
                    ffi::init_mat3(dst, this.add(ITEM_OBJECT_TRANSFORM));
                })),
            );
        }
        {
            let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_45.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                ffi::global_game_timer().add(TIMER_GAME_TIME),
            );
        }
        ffi::draw_item_model(model, graphics, shaders, the_shader);
        ffi::draw_batch_set_end_state(this.add(ITEM_OBJECT_BATCH));
    }
}

// ItemObject::AddConstraint
pub(crate) unsafe extern "C" fn item_object_add_constraint(this: Ptr, bullet_object: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_add_fixed_joint(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                bullet_object,
                tmp_4.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(tmp.create(|dst| {
                                ffi::bullet_object_get_position(
                                    *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                                )
                                .store(dst);
                            }))
                            .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                ffi::bullet_object_get_position(bullet_object).store(dst);
                            })))
                            .store(dst);
                        }),
                        0.5f32,
                    );
                }),
            )
        }
    }
}

// ItemObject::RemoveConstraint
pub(crate) unsafe extern "C" fn item_object_remove_constraint(this: Ptr, constraint: Ptr) {
    unsafe {
        ffi::bullet_world_remove_joint(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            constraint,
        );
    }
}

// ItemObject::GetTransform
pub(crate) unsafe extern "C" fn item_object_get_transform(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_mat4_2(output, this.add(ITEM_OBJECT_TRANSFORM));
        output
    }
}

// ItemObject::GetNetworkTransform
pub(crate) unsafe extern "C" fn item_object_get_network_transform(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        // DrawItem updates the render transform only when a camera sees the item.
        // Stream simulation state even offscreen, with the same model-space offset
        // as DrawItem; otherwise a flying weapon freezes until the host sees it.
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            item_offset(
                output,
                tmp.create(|dst| {
                    ffi::bullet_object_get_transform(
                        dst,
                        *this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    );
                }),
                this.add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET),
                false,
            );
            output
        }
    }
}

// ItemObject::SleepPhysics
pub(crate) unsafe extern "C" fn item_object_sleep_physics(this: Ptr) {
    unsafe {
        ffi::bullet_object_sleep(*this.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>());
    }
}

// ItemObject::ASGetScriptParams
pub(crate) unsafe extern "C" fn item_object_as_get_script_params(this: Ptr) -> Ptr {
    unsafe { this.add(OBJECT_SP) }
}

// ItemObject::phys_offset
pub(crate) unsafe extern "C" fn item_object_phys_offset(this: Ptr) -> Ptr {
    unsafe { this.add(ITEM_OBJECT_PHYS_OFFSET) }
}

// ItemObject::InvalidateHeldReaders
pub(crate) unsafe extern "C" fn item_object_invalidate_held_readers(this: Ptr) {
    unsafe {
        let temp_readers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let temp_readers = temp_readers_storage.create(|dst| {
            ffi::init_list_2(dst, this.add(ITEM_OBJECT_READERS));
        });
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, temp_readers);
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp.create(|dst| {
                        ffi::list_end(dst, temp_readers);
                    }),
                )
            } {
                let reader: Ptr = *ffi::list_iterator_star(iter).cast::<Ptr>();
                if *reader.add(ITEM_OBJECT_SCRIPT_READER_HOLDING).cast::<bool>() {
                    ffi::item_object_script_reader_invalidate(reader);
                }
                ffi::list_iterator_next(iter);
            }
        }
    }
}

// ItemObject::SetFromDesc
pub(crate) unsafe extern "C" fn item_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            {
                let range2: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let field: Ptr = view::cursor(begin2);
                        {
                            'choice_2: {
                                match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                    key if key == (EDF_FILE_PATH as i32) => {
                                        let type_file_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let type_file = type_file_storage.create(|dst| {
                                            ffi::init_basic_string_3(dst);
                                        });
                                        ffi::entity_description_field_read_string(field, type_file);
                                        if !(ffi::asset_ref_valid_2(this.add(ITEM_OBJECT_OFC)))
                                            || ffi::std_different_2(
                                                (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC)))
                                                    .add(ASSET_PATH),
                                                type_file,
                                            )
                                        {
                                            ffi::item_object_load(this, type_file);
                                        }
                                        break 'choice_2;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
            ffi::color_tint_component_set_from_description(
                this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT),
                desc,
            );
        }
        ret
    }
}

// ItemObject::GetColorTint
pub(crate) unsafe extern "C" fn item_object_get_color_tint(this: Ptr) -> Ptr {
    unsafe {
        this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT)
            .add(COLOR_TINT_COMPONENT_TINT)
    }
}

// ItemObject::GetOverbright
pub(crate) unsafe extern "C" fn item_object_get_overbright(this: Ptr) -> Ptr {
    unsafe {
        this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT)
            .add(COLOR_TINT_COMPONENT_OVERBRIGHT)
    }
}

// ItemObject::Load
pub(crate) unsafe extern "C" fn item_object_load(this: Ptr, item_path: Ptr) {
    unsafe {
        let ti: Ptr = ffi::textures_instance();
        ffi::vector_clear(this.add(ITEM_OBJECT_TEXTURES));
        ffi::basic_string_assign_2(this.add(OBJECT_OBJ_FILE), item_path);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            ffi::asset_ref_assign_2(
                this.add(ITEM_OBJECT_ITEM_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync_3(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        item_path,
                    );
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
            ffi::asset_ref_assign_3(
                this.add(ITEM_OBJECT_OFC),
                tmp_2.create(|dst| {
                    ffi::asset_manager_load_sync_4(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        ffi::item_get_obj_path(ffi::asset_ref_get(this.add(ITEM_OBJECT_ITEM_REF))),
                    );
                }),
            );
        }
        if ffi::std_equal(
            (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
            c_text(c"cubemap"),
        ) {
            *this.add(ITEM_OBJECT_USE_TANGENT).cast::<bool>() = true;
        } else {
            *this.add(ITEM_OBJECT_USE_TANGENT).cast::<bool>() = false;
        }
        let mut flags: i8 = MDL_CENTER as i8;
        if *this.add(ITEM_OBJECT_USE_TANGENT).cast::<bool>() {
            flags = ((flags as i32) | (MDL_USE_TANGENT as i32)) as i8;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>() = ffi::models_load_model(
                ffi::models_instance(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        view::characters(
                            (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC)))
                                .add(OBJECT_FILE_MODEL_NAME),
                        )
                        .first,
                    );
                }),
                flags,
            );
        }
        ffi::blood_surface_attach_to_model(
            this.add(ITEM_OBJECT_BLOOD_SURFACE),
            ffi::models_get_model(
                ffi::models_instance(),
                *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
            ),
        );
        ffi::textures_set_wrap(ti, 10497i32 as u32);
        if !(view::characters(
            (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_COLOR_MAP),
        )
        .is_empty())
        {
            let tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            let tex = tex_storage.create(|dst| {
                ffi::asset_manager_load_sync_5(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_COLOR_MAP),
                    PX_SRGB,
                    0i32 as u32,
                );
            });
            {
                let tmp_4 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(ITEM_OBJECT_BATCH).add(DRAW_BATCH_TEXTURE_REF),
                    tmp_4.create(|dst| {
                        ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get_3(tex));
                    }),
                );
            }
            ffi::vector_push_back_4(this.add(ITEM_OBJECT_TEXTURES), tex);
        }
        if !(view::characters(
            (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_NORMAL_MAP),
        )
        .is_empty())
        {
            let tex_2_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            let tex_2 = tex_2_storage.create(|dst| {
                ffi::asset_manager_load_sync_2(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_NORMAL_MAP),
                );
            });
            {
                let tmp_5 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(ITEM_OBJECT_BATCH)
                        .add(DRAW_BATCH_TEXTURE_REF)
                        .wrapping_add(4),
                    tmp_5.create(|dst| {
                        ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get_3(tex_2));
                    }),
                );
            }
            ffi::vector_push_back_4(this.add(ITEM_OBJECT_TEXTURES), tex_2);
        }
        if !(view::characters(
            (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_SHARPNESS_MAP),
        )
        .is_empty())
        {
            ffi::model_load_aux_from_image(
                ffi::models_get_model(
                    ffi::models_instance(),
                    *this.add(ITEM_OBJECT_MODEL_ID).cast::<i32>(),
                ),
                (ffi::asset_ref_get_2(this.add(ITEM_OBJECT_OFC))).add(OBJECT_FILE_SHARPNESS_MAP),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(ITEM_OBJECT_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(20),
                tmp_6.create(|dst| {
                    ffi::textures_get_blank_texture_ref(dst, ti);
                }),
            );
        }
    }
}

// ItemObject::GetShaderNames
pub(crate) unsafe extern "C" fn item_object_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        if *this.add(ITEM_OBJECT_USE_TANGENT).cast::<bool>() {
            ffi::basic_string_assign(
                this.add(ITEM_OBJECT_SHADER),
                c_text(c"envobject #ITEM #TANGENT"),
            );
        } else {
            ffi::basic_string_assign(this.add(ITEM_OBJECT_SHADER), c_text(c"envobject #ITEM"));
        }
        *(ffi::map_at(preload_shaders, this.add(ITEM_OBJECT_SHADER))).cast::<i32>() =
            K_PRELOAD_TYPE_ALL as i32;
    }
}

// ItemObject::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn item_object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) || key == (SET_OVERBRIGHT as i32) => {
                    ffi::color_tint_component_receive_object_message_va_list(
                        this.add(ITEM_OBJECT_COLOR_TINT_COMPONENT),
                        type_value,
                        args,
                    );
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// ItemObject::SetSafe
pub(crate) unsafe extern "C" fn item_object_set_safe(this: Ptr) {
    unsafe {
        *this.add(ITEM_OBJECT_THROWN).cast::<u32>() = K_SAFE;
    }
}

// (anonymous namespace)::GetNumHands
pub(crate) unsafe extern "C" fn anonymous_namespace_get_num_hands(io: Ptr) -> i32 {
    unsafe { ffi::item_get_num_hands(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// (anonymous namespace)::GetType
pub(crate) unsafe extern "C" fn anonymous_namespace_get_type(io: Ptr) -> i32 {
    unsafe { ffi::item_get_item_type(ffi::asset_ref_get(ffi::item_object_item_ref(io))) as i32 }
}

// (anonymous namespace)::HasSheatheAttachment
pub(crate) unsafe extern "C" fn anonymous_namespace_has_sheathe_attachment(io: Ptr) -> bool {
    unsafe {
        ffi::item_has_attachment(
            ffi::asset_ref_get(ffi::item_object_item_ref(io)),
            AT_SHEATHE,
        )
    }
}

// (anonymous namespace)::GetPoint
pub(crate) unsafe extern "C" fn anonymous_namespace_get_point(
    io: Ptr,
    name: Ptr,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::item_get_point(ffi::asset_ref_get(ffi::item_object_item_ref(io)), name).store(output);
        script_result
    }
}

// (anonymous namespace)::GetSoundModifier
pub(crate) unsafe extern "C" fn anonymous_namespace_get_sound_modifier(io: Ptr) -> Ptr {
    unsafe { ffi::item_get_sound_modifier(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// (anonymous namespace)::GetMass
pub(crate) unsafe extern "C" fn anonymous_namespace_get_mass(io: Ptr) -> f32 {
    unsafe { ffi::item_get_mass(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// (anonymous namespace)::GetRangeExtender
pub(crate) unsafe extern "C" fn anonymous_namespace_get_range_extender(io: Ptr) -> f32 {
    unsafe { ffi::item_get_range_extender(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// (anonymous namespace)::GetRangeMultiplier
pub(crate) unsafe extern "C" fn anonymous_namespace_get_range_multiplier(io: Ptr) -> f32 {
    unsafe { ffi::item_get_range_multiplier(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// (anonymous namespace)::GetNumLines
pub(crate) unsafe extern "C" fn anonymous_namespace_get_num_lines(io: Ptr) -> i32 {
    unsafe { ffi::item_get_num_lines(ffi::asset_ref_get(ffi::item_object_item_ref(io))) as i32 }
}

// (anonymous namespace)::GetLineStart
pub(crate) unsafe extern "C" fn anonymous_namespace_get_line_start(
    io: Ptr,
    which: i32,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        view::Components::<3>::load(ffi::item_get_line_start(
            ffi::asset_ref_get(ffi::item_object_item_ref(io)),
            which,
        ))
        .sub(view::Components::<3>::load(ffi::item_object_phys_offset(
            io,
        )))
        .store(output);
        script_result
    }
}

// (anonymous namespace)::GetLineEnd
pub(crate) unsafe extern "C" fn anonymous_namespace_get_line_end(
    io: Ptr,
    which: i32,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        view::Components::<3>::load(ffi::item_get_line_end(
            ffi::asset_ref_get(ffi::item_object_item_ref(io)),
            which,
        ))
        .sub(view::Components::<3>::load(ffi::item_object_phys_offset(
            io,
        )))
        .store(output);
        script_result
    }
}

// (anonymous namespace)::GetLineMaterial
pub(crate) unsafe extern "C" fn anonymous_namespace_get_line_material(
    output: Ptr,
    io: Ptr,
    which: i32,
) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::item_get_line_material(ffi::asset_ref_get(ffi::item_object_item_ref(io)), which),
        );
        output
    }
}

// (anonymous namespace)::GetLabel
pub(crate) unsafe extern "C" fn anonymous_namespace_get_label(io: Ptr) -> Ptr {
    unsafe { ffi::item_get_label(ffi::asset_ref_get(ffi::item_object_item_ref(io))) }
}

// DefineItemObjectTypePublic
pub(crate) unsafe extern "C" fn define_item_object_type_public(as_context: Ptr) {
    unsafe {
        ffi::script_params_register_script_type(as_context);
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"ItemObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::objects::itemobject::item_object_get_physics_position as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"vec3 GetPhysicsPosition()",
                None,
            );
        HostCall::Method(crate::objects::itemobject::item_object_get_linear_velocity as *const ())
            .method(as_context, c"ItemObject", c"vec3 GetLinearVelocity()", None);
        HostCall::Method(crate::objects::itemobject::item_object_get_angular_velocity as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"vec3 GetAngularVelocity()",
                None,
            );
        HostCall::Method(crate::objects::itemobject::item_object_set_angular_velocity as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"void SetAngularVelocity(vec3)",
                None,
            );
        HostCall::Method(crate::objects::itemobject::item_object_add_blood_decal as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"void AddBloodDecal(vec3 position, vec3 direction, float size)",
                None,
            );
        HostCall::Method(crate::objects::itemobject::item_object_clean_blood as *const ()).method(
            as_context,
            c"ItemObject",
            c"void CleanBlood()",
            None,
        );
        HostCall::Method(
            crate::objects::itemobject::item_object_get_physics_transform as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"mat4 GetPhysicsTransform()",
            None,
        );
        HostCall::Method(
            crate::objects::itemobject::item_object_get_physics_transform_include_offset
                as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"mat4 GetPhysicsTransformIncludeOffset()",
            None,
        );
        HostCall::Method(
            crate::objects::itemobject::item_object_set_physics_transform as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"void SetPhysicsTransform(const mat4 &in)",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_activate_physics as *const ())
            .method(as_context, c"ItemObject", c"void ActivatePhysics()", None);
        HostCall::Method(crate::objects::itemobject::item_object_is_held as *const ()).method(
            as_context,
            c"ItemObject",
            c"bool IsHeld()",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_stuck_in_whom as *const ())
            .method(as_context, c"ItemObject", c"int StuckInWhom()", None);
        HostCall::Method(crate::objects::itemobject::item_object_held_by_whom as *const ()).method(
            as_context,
            c"ItemObject",
            c"int HeldByWhom()",
            None,
        );
        HostCall::Method(crate::objects::object::id as *const ()).method(
            as_context,
            c"ItemObject",
            c"int GetID()",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_set_linear_velocity as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"void SetLinearVelocity(vec3)",
                None,
            );
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_label as *const (),
        )
        .method(as_context, c"ItemObject", c"const string& GetLabel()", None);
        HostCall::Method(crate::objects::itemobject::item_object_set_thrown as *const ()).method(
            as_context,
            c"ItemObject",
            c"void SetThrown()",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_set_thrown_straight as *const ())
            .method(as_context, c"ItemObject", c"void SetThrownStraight()", None);
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_mass as *const (),
        )
        .method(as_context, c"ItemObject", c"float GetMass()", None);
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_has_sheathe_attachment as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"bool HasSheatheAttachment()",
            None,
        );
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_num_hands as *const (),
        )
        .method(as_context, c"ItemObject", c"int GetNumHands()", None);
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_type as *const (),
        )
        .method(as_context, c"ItemObject", c"int GetType()", None);
        HostCall::ObjectFirst(self::anonymous_namespace_get_point as *const ()).method(
            as_context,
            c"ItemObject",
            c"vec3 GetPoint(string label)",
            None,
        );
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_num_lines as *const (),
        )
        .method(as_context, c"ItemObject", c"int GetNumLines()", None);
        HostCall::ObjectFirst(self::anonymous_namespace_get_line_start as *const ()).method(
            as_context,
            c"ItemObject",
            c"vec3 GetLineStart(int line_index)",
            None,
        );
        HostCall::ObjectFirst(self::anonymous_namespace_get_line_end as *const ()).method(
            as_context,
            c"ItemObject",
            c"vec3 GetLineEnd(int line_index)",
            None,
        );
        HostCall::ObjectFirst(self::anonymous_namespace_get_line_material as *const ()).method(
            as_context,
            c"ItemObject",
            c"string GetLineMaterial(int line_index)",
            None,
        );
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_sound_modifier as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"const string &GetSoundModifier()",
            None,
        );
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_range_extender as *const (),
        )
        .method(as_context, c"ItemObject", c"float GetRangeExtender()", None);
        HostCall::ObjectFirst(
            crate::objects::itemobject::anonymous_namespace_get_range_multiplier as *const (),
        )
        .method(
            as_context,
            c"ItemObject",
            c"float GetRangeMultiplier()",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_check_thrown_safe as *const ())
            .method(as_context, c"ItemObject", c"bool CheckThrownSafe()", None);
        HostCall::Method(crate::objects::itemobject::item_object_set_safe as *const ()).method(
            as_context,
            c"ItemObject",
            c"void SetSafe()",
            None,
        );
        HostCall::Method(crate::objects::itemobject::item_object_as_get_script_params as *const ())
            .method(
                as_context,
                c"ItemObject",
                c"ScriptParams@ GetScriptParams()",
                None,
            );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"ItemObject"),
            c_text(c"int last_held_char_id_"),
            ITEM_OBJECT_LAST_HELD_CHAR_ID as i32,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_global_property(as_context, c_text(c"const int _collectable"), {
            static CONSTANT: i32 = 3i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(as_context, c_text(c"const int _misc"), {
            static CONSTANT: i32 = 2i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(as_context, c_text(c"const int _weapon"), {
            static CONSTANT: i32 = 1i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(as_context, c_text(c"const int _item_no_type"), {
            static CONSTANT: i32 = 0i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
    }
}

// ItemObjectBloodSurfaceTransformedVertexGetter::GetTransformedVertex
pub(crate) unsafe extern "C" fn item_object_blood_surface_transformed_vertex_getter_get_transformed_vertex(
    this: Ptr,
    val: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::item_object_get_transformed_vertex(
            *this
                .add(ITEM_OBJECT_BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER_ITEM_OBJECT)
                .cast::<Ptr>(),
            val,
        )
    }
}

pub(crate) unsafe extern "C" fn is_thrown_straight(this: Ptr) -> bool {
    unsafe { this.add(ITEM_OBJECT_THROWN).cast::<u32>().read() == K_THROWN_STRAIGHT }
}

pub(crate) unsafe fn play_material_event(
    this: Ptr,
    event: Ptr,
    normal: Ptr,
    position: Ptr,
    gain: f32,
) {
    unsafe {
        item_object_handle_item_object_material_event(this, event, normal, position, gain, 1.0);
    }
}

// Only airborne items with a known thrower qualify for a thrown-weapon hit.
pub(crate) unsafe fn in_flight(item: Ptr) -> bool {
    unsafe {
        item.add(ITEM_OBJECT_LAST_HELD_CHAR_ID).cast::<i32>().read() >= 0
            && matches!(
                item.add(ITEM_OBJECT_THROWN).cast::<u32>().read(),
                K_THROWN | K_THROWN_STRAIGHT
            )
    }
}

mod vertex_source {
    crate::class::derived_class!("45ItemObjectBloodSurfaceTransformedVertexGetter","N12BloodSurface23TransformedVertexGetterE";super::item_object_blood_surface_transformed_vertex_getter_get_transformed_vertex);
    pub(super) unsafe fn init(p: crate::Ptr, owner: crate::Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            p.add(8).cast::<crate::Ptr>().write(owner);
        }
    }
}

pub(in crate::objects) mod lifetime;
