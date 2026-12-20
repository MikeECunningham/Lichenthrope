//! Sound/sound from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: sound.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The sound class loads, manages, and plays sound effects
//                 Not that this class might be run in a separate thread from the main
//                 application, meaning thay any modifications have to be made with case, ensuring
//                 that all calls to the outside application or third part libraries are thread-safe.
//
//                 Additionally, this class, and system takes ownership of OpenAL. Meaning that no other
//                 Subsystem is allowed to directly communicate with the OpenAL API as it's not thread-safe.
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
#[path = "bindings/sound.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const SOUND_M_LAST_GAME_TIME_SCALE: usize = 0;
const SOUND_M_LAST_GAME_TIMESTEP: usize = 4;
const SOUND_M_ACCUM_GAME_TIMESTEP: usize = 8;
const SOUND_M_AUDIO: usize = 16;
const SOUND_M_SOUNDTRACK: usize = 384;
const SOUND_M_AIR_WHOOSH_SOUND: usize = 66312;
const SOUND_WHOOSH_ACTIVE_COUNTDOWN: usize = 66320;
const SOUND_AMBIENT_TRIANGLES: usize = 66328;
const SOUND_PLAY_GROUP_RAND_STATE: usize = 66352;
const AMBIENT_TRIANGLE_VOL: usize = 92;
const AMBIENT_TRIANGLE_HANDLES: usize = 32;
const AMBIENT_TRIANGLE_REL_DIR: usize = 56;
const SOUND_PLAY_INFO_PATH: usize = 48;
const SOUND_PLAY_INFO_VOLUME: usize = 28;
const SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH: usize = 80;
const SOUND_PLAY_INFO_POSITION: usize = 0;
const SOUND_GROUP_PLAY_INFO_POSITION: usize = 0;
const SOUND_PLAY_INFO_OCCLUSION_POSITION: usize = 12;
const SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION: usize = 12;
const SOUND_GROUP_PLAY_INFO_VOLUME: usize = 192;
const SOUND_GROUP_PLAY_INFO_GAIN: usize = 24;
const SOUND_GROUP_PLAY_INFO_PITCH_SHIFT: usize = 36;
const SOUND_PLAY_INFO_PITCH: usize = 24;
const SOUND_GROUP_PLAY_INFO_CREATED_BY_ID: usize = 144;
const SOUND_PLAY_INFO_CREATED_BY_ID: usize = 80;
const SOUND_PLAY_INFO_FILTER_INFO: usize = 88;
const SOUND_GROUP_PLAY_INFO_FILTER_INFO: usize = 152;
const SOUND_GROUP_PLAY_INFO_MAX_GAIN: usize = 28;
const SOUND_PLAY_INFO_MAX_GAIN: usize = 36;
const SOUND_GROUP_PLAY_INFO_PRIORITY: usize = 149;
const SOUND_PLAY_INFO_PRIORITY: usize = 46;
const SOUND_GROUP_PLAY_INFO_FLAGS: usize = 148;
const SOUND_PLAY_INFO_FLAGS: usize = 45;
const SOUND_GROUP_PLAY_INFO_MAX_DISTANCE: usize = 196;
const SOUND_PLAY_INFO_MAX_DISTANCE: usize = 40;
const SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK: usize = 200;
const SOUND_PLAY_INFO_PLAY_PAST_TICK: usize = 128;
const SOUND_PLAY_INFO_LOOPING: usize = 44;
const AMBIENT_TRIANGLE_PATH: usize = 0;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_NO_OCCLUSION: u32 = 1u32;

