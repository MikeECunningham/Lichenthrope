//! Graphics/animationclient from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: animationclient.cpp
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
#[path = "bindings/animationclient.rs"]
mod ffi;
pub mod layers;
use crate::movement::Vec3;
use crate::{NULL, Ptr, Storage, c_text, text, view};

const ANIMATION_LAYER_ID: usize = 276;
const ANIMATION_LAYER_READER: usize = 24;
const ANIMATION_LAYER_FADE_OPAC: usize = 256;
const ANIMATION_LAYER_OPAC: usize = 260;
const ANIMATION_LAYER_OPAC_MULT: usize = 264;
const ANIMATION_LAYER_FADE_SPEED: usize = 268;
const ANIMATION_LAYER_FADING: usize = 272;
const ANIMATION_CLIENT_CURRENT_ANIM: usize = 2584;
const ANIMATION_CLIENT_READER: usize = 2304;
const ANIMATION_CLIENT_FLAGS: usize = 2744;
const ANIMATION_CLIENT_FADE_OUT: usize = 2256;
const ANIMATION_CLIENT_BLENDMAP: usize = 2536;
const ANIMATION_CONFIG_K_FORCE_IDLE_ANIM: usize = 8;
const ANIMATION_CLIENT_LAYERS: usize = 2280;
const ANIMATION_CLIENT_AS_CONTEXT: usize = 2728;
const ANIMATION_LAYER_FADE_OUT: usize = 0;
const ANIM_INPUT_RETARGET_NEW: usize = 24;
const ANIMATION_CLIENT_RETARGET_NEW: usize = 2752;
const ANIMATION_CLIENT_ANG_ANIM_OUTPUT: usize = 0;
const ANIM_OUTPUT_DELTA_OFFSET: usize = 360;
const ANIM_OUTPUT_DELTA_ROTATION: usize = 372;
const ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW: usize = 2704;
const ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW: usize = 2716;
const ANIMATION_CLIENT_SPECIAL_ROTATION: usize = 2720;
const ANIMATION_CLIENT_ROTATION_MATRIX: usize = 2616;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION: usize = 6;
const ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS: usize = 4;
const ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT: usize = 376;
const FADE_COLLECTION_FADE_OUT: usize = 0;
const ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT2: usize = 752;
const ANIM_OUTPUT_MATRICES: usize = 120;
const ANIM_OUTPUT_WEAPON_MATRICES: usize = 0;
const ANIM_OUTPUT_WEAP_ANIM_INFO_MAP: usize = 288;
const ANIM_OUTPUT_IK_BONES: usize = 168;
const BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM: usize = 88;
const BLENDED_BONE_PATH_TRANSFORM: usize = 60;
const ANIM_OUTPUT_UNMODIFIED_MATRICES: usize = 336;
const ANIM_OUTPUT_WEAPON_WEIGHTS: usize = 48;
const ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS: usize = 24;
const ANIM_OUTPUT_WEAPON_RELATIVE_IDS: usize = 96;
const ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS: usize = 72;
const ANIM_OUTPUT_PHYSICS_WEIGHTS: usize = 144;
const ANIM_OUTPUT_SHAPE_KEYS: usize = 192;
const ANIM_OUTPUT_STATUS_KEYS: usize = 216;
const ANIM_OUTPUT_CENTER_OFFSET: usize = 272;
const ANIM_OUTPUT_ROTATION: usize = 284;
const ANIMATION_CLIENT_BONE_MASSES: usize = 2680;
const ANIMATION_FADE_OUT_READER: usize = 0;
const ANIMATION_FADE_OUT_OPAC: usize = 232;
const ANIMATION_FADE_OUT_FADE_SPEED: usize = 288;
const ANIMATION_FADE_OUT_BLENDMAP: usize = 240;
const ANIMATION_FADE_OUT_OVERSHOOT: usize = 292;
const ANIMATION_CLIENT_AS_FUNCS: usize = 2784;
const LAYER_REMOVED: usize = 0;
const ANIMATION_CLIENT_SKELETON: usize = 2736;
const TIMER_TIMESTEP: usize = 8;
const ANM_SWAP: u32 = 4u32;
const K_ANY_PATH: u32 = 31u32;
const FATAL: u32 = 32u32;

unsafe fn read_layer(item: Ptr) -> layers::Layer {
    unsafe {
        layers::Layer {
            fade: *item.add(ANIMATION_LAYER_FADE_OPAC).cast::<f32>(),
            opacity: *item.add(ANIMATION_LAYER_OPAC).cast::<f32>(),
            multiplier: *item.add(ANIMATION_LAYER_OPAC_MULT).cast::<f32>(),
            speed: *item.add(ANIMATION_LAYER_FADE_SPEED).cast::<f32>(),
            id: *item.add(ANIMATION_LAYER_ID).cast::<i32>(),
            fading: *item.add(ANIMATION_LAYER_FADING).cast::<bool>(),
        }
    }
}
unsafe fn write_layer(item: Ptr, state: &layers::Layer) {
    unsafe {
        *item.add(ANIMATION_LAYER_FADE_OPAC).cast::<f32>() = state.fade;
        *item.add(ANIMATION_LAYER_OPAC).cast::<f32>() = state.opacity;
        *item.add(ANIMATION_LAYER_OPAC_MULT).cast::<f32>() = state.multiplier;
        *item.add(ANIMATION_LAYER_FADE_SPEED).cast::<f32>() = state.speed;
        *item.add(ANIMATION_LAYER_ID).cast::<i32>() = state.id;
        *item.add(ANIMATION_LAYER_FADING).cast::<bool>() = state.fading;
    }
}
unsafe fn layer_ids(
    client: Ptr,
) -> impl ExactSizeIterator<Item = i32> + DoubleEndedIterator + Clone {
    unsafe {
        let items = view::elements::<280>(client.add(ANIMATION_CLIENT_LAYERS));
        (0..items.len() as usize)
            .map(move |i| *items.get(i as u64).add(ANIMATION_LAYER_ID).cast::<i32>())
    }
}
unsafe fn find_layer(client: Ptr, id: i32) -> Option<Ptr> {
    unsafe {
        layers::index(layer_ids(client), id)
            .map(|i| view::elements::<280>(client.add(ANIMATION_CLIENT_LAYERS)).get(i as u64))
    }
}

// AnimationClient::SwapAnimation
pub(crate) unsafe extern "C" fn animation_client_swap_animation(this: Ptr, path: Ptr, flags: i8) {
    unsafe {
        ffi::basic_string_clear(this.add(ANIMATION_CLIENT_CURRENT_ANIM));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::animation_reader_set_callback_string(
                this.add(ANIMATION_CLIENT_READER),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
            );
        }
        ffi::animation_client_set_animation(
            this,
            path,
            100.0f32,
            ((flags as i32) | (ANM_SWAP as i32)) as i8,
        );
    }
}

// AnimationClient::ApplyAnimationFlags
pub(crate) unsafe extern "C" fn animation_client_apply_animation_flags(
    this: Ptr,
    reader: Ptr,
    new_ref: Ptr,
    flags: i8,
) {
    unsafe {
        *this.add(ANIMATION_CLIENT_FLAGS).cast::<i8>() = flags;
        let mode = layers::flags(
            flags as u8,
            ffi::animation_reader_get_mobile(reader),
            ffi::animation_reader_get_super_mobile(reader),
            ffi::animation_reader_get_mirrored(reader),
        );
        let old_time: f32 = if mode.swap {
            ffi::animation_reader_get_absolute_time(reader)
        } else {
            0.0f32
        };
        let last_rotation: f32 = if mode.swap {
            ffi::animation_reader_get_last_rotation(reader)
        } else {
            0.0f32
        };
        ffi::animation_reader_attach_to(reader, new_ref);
        if mode.swap {
            ffi::animation_reader_set_absolute_time(reader, old_time);
            ffi::animation_reader_set_last_rotation(reader, last_rotation);
        } else {
            ffi::animation_reader_set_speed_mult(reader, 1.0f32);
        }
        ffi::animation_reader_set_mobile(reader, mode.mobile);
        ffi::animation_reader_set_super_mobile(reader, mode.super_mobile);
        ffi::animation_reader_set_mirrored(reader, mode.mirrored);
        ffi::animation_reader_clear_blend_anim(reader);
    }
}

// AnimationClient::SetAnimation
pub(crate) unsafe extern "C" fn animation_client_set_animation(
    this: Ptr,
    path: Ptr,
    fade_speed: f32,
    flags: i8,
) {
    unsafe {
        let next_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let next = next_storage.create(|dst| {
            ffi::init_asset_ref(dst);
        });

        let force_idle = *ffi::global_animation_config()
            .add(ANIMATION_CONFIG_K_FORCE_IDLE_ANIM)
            .cast::<bool>();
        let current = this.add(ANIMATION_CLIENT_CURRENT_ANIM);
        if !layers::select(
            &mut (),
            flags as u8,
            force_idle,
            |_| ffi::basic_string_clear(current),
            |_| ffi::std_equal(current, path),
            || ffi::file_exists_cached(path, K_ANY_PATH as i32),
            |_, idle| load_clip(path, next, idle),
        ) {
            return;
        }
        let reader = this.add(ANIMATION_CLIENT_READER);
        if ffi::animation_reader_valid(reader) {
            ffi::fade_collection_add_fading_animation(
                this.add(ANIMATION_CLIENT_FADE_OUT),
                reader,
                this.add(ANIMATION_CLIENT_BLENDMAP),
                fade_speed,
            );
        }
        ffi::animation_client_apply_animation_flags(this, reader, next, flags);
        ffi::basic_string_assign(current, path);
    }
}
unsafe fn load_clip(name: Ptr, asset: Ptr, idle: bool) -> bool {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    asset,
                    if idle {
                        tmp_2.create(|dst| {
                            ffi::return_animation_asset_ref(
                                dst,
                                tmp.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Animations/r_actionidle.xml"),
                                    );
                                }),
                            );
                        })
                    } else {
                        tmp_3.create(|dst| {
                            ffi::return_animation_asset_ref(dst, name);
                        })
                    },
                );
            }
            ffi::asset_ref_valid(asset)
        }
    }
}