// Sound::Sound
pub(crate) unsafe fn initialize_sound_sound(this: Ptr, preferred_device: Ptr) {
    unsafe {
        *this.add(SOUND_M_LAST_GAME_TIME_SCALE).cast::<f32>() = 1.0f32;
        *this.add(SOUND_M_LAST_GAME_TIMESTEP).cast::<f32>() = 0.0f32;
        *this.add(SOUND_M_ACCUM_GAME_TIMESTEP).cast::<f32>() = 0.0f32;
        ffi::init_al_audio(this.add(SOUND_M_AUDIO), preferred_device, 1.0f32, 1.0f32);
        ffi::init_soundtrack(this.add(SOUND_M_SOUNDTRACK), 0.5f32);
        ffi::init_unique_ptr(this.add(SOUND_M_AIR_WHOOSH_SOUND));
        *this.add(SOUND_WHOOSH_ACTIVE_COUNTDOWN).cast::<i32>() = 0i32;
        ffi::init_vector(this.add(SOUND_AMBIENT_TRIANGLES));
        zero_bytes(this.add(SOUND_PLAY_GROUP_RAND_STATE), 16);
        ffi::al_audio_set_distance_model(this.add(SOUND_M_AUDIO), 53250i32);
        ffi::al_audio_subscribe(this.add(SOUND_M_AUDIO), this.add(SOUND_M_SOUNDTRACK));
        ffi::pcg32_srandom_r(
            this.add(SOUND_PLAY_GROUP_RAND_STATE),
            3735928559u32 as u64,
            4207869677u32 as u64,
        );
    }
}

// Sound::Dispose
pub(crate) unsafe extern "C" fn sound_dispose(this: Ptr) {
    unsafe {
        ffi::al_audio_dispose(this.add(SOUND_M_AUDIO));
        ffi::soundtrack_dispose(this.add(SOUND_M_SOUNDTRACK));
    }
}

// Sound::Update
pub(crate) unsafe extern "C" fn sound_update(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SOUND_AMBIENT_TRIANGLES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let a_t: Ptr = view::cursor(begin1);
                    {
                        {
                            let mut j: u32 = 0i32 as u32;
                            while j < (3i32 as u32) {
                                {
                                    {
                                        *(array_element::<4>(
                                            a_t.add(AMBIENT_TRIANGLE_VOL),
                                            j as isize,
                                        ))
                                        .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                            1.0f32,
                                            *(array_element::<4>(
                                                a_t.add(AMBIENT_TRIANGLE_VOL),
                                                j as isize,
                                            ))
                                            .cast::<f32>()
                                                + *this
                                                    .add(SOUND_M_ACCUM_GAME_TIMESTEP)
                                                    .cast::<f32>(),
                                        );
                                    }
                                    ffi::sound_set_volume(
                                        this,
                                        array_element::<8>(
                                            a_t.add(AMBIENT_TRIANGLE_HANDLES),
                                            j as isize,
                                        ),
                                        *(array_element::<4>(
                                            a_t.add(AMBIENT_TRIANGLE_VOL),
                                            j as isize,
                                        ))
                                        .cast::<f32>(),
                                    );
                                }
                                j = j.wrapping_add(1u32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 104);
            }
        }
        if *this.add(SOUND_M_LAST_GAME_TIME_SCALE).cast::<f32>() == 1.0f32 {
            ffi::al_audio_set_pitch(this.add(SOUND_M_AUDIO), 1.0f32);
        } else {
            ffi::al_audio_set_pitch(
                this.add(SOUND_M_AUDIO),
                *this.add(SOUND_M_LAST_GAME_TIME_SCALE).cast::<f32>(),
            );
        }
        ffi::al_audio_update(
            this.add(SOUND_M_AUDIO),
            *this.add(SOUND_M_ACCUM_GAME_TIMESTEP).cast::<f32>(),
        );
        *this.add(SOUND_M_ACCUM_GAME_TIMESTEP).cast::<f32>() = 0.0f32;
        if *this.add(SOUND_WHOOSH_ACTIVE_COUNTDOWN).cast::<i32>() > 0i32 {
            {
                let place = this.add(SOUND_WHOOSH_ACTIVE_COUNTDOWN);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
            if *this.add(SOUND_WHOOSH_ACTIVE_COUNTDOWN).cast::<i32>() == 0i32 {
                ffi::sound_set_air_whoosh(this, 0i32 as f32);
            }
        }
    }
}

// Sound::UpdateGameTimestep
pub(crate) unsafe extern "C" fn sound_update_game_timestep(this: Ptr, timestep: f32) {
    unsafe {
        *this.add(SOUND_M_LAST_GAME_TIMESTEP).cast::<f32>() = timestep;
        {
            let place = this.add(SOUND_M_ACCUM_GAME_TIMESTEP);
            *place.cast::<f32>() = *place.cast::<f32>() + timestep;
        };
    }
}