// AnimationClient::GetActiveEvents
pub(crate) unsafe extern "C" fn animation_client_get_active_events(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let total_events_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let total_events = total_events_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        {
            let events: Ptr =
                ffi::animation_reader_get_active_events(this.add(ANIMATION_CLIENT_READER));
            while !ffi::queue_empty(events) {
                ffi::queue_push(total_events, ffi::queue_front(events));
                ffi::queue_pop(events);
            }
        }
        {
            let range1: Ptr = this.add(ANIMATION_CLIENT_LAYERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<280>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<280>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let layer: Ptr = view::cursor(begin1);
                    {
                        let events_2: Ptr = ffi::animation_reader_get_active_events(
                            layer.add(ANIMATION_LAYER_READER),
                        );
                        while !ffi::queue_empty(events_2) {
                            ffi::queue_push(total_events, ffi::queue_front(events_2));
                            ffi::queue_pop(events_2);
                        }
                    }
                }
                view::advance_cursor(begin1, 280);
            }
        }
        ffi::init_queue_2(output, total_events);
        output
    }
}

// AnimationClient::SetSpeedMult
pub(crate) unsafe extern "C" fn animation_client_set_speed_mult(this: Ptr, speed_mult: f32) {
    unsafe {
        if ffi::animation_reader_valid(this.add(ANIMATION_CLIENT_READER)) {
            ffi::animation_reader_set_speed_mult(this.add(ANIMATION_CLIENT_READER), speed_mult);
        }
    }
}

// AnimationClient::Update
pub(crate) unsafe extern "C" fn animation_client_update(this: Ptr, timestep: f32) {
    unsafe {
        let reader = this.add(ANIMATION_CLIENT_READER);
        if !ffi::animation_reader_valid(reader) {
            return;
        }
        let blendmap = this.add(ANIMATION_CLIENT_BLENDMAP);
        if ffi::animation_reader_increment_time(reader, blendmap, timestep) {
            let name = ffi::animation_reader_get_callback_string(reader);
            if !view::characters(name).is_empty() {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                let callback = tmp.create(|dst| text::copy(dst, name));
                ffi::as_context_call_script_function(
                    *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
                    callback,
                    NULL,
                    NULL,
                    true,
                );
                let empty = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                ffi::animation_reader_set_callback_string(
                    reader,
                    empty.create(|dst| text::empty(dst)),
                );
            }
        }
        // Completion callbacks can start another clip or edit the layer vector.
        // Re-read it after every script call and never borrow it across the call.
        let fades = |owner| {
            ffi::fade_collection_update(
                owner,
                blendmap,
                *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
                timestep,
            )
        };
        fades(this.add(ANIMATION_CLIENT_FADE_OUT));
        let rows = || view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS));
        for index in 0..rows().len() {
            if index < rows().len() {
                let row = rows().get(index);
                let id = *row.add(ANIMATION_LAYER_ID).cast::<i32>();
                update_fades(
                    row.add(ANIMATION_LAYER_FADE_OUT),
                    blendmap,
                    *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
                    timestep,
                    || find_layer(this, id).map(|current| current.add(ANIMATION_LAYER_FADE_OUT)),
                );
            }
        }
        ffi::animation_client_update_layers(this, timestep);
    }
}

// AnimationClient::GetMatrices
pub(crate) unsafe extern "C" fn animation_client_get_matrices(
    this: Ptr,
    anim_output: Ptr,
    parents: Ptr,
) {
    unsafe {
        if !(ffi::animation_reader_valid(this.add(ANIMATION_CLIENT_READER))) {
            return;
        }
        let ang_anim_input_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_anim_input)));
        let ang_anim_input = ang_anim_input_storage.create(|dst| {
            ffi::init_anim_input(dst, this.add(ANIMATION_CLIENT_BLENDMAP), parents);
        });
        ffi::basic_string_assign(
            ang_anim_input.add(ANIM_INPUT_RETARGET_NEW),
            this.add(ANIMATION_CLIENT_RETARGET_NEW),
        );
        {
            let _p263 = crate::graphics::frame_timers::zone(c"reader.GetMatrices()");
            ffi::animation_reader_get_matrices(
                this.add(ANIMATION_CLIENT_READER),
                this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT),
                ang_anim_input,
            );
        }

        let angular = this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT);
        let offset = angular.add(ANIM_OUTPUT_DELTA_OFFSET).cast::<Vec3>();
        let turn = angular.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>();
        let motion = layers::extract(
            &mut *offset,
            &mut *turn,
            &mut *this.add(ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW).cast(),
            &mut *this.add(ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW).cast(),
            &mut *this.add(ANIMATION_CLIENT_SPECIAL_ROTATION).cast(),
            &*this.add(ANIMATION_CLIENT_ROTATION_MATRIX).cast(),
            ffi::fade_collection_get_opac(this.add(ANIMATION_CLIENT_FADE_OUT)),
        );
        let config = ffi::global_animation_config();
        layers::blend(
            &mut (),
            view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS)).len() as usize,
            !*config
                .add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION)
                .cast::<bool>(),
            !*config
                .add(ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS)
                .cast::<bool>(),
            |_| {
                ffi::fade_collection_apply_angular(
                    this.add(ANIMATION_CLIENT_FADE_OUT),
                    ang_anim_input,
                    angular,
                    this.add(ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT),
                    this.add(ANIMATION_CLIENT_RETARGET_NEW),
                    parents,
                )
            },
            |_, i| overlay(this, parents, i as u64),
        );
        layers::restore(&mut *offset, &mut *turn, motion);
        let matrices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let matrices = matrices_storage.create(|dst| {
            ffi::init_vector(
                dst,
                view::elements::<28>(
                    this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                        .add(ANIM_OUTPUT_MATRICES),
                )
                .len(),
            );
        });
        {
            let _p293 = crate::graphics::frame_timers::zone(c"Apply Parent Rotations");
            if !parents.is_null() {
                if !(view::elements::<4>(parents).len() >= view::elements::<28>(matrices).len()) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"layers.cpp", 295)
                            .bytes(b"Failed assert \x22parents->size() >= matrices.size()\x22")
                            .newline();
                    }
                }

                let local = view::elements::<28>(angular.add(ANIM_OUTPUT_MATRICES));
                let ids = view::elements::<4>(parents);
                let dest = view::elements::<28>(matrices);
                let count = ids.len().min(dest.len()).min(local.len()) as usize;
                if count > 0 {
                    layers::world_pose(
                        std::slice::from_raw_parts(local.first.cast(), count),
                        std::slice::from_raw_parts(ids.first.cast(), count),
                        std::slice::from_raw_parts_mut(dest.first.cast(), count),
                    );
                }
            }
        }
        let weapon_matrices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let weapon_matrices = weapon_matrices_storage.create(|dst| {
            ffi::init_vector_2(
                dst,
                this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                    .add(ANIM_OUTPUT_WEAPON_MATRICES),
            );
        });
        // Apply character rotation modifier
        let weap_anim_info_map: Ptr = this
            .add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
            .add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP);
        {
            let range1: Ptr = this
                .add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_IK_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let ik_bone: Ptr = view::cursor(begin1);
                    {
                        ffi::bone_transform_assign(
                            ik_bone.add(BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM),
                            ik_bone.add(BLENDED_BONE_PATH_TRANSFORM),
                        );
                    }
                }
                view::advance_cursor(begin1, 120);
            }
        }
        ffi::vector_assign(anim_output.add(ANIM_OUTPUT_UNMODIFIED_MATRICES), matrices);
        // Put together output
        ffi::vector_assign(anim_output.add(ANIM_OUTPUT_MATRICES), matrices);
        ffi::map_assign(
            anim_output.add(ANIM_OUTPUT_WEAP_ANIM_INFO_MAP),
            weap_anim_info_map,
        );
        ffi::vector_assign(
            anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES),
            weapon_matrices,
        );
        ffi::vector_assign_2(
            anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHTS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_WEAPON_WEIGHTS),
        );
        ffi::vector_assign_2(
            anim_output.add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS),
        );
        ffi::vector_assign_3(
            anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_WEAPON_RELATIVE_IDS),
        );
        ffi::vector_assign_2(
            anim_output.add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS),
        );
        ffi::vector_assign_2(
            anim_output.add(ANIM_OUTPUT_PHYSICS_WEIGHTS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_PHYSICS_WEIGHTS),
        );
        ffi::vector_assign_4(
            anim_output.add(ANIM_OUTPUT_IK_BONES),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_IK_BONES),
        );
        ffi::vector_assign_5(
            anim_output.add(ANIM_OUTPUT_SHAPE_KEYS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_SHAPE_KEYS),
        );
        ffi::vector_assign_6(
            anim_output.add(ANIM_OUTPUT_STATUS_KEYS),
            this.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
                .add(ANIM_OUTPUT_STATUS_KEYS),
        );

        let center = *angular.add(ANIM_OUTPUT_CENTER_OFFSET).cast::<Vec3>();
        let delta = *offset;
        layers::world_motion(
            &*this.add(ANIMATION_CLIENT_ROTATION_MATRIX).cast(),
            &center,
            &delta,
            &mut *anim_output.add(ANIM_OUTPUT_CENTER_OFFSET).cast(),
            &mut *anim_output.add(ANIM_OUTPUT_DELTA_OFFSET).cast(),
        );
        *anim_output.add(ANIM_OUTPUT_ROTATION).cast::<f32>() = *this
            .add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
            .add(ANIM_OUTPUT_ROTATION)
            .cast::<f32>();
        *anim_output.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>() = *this
            .add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT)
            .add(ANIM_OUTPUT_DELTA_ROTATION)
            .cast::<f32>();
    }
}
unsafe fn overlay(c: Ptr, parents: Ptr, index: u64) {
    unsafe {
        {
            let layer: Ptr = view::elements::<280>(c.add(ANIMATION_CLIENT_LAYERS)).get(index);
            let input_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_anim_input)));
            let input = input_storage.create(|dst| {
                ffi::init_anim_input(dst, c.add(ANIMATION_CLIENT_BLENDMAP), parents);
            });
            ffi::basic_string_assign(
                input.add(ANIM_INPUT_RETARGET_NEW),
                c.add(ANIMATION_CLIENT_RETARGET_NEW),
            );
            ffi::animation_reader_get_matrices(
                layer.add(ANIMATION_LAYER_READER),
                c.add(ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT),
                input,
            );
            if !(view::elements::<296>(
                layer
                    .add(ANIMATION_LAYER_FADE_OUT)
                    .add(FADE_COLLECTION_FADE_OUT),
            )
            .is_empty())
            {
                ffi::fade_collection_apply_angular(
                    layer.add(ANIMATION_LAYER_FADE_OUT),
                    input,
                    c.add(ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT),
                    c.add(ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT2),
                    c.add(ANIMATION_CLIENT_RETARGET_NEW),
                    parents,
                );
            }
            {
                let tmp = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
                ffi::anim_output_assign(
                    c.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT),
                    tmp.create(|dst| {
                        ffi::add_mix(
                            dst,
                            c.add(ANIMATION_CLIENT_ANG_ANIM_OUTPUT),
                            c.add(ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT),
                            *layer.add(ANIMATION_LAYER_OPAC).cast::<f32>(),
                        );
                    }),
                );
            }
        }
    }
}