// Sound::UpdateGameTimescale
pub(crate) unsafe extern "C" fn sound_update_game_timescale(this: Ptr, time_scale: f32) {
    unsafe {
        *this.add(SOUND_M_LAST_GAME_TIME_SCALE).cast::<f32>() = time_scale;
    }
}

// Sound::updateListener
pub(crate) unsafe extern "C" fn sound_update_listener(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut vel: crate::view::Components<3>,
    mut facing: crate::view::Components<3>,
    mut up: crate::view::Components<3>,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let vel = (&raw mut vel).cast::<u8>();
    let facing = (&raw mut facing).cast::<u8>();
    let up = (&raw mut up).cast::<u8>();
    unsafe {
        ffi::al_audio_set_listener_position(this.add(SOUND_M_AUDIO), pos);
        ffi::al_audio_set_listener_velocity(this.add(SOUND_M_AUDIO), vel);
        ffi::al_audio_set_listener_orientation(this.add(SOUND_M_AUDIO), facing, up);
        {
            let range1: Ptr = this.add(SOUND_AMBIENT_TRIANGLES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let a_t: Ptr = view::cursor(begin1);
                    {
                        {
                            let mut j: u32 = 0i32 as u32;
                            while j < (3i32 as u32) {
                                {
                                    {
                                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::sound_set_position(
                                            this,
                                            array_element::<8>(
                                                a_t.add(AMBIENT_TRIANGLE_HANDLES),
                                                j as isize,
                                            ),
                                            tmp.create(|dst| {
                                                view::Components::<3>::load(pos)
                                                    .add(view::Components::<3>::load(
                                                        array_element::<12>(
                                                            a_t.add(AMBIENT_TRIANGLE_REL_DIR),
                                                            j as isize,
                                                        ),
                                                    ))
                                                    .store(dst);
                                            }),
                                        );
                                    }
                                    ffi::sound_set_velocity(
                                        this,
                                        array_element::<8>(
                                            a_t.add(AMBIENT_TRIANGLE_HANDLES),
                                            j as isize,
                                        ),
                                        vel,
                                    );
                                }
                                j = j.wrapping_add(1u32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 104);
            }
        }
    }
}

// Sound::CreateHandle
pub(crate) unsafe extern "C" fn sound_create_handle(this: Ptr) -> u64 {
    unsafe { ffi::al_audio_get_next_handle(this.add(SOUND_M_AUDIO)) }
}

// Sound::Play
pub(crate) unsafe extern "C" fn sound_play(this: Ptr, handle: Ptr, spi: Ptr) {
    unsafe {
        // (Overgrowth Online: only the check, remembered: the audio finds the file itself)
        if !(ffi::file_exists_cached(
            spi.add(SOUND_PLAY_INFO_PATH),
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        )) {
            let error_text_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let error_text = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                error_text_storage.create(|dst| {
                    ffi::std_add(
                        dst,
                        c_text(c"Could not find sound file: "),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, spi.add(SOUND_PLAY_INFO_PATH));
                        }),
                    );
                })
            };
            ffi::display_error(c_text(c"Error"), view::characters(error_text).first);
        }
        if (*spi.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>() as f64) >= 0.0f64 {
            ffi::al_audio_play(this.add(SOUND_M_AUDIO), handle, spi);
        } else {
            let k_buf_size: i32 = 256i32;
            let buf_storage = std::pin::pin!(Storage::<256>::new(None));
            let buf = buf_storage.zeroed();
            ffi::format_string(
                buf,
                k_buf_size,
                c_text(c"Playing sound with negative volume: %s"),
                view::characters(spi.add(SOUND_PLAY_INFO_PATH)).first,
            );
            ffi::display_error(c_text(c"Error"), buf);
        }
    }
}

// Sound::PlayGroup
pub(crate) unsafe extern "C" fn sound_play_group(this: Ptr, handle: Ptr, sgpi: Ptr) {
    unsafe {
        let sound_info_storage =
            std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let sound_info = sound_info_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        if view::characters(sgpi.add(SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH)).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    sound_info.add(SOUND_PLAY_INFO_PATH),
                    tmp.create(|dst| {
                        ffi::sound_group_play_info_get_a_random_ordered_sound_path(
                            dst,
                            sgpi,
                            this.add(SOUND_PLAY_GROUP_RAND_STATE),
                        );
                    }),
                );
            }
        } else {
            ffi::basic_string_assign_2(
                sound_info.add(SOUND_PLAY_INFO_PATH),
                sgpi.add(SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH),
            );
        }
        view::Components::<3>::load(sgpi.add(SOUND_GROUP_PLAY_INFO_POSITION))
            .store(sound_info.add(SOUND_PLAY_INFO_POSITION));
        view::Components::<3>::load(sgpi.add(SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION))
            .store(sound_info.add(SOUND_PLAY_INFO_OCCLUSION_POSITION));
        *sound_info.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_VOLUME).cast::<f32>()
                * *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>();
        *sound_info.add(SOUND_PLAY_INFO_PITCH).cast::<f32>() =
            1.0f32 * *sgpi.add(SOUND_GROUP_PLAY_INFO_PITCH_SHIFT).cast::<f32>();
        *sound_info.add(SOUND_PLAY_INFO_CREATED_BY_ID).cast::<i32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_CREATED_BY_ID).cast::<i32>();
        ffi::filter_info_assign(
            sound_info.add(SOUND_PLAY_INFO_FILTER_INFO),
            sgpi.add(SOUND_GROUP_PLAY_INFO_FILTER_INFO),
        );
        *sound_info.add(SOUND_PLAY_INFO_MAX_GAIN).cast::<f32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_MAX_GAIN).cast::<f32>();
        *sound_info.add(SOUND_PLAY_INFO_PRIORITY).cast::<u8>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_PRIORITY).cast::<u8>();
        *sound_info.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>();
        *sound_info.add(SOUND_PLAY_INFO_MAX_DISTANCE).cast::<f32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_MAX_DISTANCE).cast::<f32>();
        *sound_info.add(SOUND_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>();
        {
            let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            ffi::sound_play(
                this,
                handle,
                tmp_2.create(|dst| {
                    ffi::init_sound_play_info_2(dst, sound_info);
                }),
            )
        }
    }
}

// Sound::setAirWhoosh
pub(crate) unsafe extern "C" fn sound_set_air_whoosh(this: Ptr, mut amount: f32, pitch: f32) {
    unsafe {
        *this.add(SOUND_WHOOSH_ACTIVE_COUNTDOWN).cast::<i32>() = 60i32;
        {
            amount = crate::math::scalar::maximum::<f32>(
                0.0f32,
                crate::math::scalar::minimum::<f32>(1.0f32, amount),
            );
        }
        if ffi::unique_ptr_get(this.add(SOUND_M_AIR_WHOOSH_SOUND)) == NULL {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_unique_ptr)));
                ffi::unique_ptr_assign(
                    this.add(SOUND_M_AIR_WHOOSH_SOUND),
                    tmp_3.create(|dst| {
                        ffi::init_unique_ptr_2(dst, ffi::new_ambient_sound(amount));
                    }),
                );
            }
            let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            let spi = spi_storage.create(|dst| {
                ffi::init_sound_play_info(dst);
            });
            ffi::basic_string_assign_3(
                spi.add(SOUND_PLAY_INFO_PATH),
                c_text(c"Data/Sounds/fall_whoosh.wav"),
            );
            *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>() = true;
            let mut handle: u64 = ffi::al_audio_get_next_handle(this.add(SOUND_M_AUDIO));
            ffi::al_audio_play_2(
                this.add(SOUND_M_AUDIO),
                (&raw mut handle).cast::<u8>(),
                spi,
                ffi::unique_ptr_get(this.add(SOUND_M_AIR_WHOOSH_SOUND)),
            );
        } else {
            ffi::ambient_sound_set_volume(
                ffi::unique_ptr_get_2(this.add(SOUND_M_AIR_WHOOSH_SOUND)),
                amount,
            );
            ffi::ambient_sound_set_pitch(
                ffi::unique_ptr_get_2(this.add(SOUND_M_AIR_WHOOSH_SOUND)),
                pitch,
            );
        }
    }
}

// Sound::GetActiveSounds
pub(crate) unsafe extern "C" fn sound_get_active_sounds(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::al_audio_get_active_sounds(output, this.add(SOUND_M_AUDIO));
        output
    }
}