// AnimationClient::SetBlendCoord
pub(crate) unsafe extern "C" fn animation_client_set_blend_coord(
    this: Ptr,
    label: Ptr,
    coord: f32,
) {
    unsafe {
        *(ffi::map_at(this.add(ANIMATION_CLIENT_BLENDMAP), label)).cast::<f32>() = coord;
    }
}

// FadeCollection::Update
pub(crate) unsafe extern "C" fn fade_collection_update(
    this: Ptr,
    blendmap: Ptr,
    as_context: Ptr,
    timestep: f32,
) {
    unsafe {
        update_fades(this, blendmap, as_context, timestep, || Some(this));
    }
}

/// Scripts may add a clip and move the vector of layers, or reset it.
/// A fade is addressed by its ordinal in the collection. After a script
/// returns only erase the expired entry if it is still there.
unsafe fn update_fades(
    mut owner: Ptr,
    blendmap: Ptr,
    as_context: Ptr,
    timestep: f32,
    resolve: impl Fn() -> Option<Ptr>,
) {
    unsafe {
        let mut index = 0;
        loop {
            let rows = view::elements::<296>(owner.add(FADE_COLLECTION_FADE_OUT));
            if index >= rows.len() {
                break;
            }
            let old = rows.get(index);
            let reader = old.add(ANIMATION_FADE_OUT_READER);
            ffi::animation_reader_increment_time(reader, blendmap, timestep);
            if !layers::fade_tick(
                &mut *old.add(ANIMATION_FADE_OUT_OPAC).cast::<f32>(),
                *old.add(ANIMATION_FADE_OUT_FADE_SPEED).cast::<f32>(),
                timestep,
            ) {
                index += 1;
                continue;
            }
            let name = ffi::animation_reader_get_callback_string(reader);
            if !view::characters(name).is_empty() {
                let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                let saved = storage.create(|dst| text::copy(dst, name));
                ffi::as_context_call_script_function_2(as_context, saved);
                let Some(current) = resolve() else {
                    return;
                };
                owner = current;
                let rows = view::elements::<296>(owner.add(FADE_COLLECTION_FADE_OUT));
                if index >= rows.len() {
                    return;
                }
                let item = rows.get(index);
                if *item.add(ANIMATION_FADE_OUT_OPAC).cast::<f32>() > 0.0 {
                    return;
                }
                let callback =
                    ffi::animation_reader_get_callback_string(item.add(ANIMATION_FADE_OUT_READER));
                if !text::equal(saved, callback) {
                    return;
                }
                text::clear(callback);
            }
            let vector = owner.add(FADE_COLLECTION_FADE_OUT);
            let mut pos = view::elements::<296>(vector).get(index);
            let mut after = NULL;
            ffi::vector_erase((&raw mut after).cast(), vector, (&raw mut pos).cast());
        }
    }
}