// Sound::IsHandleValid
pub(crate) unsafe extern "C" fn sound_is_handle_valid(this: Ptr, handle: Ptr) -> bool {
    unsafe { ffi::al_audio_is_handle_valid(this.add(SOUND_M_AUDIO), handle) }
}

// Sound::SetPosition
pub(crate) unsafe extern "C" fn sound_set_position(this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        ffi::al_audio_set_position(this.add(SOUND_M_AUDIO), handle, new_pos);
    }
}

// Sound::TranslatePosition
pub(crate) unsafe extern "C" fn sound_translate_position(this: Ptr, handle: Ptr, trans: Ptr) {
    unsafe {
        ffi::al_audio_translate_position(this.add(SOUND_M_AUDIO), handle, trans);
    }
}

// Sound::SetOcclusionPosition
pub(crate) unsafe extern "C" fn sound_set_occlusion_position(this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        ffi::al_audio_set_occlusion_position(this.add(SOUND_M_AUDIO), handle, new_pos);
    }
}

// Sound::SetVelocity
pub(crate) unsafe extern "C" fn sound_set_velocity(this: Ptr, handle: Ptr, new_vel: Ptr) {
    unsafe {
        ffi::al_audio_set_velocity(this.add(SOUND_M_AUDIO), handle, new_vel);
    }
}

// Sound::GetPosition
pub(crate) unsafe extern "C" fn sound_get_position(
    this: Ptr,
    handle: Ptr,
) -> crate::view::Components<3> {
    unsafe { ffi::al_audio_get_position(this.add(SOUND_M_AUDIO), handle) }
}

// Sound::SetPitch
pub(crate) unsafe extern "C" fn sound_set_pitch(this: Ptr, handle: Ptr, pitch: f32) {
    unsafe {
        ffi::al_audio_set_pitch_2(this.add(SOUND_M_AUDIO), handle, pitch);
    }
}

// Sound::SetVolume
pub(crate) unsafe extern "C" fn sound_set_volume(this: Ptr, handle: Ptr, volume: f32) {
    unsafe {
        ffi::al_audio_set_volume(this.add(SOUND_M_AUDIO), handle, volume);
    }
}

// Sound::Stop
pub(crate) unsafe extern "C" fn sound_stop(this: Ptr, handle: Ptr) {
    unsafe {
        ffi::al_audio_stop(this.add(SOUND_M_AUDIO), handle);
    }
}

// Sound::AddMusic
pub(crate) unsafe extern "C" fn sound_add_music(this: Ptr, path: Ptr) {
    unsafe {
        ffi::soundtrack_add_music(this.add(SOUND_M_SOUNDTRACK), path);
    }
}

// Sound::RemoveMusic
pub(crate) unsafe extern "C" fn sound_remove_music(this: Ptr, path: Ptr) {
    unsafe {
        ffi::soundtrack_remove_music(this.add(SOUND_M_SOUNDTRACK), path);
    }
}

// Sound::QueueSegment
pub(crate) unsafe extern "C" fn sound_queue_segment(this: Ptr, string: Ptr) {
    unsafe {
        ffi::soundtrack_queue_segment(this.add(SOUND_M_SOUNDTRACK), string);
    }
}

// Sound::TransitionToSegment
pub(crate) unsafe extern "C" fn sound_transition_to_segment(this: Ptr, string: Ptr) {
    unsafe {
        ffi::soundtrack_transition_into_segment(this.add(SOUND_M_SOUNDTRACK), string);
    }
}

// Sound::SetSegment
pub(crate) unsafe extern "C" fn sound_set_segment(this: Ptr, string: Ptr) {
    unsafe {
        ffi::soundtrack_set_segment(this.add(SOUND_M_SOUNDTRACK), string);
    }
}

// Sound::TransitionToSong
pub(crate) unsafe extern "C" fn sound_transition_to_song(this: Ptr, string: Ptr) {
    unsafe {
        ffi::soundtrack_transition_to_song(this.add(SOUND_M_SOUNDTRACK), string);
    }
}

// Sound::SetSong
pub(crate) unsafe extern "C" fn sound_set_song(this: Ptr, string: Ptr) {
    unsafe {
        ffi::soundtrack_set_song(this.add(SOUND_M_SOUNDTRACK), string);
    }
}

// Sound::SetLayerGain
pub(crate) unsafe extern "C" fn sound_set_layer_gain(this: Ptr, layer: Ptr, v: f32) {
    unsafe {
        ffi::soundtrack_set_layer_gain(this.add(SOUND_M_SOUNDTRACK), layer, v);
    }
}

// Sound::GetSegment
pub(crate) unsafe extern "C" fn sound_get_segment(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_segment(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetLayerGains
pub(crate) unsafe extern "C" fn sound_get_layer_gains(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_layer_gains(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetLayerNames
pub(crate) unsafe extern "C" fn sound_get_layer_names(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_layer_names(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetSongName
pub(crate) unsafe extern "C" fn sound_get_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_song_name(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetSongType
pub(crate) unsafe extern "C" fn sound_get_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_song_type(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetNextSongName
pub(crate) unsafe extern "C" fn sound_get_next_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_next_song_name(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::GetNextSongType
pub(crate) unsafe extern "C" fn sound_get_next_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::soundtrack_get_next_song_type(output, this.add(SOUND_M_SOUNDTRACK));
        output
    }
}

// Sound::SetMusicVolume
pub(crate) unsafe extern "C" fn sound_set_music_volume(this: Ptr, val: f32) {
    unsafe {
        ffi::soundtrack_set_volume(this.add(SOUND_M_SOUNDTRACK), val);
    }
}

// Sound::SetMasterVolume
pub(crate) unsafe extern "C" fn sound_set_master_volume(this: Ptr, val: f32) {
    unsafe {
        ffi::al_audio_set_master_volume(this.add(SOUND_M_AUDIO), val);
    }
}

// Sound::AddAmbientTriangle
pub(crate) unsafe extern "C" fn sound_add_ambient_triangle(this: Ptr, path: Ptr) {
    unsafe {
        let paths_storage = std::pin::pin!(Storage::<6144>::new(None));
        let paths = paths_storage.zeroed();
        {
            let mut i: u32 = 0i32 as u32;
            while i < (3i32 as u32) {
                {
                    let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                    let abs_path = abs_path_storage.zeroed();
                    ffi::format_string_2(
                        array_element::<2048>(paths, i as isize),
                        2048i32,
                        c_text(c"%s_%d.wav"),
                        view::characters(path).first,
                        i.wrapping_add(1i32 as u32),
                    );
                    if ffi::find_file_path(
                        array_element::<2048>(paths, i as isize),
                        abs_path,
                        2048i32,
                        (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                    ) == 1i32.wrapping_neg()
                    {
                        ffi::fatal_error(
                            c_text(c"Error"),
                            c_text(c"Could not find sound: %s"),
                            array_element::<2048>(paths, i as isize),
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::vector_resize(
            this.add(SOUND_AMBIENT_TRIANGLES),
            (view::elements::<104>(this.add(SOUND_AMBIENT_TRIANGLES)).len())
                .wrapping_add(1i32 as u64),
        );
        let ambient_triangle: Ptr = view::elements::<104>(this.add(SOUND_AMBIENT_TRIANGLES)).back();
        ffi::basic_string_assign_2(ambient_triangle.add(AMBIENT_TRIANGLE_PATH), path);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>([1.0f32, 0.0f32, 0.0f32])).store(dst);
            }))
            .store(ambient_triangle.add(AMBIENT_TRIANGLE_REL_DIR));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                (view::Components::<3>([-0.5f32, 0.0f32, 0.866_f32])).store(dst);
            }))
            .store(
                ambient_triangle
                    .add(AMBIENT_TRIANGLE_REL_DIR)
                    .wrapping_add(12),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                (view::Components::<3>([-0.5f32, 0.0f32, -0.866_f32])).store(dst);
            }))
            .store(
                ambient_triangle
                    .add(AMBIENT_TRIANGLE_REL_DIR)
                    .wrapping_add(24),
            );
        }
        let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let spi = spi_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>() = true;
        *spi.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>() = 0.0f32;
        *spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_NO_OCCLUSION as i32)) as u8;
        {
            let mut i_2: u32 = 0i32 as u32;
            while i_2 < (3i32 as u32) {
                {
                    ffi::basic_string_assign_3(
                        spi.add(SOUND_PLAY_INFO_PATH),
                        array_element::<2048>(paths, i_2 as isize),
                    );
                    view::Components::<3>::load(array_element::<12>(
                        ambient_triangle.add(AMBIENT_TRIANGLE_REL_DIR),
                        i_2 as isize,
                    ))
                    .store(spi.add(SOUND_PLAY_INFO_POSITION));
                    view::Components::<3>::load(spi.add(SOUND_PLAY_INFO_POSITION))
                        .store(spi.add(SOUND_PLAY_INFO_OCCLUSION_POSITION));
                    let mut handle: u64 = ffi::sound_create_handle(this);
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
                        ffi::sound_play(
                            this,
                            (&raw mut handle).cast::<u8>(),
                            tmp_4.create(|dst| {
                                ffi::init_sound_play_info_2(dst, spi);
                            }),
                        );
                    }
                    *(array_element::<8>(
                        ambient_triangle.add(AMBIENT_TRIANGLE_HANDLES),
                        i_2 as isize,
                    ))
                    .cast::<u64>() = handle;
                    *(array_element::<4>(
                        ambient_triangle.add(AMBIENT_TRIANGLE_VOL),
                        i_2 as isize,
                    ))
                    .cast::<f32>() = 0.0f32;
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
    }
}

// Sound::GetAmbientTriangles
pub(crate) unsafe extern "C" fn sound_get_ambient_triangles(this: Ptr) -> Ptr {
    unsafe { this.add(SOUND_AMBIENT_TRIANGLES) }
}

// Sound::ClearTransient
pub(crate) unsafe extern "C" fn sound_clear_transient(this: Ptr) {
    unsafe {
        ffi::al_audio_stop_all_transient(this.add(SOUND_M_AUDIO));
        ffi::vector_clear(this.add(SOUND_AMBIENT_TRIANGLES));
    }
}

// Sound::Clear
pub(crate) unsafe extern "C" fn sound_clear(this: Ptr) {
    unsafe {
        ffi::al_audio_stop_all(this.add(SOUND_M_AUDIO));
        ffi::vector_clear(this.add(SOUND_AMBIENT_TRIANGLES));
    }
}

// Sound::LoadSoundFile
pub(crate) unsafe extern "C" fn sound_load_sound_file(this: Ptr, path: Ptr) {
    unsafe {
        let filter_info_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_filter_info)));
        let filter_info = filter_info_storage.create(|dst| {
            ffi::init_filter_info(dst);
        });
        ffi::al_audio_load(this.add(SOUND_M_AUDIO), path, filter_info);
    }
}