// FadeCollection::ApplyAngular
pub(crate) unsafe extern "C" fn fade_collection_apply_angular(
    this: Ptr,
    _ang_anim_input: Ptr,
    ang_anim_output: Ptr,
    temp_ang_anim_output: Ptr,
    retarget_new: Ptr,
    parents: Ptr,
) {
    unsafe {
        let fades = view::elements::<296>(this.add(FADE_COLLECTION_FADE_OUT));
        for i in (0..fades.len()).rev() {
            let old = fades.get(i);
            {
                let input_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_anim_input)));
                let input = input_storage.create(|dst| {
                    ffi::init_anim_input(dst, old.add(ANIMATION_FADE_OUT_BLENDMAP), parents);
                });
                ffi::basic_string_assign(input.add(ANIM_INPUT_RETARGET_NEW), retarget_new);
                ffi::animation_reader_get_matrices(
                    old.add(ANIMATION_FADE_OUT_READER),
                    temp_ang_anim_output,
                    input,
                );
            }
            let weight = layers::fade_weight(
                *old.add(ANIMATION_FADE_OUT_OPAC).cast::<f32>(),
                *old.add(ANIMATION_FADE_OUT_OVERSHOOT).cast::<bool>(),
            );
            let tmp = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
            ffi::anim_output_assign(
                ang_anim_output,
                tmp.create(|dst| {
                    ffi::mix(dst, ang_anim_output, temp_ang_anim_output, weight);
                }),
            );
        }
    }
}

// FadeCollection::AddFadingAnimation
pub(crate) unsafe extern "C" fn fade_collection_add_fading_animation(
    this: Ptr,
    reader: Ptr,
    blendmap: Ptr,
    fade_speed: f32,
) {
    unsafe {
        ffi::vector_resize(
            this.add(FADE_COLLECTION_FADE_OUT),
            (view::elements::<296>(this.add(FADE_COLLECTION_FADE_OUT)).len())
                .wrapping_add(1i32 as u64),
        );
        let start = layers::fade_start(fade_speed);
        let fade: Ptr = view::elements::<296>(this.add(FADE_COLLECTION_FADE_OUT)).back();
        ffi::animation_reader_assign(fade.add(ANIMATION_FADE_OUT_READER), reader);
        ffi::map_assign_2(fade.add(ANIMATION_FADE_OUT_BLENDMAP), blendmap);
        *fade.add(ANIMATION_FADE_OUT_OPAC).cast::<f32>() = start.opacity;
        *fade.add(ANIMATION_FADE_OUT_FADE_SPEED).cast::<f32>() = start.speed;
        *fade.add(ANIMATION_FADE_OUT_OVERSHOOT).cast::<bool>() = start.overshoot;
    }
}

// FadeCollection::clear
pub(crate) unsafe extern "C" fn fade_collection_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(FADE_COLLECTION_FADE_OUT));
    }
}

// FadeCollection::GetOpac
pub(crate) unsafe extern "C" fn fade_collection_get_opac(this: Ptr) -> f32 {
    unsafe {
        let fades = view::elements::<296>(this.add(FADE_COLLECTION_FADE_OUT));
        layers::fade_remaining(
            (0..fades.len()).map(|i| *fades.get(i).add(ANIMATION_FADE_OUT_OPAC).cast::<f32>()),
        )
    }
}

// AnimationClient::UpdateLayers
pub(crate) unsafe extern "C" fn animation_client_update_layers(this: Ptr, timestep: f32) {
    unsafe {
        let vector = this.add(ANIMATION_CLIENT_LAYERS);
        let mut index = 0;
        loop {
            let rows = view::elements::<280>(vector);
            if index >= rows.len() {
                break;
            }
            let item = rows.get(index);
            let reader = item.add(ANIMATION_LAYER_READER);
            ffi::animation_reader_increment_time(
                reader,
                this.add(ANIMATION_CLIENT_BLENDMAP),
                timestep,
            );
            let mut state = read_layer(item);
            let remove = layers::tick(&mut state, timestep, ffi::animation_reader_finished(reader));
            write_layer(item, &state);
            if !remove {
                index += 1;
                continue;
            }
            // The script sees the expired layer until the notification returns.
            // Retain the ID by value. A callback may resize the vector or reset it.
            let mut id = state.id;
            {
                let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                let args = args_storage.create(|dst| {
                    ffi::init_as_arglist(dst);
                });
                ffi::as_arglist_add(args, (&raw mut id).cast());
                ffi::as_context_call_script_function_3(
                    *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
                    *this
                        .add(ANIMATION_CLIENT_AS_FUNCS)
                        .add(LAYER_REMOVED)
                        .cast::<i32>(),
                    args,
                );
            }
            let Some(mut pos) = find_layer(this, state.id) else {
                return;
            };
            if *pos.add(ANIMATION_LAYER_FADE_OPAC).cast::<f32>() > 0.0 {
                return;
            }
            let mut after = NULL;
            ffi::vector_erase_2((&raw mut after).cast(), vector, (&raw mut pos).cast());
        }
    }
}

// AnimationClient::SetASContext
pub(crate) unsafe extern "C" fn animation_client_set_as_context(this: Ptr, as_context: Ptr) {
    unsafe {
        *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>() = as_context;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(ANIMATION_CLIENT_AS_FUNCS)
                .add(LAYER_REMOVED)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void LayerRemoved(int id)"));
                }),
                true,
            );
        }
        ffi::as_context_load_expected_functions(
            *this.add(ANIMATION_CLIENT_AS_CONTEXT).cast::<Ptr>(),
        );
    }
}

// AnimationClient::SetCallbackString
pub(crate) unsafe extern "C" fn animation_client_set_callback_string(
    this: Ptr,
    callback_string: Ptr,
) {
    unsafe {
        ffi::animation_reader_set_callback_string(
            this.add(ANIMATION_CLIENT_READER),
            callback_string,
        );
    }
}

// AnimationClient::SetRotationMatrix
pub(crate) unsafe extern "C" fn animation_client_set_rotation_matrix(this: Ptr, matrix: Ptr) {
    unsafe {
        ffi::mat4_assign(this.add(ANIMATION_CLIENT_ROTATION_MATRIX), matrix);
    }
}

// AnimationClient::GetRotationMatrix
pub(crate) unsafe extern "C" fn animation_client_get_rotation_matrix(this: Ptr) -> Ptr {
    unsafe { this.add(ANIMATION_CLIENT_ROTATION_MATRIX) }
}

// AnimationClient::SetBoneMasses
pub(crate) unsafe extern "C" fn animation_client_set_bone_masses(this: Ptr, bone_masses: Ptr) {
    unsafe {
        ffi::vector_assign_2(this.add(ANIMATION_CLIENT_BONE_MASSES), bone_masses);
    }
}

// AnimationClient::Reset
pub(crate) unsafe extern "C" fn animation_client_reset(this: Ptr) {
    unsafe {
        // Reset also runs on construction, before the first SetAnimation.
        *this.add(ANIMATION_CLIENT_FLAGS) = 0;
        ffi::basic_string_clear(this.add(ANIMATION_CLIENT_CURRENT_ANIM));
        ffi::fade_collection_clear(this.add(ANIMATION_CLIENT_FADE_OUT));
        ffi::vector_clear_2(this.add(ANIMATION_CLIENT_LAYERS));
        ffi::animation_reader_clear(this.add(ANIMATION_CLIENT_READER));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(this.add(ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW));
        }
        *this
            .add(ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW)
            .cast::<f32>() = 0.0f32;
        *this.add(ANIMATION_CLIENT_SPECIAL_ROTATION).cast::<f32>() = 0.0f32;
    }
}

// AnimationClient::SetSkeleton
pub(crate) unsafe extern "C" fn animation_client_set_skeleton(this: Ptr, skeleton: Ptr) {
    unsafe {
        *this.add(ANIMATION_CLIENT_SKELETON).cast::<Ptr>() = skeleton;
    }
}

// AnimationClient::SetRetargeting
pub(crate) unsafe extern "C" fn animation_client_set_retargeting(this: Ptr, new_path: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(ANIMATION_CLIENT_RETARGET_NEW), new_path);
    }
}

// AnimationClient::AddLayer
pub(crate) unsafe extern "C" fn animation_client_add_layer(
    this: Ptr,
    path: Ptr,
    fade_speed: f32,
    flags: i8,
) -> i32 {
    unsafe {
        let new_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let new_ref = new_ref_storage.create(|dst| {
            ffi::return_animation_asset_ref(dst, path);
        });
        if ffi::asset_ref_valid(new_ref) {
            let state = layers::new(
                layer_ids(this),
                fade_speed,
                *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
            );
            ffi::vector_emplace_back(this.add(ANIMATION_CLIENT_LAYERS));
            write_layer(
                view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS)).back(),
                &state,
            );
            ffi::animation_client_apply_animation_flags(
                this,
                (view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS)).back())
                    .add(ANIMATION_LAYER_READER),
                new_ref,
                flags,
            );
            return *((view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS)).back())
                .add(ANIMATION_LAYER_ID))
            .cast::<i32>();
        }
        1i32.wrapping_neg()
    }
}

// "int RemoveLayer" is part of the public script API. The original
// binding discarded the result, leaving a stale register for the caller.
pub(crate) unsafe extern "C" fn script_remove_layer(this: Ptr, which: i32, fade_speed: f32) -> i32 {
    unsafe {
        let Some(item) = find_layer(this, which) else {
            return 0;
        };
        *item.add(ANIMATION_LAYER_FADE_SPEED).cast::<f32>() = fade_speed;
        *item.add(ANIMATION_LAYER_FADING).cast::<bool>() = true;
        1
    }
}