// Sound::GetUsedDevice
pub(crate) unsafe extern "C" fn sound_get_used_device(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::al_audio_get_used_device(output, this.add(SOUND_M_AUDIO));
        output
    }
}

// Sound::GetAvailableDevices
pub(crate) unsafe extern "C" fn sound_get_available_devices(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::al_audio_get_available_devices(output, this.add(SOUND_M_AUDIO));
        output
    }
}

// Sound::EnableLayeredSoundtrackLimiter
pub(crate) unsafe extern "C" fn sound_enable_layered_soundtrack_limiter(_this: Ptr, val: bool) {
    unsafe {
        *ffi::global_g_sound_enable_layered_soundtrack_limiter().cast::<bool>() = val;
    }
}

pub(crate) unsafe extern "C" fn air_whoosh_at_normal_pitch(this: Ptr, amount: f32) {
    unsafe { sound_set_air_whoosh(this, amount, 1.0) }
}

// Both the audio worker and the command-line tools own Sound instances.
// The latter use placement storage and must not free the caller's memory.
pub(crate) unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        super::threaded_sound_wrapper::bridge::TRIANGLES.free(p.add(SOUND_AMBIENT_TRIANGLES));
        crate::view::allocations::ambient::destroy(p.add(SOUND_M_AIR_WHOOSH_SOUND));
        super::soundtrack::player::complete(p.add(SOUND_M_SOUNDTRACK));
        super::al_audio::release(p.add(SOUND_M_AUDIO));
    }
}
pub(crate) unsafe fn delete(p: Ptr) {
    if !p.is_null() {
        unsafe {
            release(p);
            crate::view::allocations::delete_scalar::<66368>(p);
        }
    }
}