// AnimationClient::SetLayerOpacity
pub(crate) unsafe extern "C" fn animation_client_set_layer_opacity(
    this: Ptr,
    which: i32,
    opac: f32,
) {
    unsafe {
        if let Some(item) = find_layer(this, which) {
            *item.add(ANIMATION_LAYER_OPAC_MULT).cast::<f32>() = layers::multiplier(opac);
        }
    }
}

// AnimationClient::SetBlendAnimation
pub(crate) unsafe extern "C" fn animation_client_set_blend_animation(this: Ptr, path: Ptr) {
    unsafe {
        let new_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let new_ref = new_ref_storage.create(|dst| {
            ffi::return_animation_asset_ref(dst, path);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::animation_reader_set_blend_anim(
                this.add(ANIMATION_CLIENT_READER),
                tmp_2.create(|dst| {
                    ffi::init_asset_ref_2(dst, new_ref);
                }),
            );
        }
    }
}

// AnimationClient::AddAnimationOffset
pub(crate) unsafe extern "C" fn animation_client_add_animation_offset(this: Ptr, offset: Ptr) {
    unsafe {
        let value = *offset.cast::<Vec3>();
        layers::add_offset(
            &mut *this
                .add(ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW)
                .cast::<Vec3>(),
            &value,
        );
    }
}

// AnimationClient::AddAnimationRotOffset
pub(crate) unsafe extern "C" fn animation_client_add_animation_rot_offset(this: Ptr, offset: f32) {
    unsafe {
        layers::add_rotation(
            &mut *this.add(ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW).cast(),
            &mut *this.add(ANIMATION_CLIENT_SPECIAL_ROTATION).cast(),
            offset,
        );
    }
}

// AnimationClient::ClearBlendAnimation
pub(crate) unsafe extern "C" fn animation_client_clear_blend_animation(this: Ptr) {
    unsafe {
        ffi::animation_reader_clear_blend_anim(this.add(ANIMATION_CLIENT_READER));
    }
}

// AnimationClient::GetAnimationEventTime
pub(crate) unsafe extern "C" fn animation_client_get_animation_event_time(
    this: Ptr,
    event_name: Ptr,
) -> f32 {
    unsafe {
        ffi::animation_reader_get_animation_event_time(
            this.add(ANIMATION_CLIENT_READER),
            event_name,
            this.add(ANIMATION_CLIENT_BLENDMAP),
        )
    }
}

// AnimationClient::AnimationClient
pub(crate) mod lifetime;

// AnimationClient::GetTimeUntilEvent
pub(crate) unsafe extern "C" fn animation_client_get_time_until_event(
    this: Ptr,
    event: Ptr,
) -> f32 {
    unsafe {
        let base =
            ffi::animation_reader_get_time_until_event(this.add(ANIMATION_CLIENT_READER), event);
        let rows = view::elements::<280>(this.add(ANIMATION_CLIENT_LAYERS));
        layers::event(
            base,
            (0..rows.len()).map(|i| {
                ffi::animation_reader_get_time_until_event(
                    rows.get(i).add(ANIMATION_LAYER_READER),
                    event,
                )
            }),
        )
    }
}

// AnimationClient::SetAnimatedItemID
pub(crate) unsafe extern "C" fn animation_client_set_animated_item_id(
    this: Ptr,
    index: i32,
    id: i32,
) {
    unsafe {
        ffi::animation_reader_set_animated_item_id(this.add(ANIMATION_CLIENT_READER), index, id);
    }
}

// AnimationClient::SetLayerItemID
pub(crate) unsafe extern "C" fn animation_client_set_layer_item_id(
    this: Ptr,
    layer_id: i32,
    index: i32,
    item_id: i32,
) {
    unsafe {
        if let Some(item) = find_layer(this, layer_id) {
            ffi::animation_reader_set_animated_item_id(
                item.add(ANIMATION_LAYER_READER),
                index,
                item_id,
            );
        }
    }
}

// AnimationClient::GetCurrAnim
pub(crate) unsafe extern "C" fn animation_client_get_curr_anim(this: Ptr) -> Ptr {
    unsafe { this.add(ANIMATION_CLIENT_CURRENT_ANIM) }
}

// AnimationClient::GetNormalizedAnimTime
pub(crate) unsafe extern "C" fn animation_client_get_normalized_anim_time(this: Ptr) -> f32 {
    unsafe { ffi::animation_reader_get_time(this.add(ANIMATION_CLIENT_READER)) }
}

// AnimationClient::GetAnimationSpeed
pub(crate) unsafe extern "C" fn animation_client_get_animation_speed(this: Ptr) -> f32 {
    unsafe {
        ffi::animation_reader_get_speed_normalized(
            this.add(ANIMATION_CLIENT_READER),
            this.add(ANIMATION_CLIENT_BLENDMAP),
        )
    }
}

// AnimationClient::RemoveAllLayers
pub(crate) unsafe extern "C" fn animation_client_remove_all_layers(this: Ptr) {
    unsafe {
        ffi::vector_clear_2(this.add(ANIMATION_CLIENT_LAYERS));
    }
}

pub(crate) mod witness;
