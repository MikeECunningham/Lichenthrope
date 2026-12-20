//! Sound/al_audio from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: al_audio.cpp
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
#[path = "bindings/al_audio.rs"]
mod ffi;
pub(crate) mod emitter;
pub(crate) mod filter;
pub(crate) mod link;
pub(crate) mod pass;
use super::mixer;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const STATIC_EMITTER_M_LOOPING: usize = 64;
const STATIC_EMITTER_M_VOLUME: usize = 92;
const STATIC_EMITTER_M_PITCH_MUL: usize = 96;
const STATIC_EMITTER_M_VOLUME_MULT: usize = 100;
const STATIC_EMITTER_M_MAX_DISTANCE: usize = 104;
const STATIC_EMITTER_M_PRIORITY: usize = 120;
const AUDIO_EMITTER_FLAGS: usize = 12;
const STATIC_EMITTER_M_POSITION: usize = 68;
const STATIC_EMITTER_M_OCCLUSION_POSITION: usize = 108;
const STATIC_EMITTER_M_VELOCITY: usize = 80;
const AUDIO_EMITTER_M_AUDIO: usize = 56;
const AL_AUDIO_M_DEVICE: usize = 0;
const AL_AUDIO_M_CONTEXT: usize = 8;
const AL_AUDIO_PRIORITY_LEVELS: usize = 16;
const AL_AUDIO_M_SOURCES: usize = 24;
const AL_AUDIO_M_BUFFERS: usize = 104;
const AL_AUDIO_AVAILABLE_DEVICE_LIST: usize = 152;
const AL_AUDIO_USED_DEVICE: usize = 176;
const AL_AUDIO_PREFERRED_DEVICE: usize = 208;
const AL_AUDIO_M_HANDLE_CTR: usize = 240;
const AL_AUDIO_M_HANDLES: usize = 248;
const AL_AUDIO_M_STREAMERS: usize = 296;
const AL_AUDIO_M_REFERENCE_DISTANCE: usize = 344;
const AL_AUDIO_M_GAIN: usize = 348;
const AL_AUDIO_M_PITCH: usize = 352;
const AL_AUDIO_LISTENER_POS: usize = 356;
const PAIR_SECOND: usize = 8;
const AUDIO_EMITTER_HANDLE: usize = 16;
const FILTER_INFO_PATH: usize = 0;
const AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE: usize = 4;
const AUDIO_BUFFER_DATA_CHANNELS: usize = 0;
const AUDIO_BUFFER_DATA_NUM_BYTES: usize = 16;
const AUDIO_BUFFER_DATA_DATA: usize = 8;
const FILTER_INFO_TYPE: usize = 36;
const PAIR_SECOND_2: usize = 8;
const SOUND_PLAY_INFO_LOOPING: usize = 44;
const SOUND_PLAY_INFO_FLAGS: usize = 45;
const SOUND_PLAY_INFO_POSITION: usize = 0;
const SOUND_PLAY_INFO_MAX_DISTANCE: usize = 40;
const SOUND_PLAY_INFO_PATH: usize = 48;
const SOUND_PLAY_INFO_FILTER_INFO: usize = 88;
const SOUND_PLAY_INFO_PRIORITY: usize = 46;
const SOUND_PLAY_INFO_VOLUME: usize = 28;
const SOUND_PLAY_INFO_PITCH: usize = 24;
const AUDIO_EMITTER_DISPLAY_NAME: usize = 24;
const SOUND_PLAY_INFO_OCCLUSION_POSITION: usize = 12;
const SOUND_PLAY_INFO_VOLUME_MULT: usize = 32;
const SOUND_PLAY_INFO_MAX_GAIN: usize = 36;
const PAIR_SECOND_3: usize = 64;
const STREAMER_LINK_M_STREAMER: usize = 192;
const STREAMER_LINK_M_BUFFERS: usize = 168;
const BASIC_LINK_M_SOURCE: usize = 8;
const STATIC_LINK_M_EMITTER: usize = 184;
const STATIC_LINK_PLAY_ON_TICK: usize = 192;
const SOUND_PLAY_INFO_PLAY_PAST_TICK: usize = 128;
const STATIC_LINK_PLAYED: usize = 196;
const BASIC_LINK_SPI: usize = 24;
const STATIC_LINK_M_BUFFER: usize = 168;
const SIMPLE_FIR_FILTER_FILTER: usize = 8;
const K_RELATIVE: u32 = 2u32;
const ERROR: u32 = 16u32;
const K_ANY_PATH: u32 = 31u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const SIMPLE_FILTER: u32 = 0u32;
const CONVOLUTION_FILTER: u32 = 1u32;

// StaticEmitter::StaticEmitter
pub(crate) unsafe extern "C" fn initialize_static_emitter_static_emitter(
    this: Ptr,
    loop_value: bool,
    position: Ptr,
    volume: f32,
    pitch_mul: f32,
    flags: u8,
    max_distance: f32,
    priority: u8,
) {
    unsafe {
        *this.add(STATIC_EMITTER_M_LOOPING).cast::<bool>() = loop_value;
        let origin = view::Components::<3>::load(position);
        origin.store(this.add(STATIC_EMITTER_M_POSITION));
        view::Components::<3>::splat(0.).store(this.add(STATIC_EMITTER_M_VELOCITY));
        origin.store(this.add(STATIC_EMITTER_M_OCCLUSION_POSITION));
        *this.add(STATIC_EMITTER_M_VOLUME).cast::<f32>() = volume;
        *this.add(STATIC_EMITTER_M_PITCH_MUL).cast::<f32>() = pitch_mul;
        *this.add(STATIC_EMITTER_M_VOLUME_MULT).cast::<f32>() = 1.0f64 as f32;
        *this.add(STATIC_EMITTER_M_MAX_DISTANCE).cast::<f32>() = max_distance;
        *this.add(STATIC_EMITTER_M_PRIORITY).cast::<u8>() = priority;
        *this.add(AUDIO_EMITTER_FLAGS).cast::<u8>() = flags;
    }
}

// StaticEmitter::KeepPlaying
pub(crate) unsafe extern "C" fn static_emitter_keep_playing(this: Ptr) -> bool {
    unsafe { !*this.add(STATIC_EMITTER_M_LOOPING).cast::<bool>() }
}

// StaticEmitter::GetPosition
pub(crate) unsafe extern "C" fn static_emitter_get_position(this: Ptr, p: Ptr) -> bool {
    unsafe {
        view::Components::<3>::load(this.add(STATIC_EMITTER_M_POSITION)).store(p);
        ((*this.add(AUDIO_EMITTER_FLAGS).cast::<u8>() as i32) & (K_RELATIVE as i32)) != 0i32
    }
}

// StaticEmitter::GetMaxDistance
pub(crate) unsafe extern "C" fn static_emitter_get_max_distance(this: Ptr) -> f32 {
    unsafe { *this.add(STATIC_EMITTER_M_MAX_DISTANCE).cast::<f32>() }
}

// StaticEmitter::GetDirection
pub(crate) unsafe extern "C" fn static_emitter_get_direction(_this: Ptr, p: Ptr) {
    unsafe {
        *p.wrapping_add(0).cast::<f32>() = 0.0f32;
        *p.wrapping_add(4).cast::<f32>() = 0.0f32;
        *p.wrapping_add(8).cast::<f32>() = 0.0f32;
    }
}

// StaticEmitter::GetVelocity
pub(crate) unsafe extern "C" fn static_emitter_get_velocity(this: Ptr) -> Ptr {
    unsafe { this.add(STATIC_EMITTER_M_VELOCITY) }
}

// StaticEmitter::GetVolume
pub(crate) unsafe extern "C" fn static_emitter_get_volume(this: Ptr) -> f32 {
    unsafe {
        *this.add(STATIC_EMITTER_M_VOLUME).cast::<f32>()
            * *this.add(STATIC_EMITTER_M_VOLUME_MULT).cast::<f32>()
    }
}

// StaticEmitter::GetPitchMultiplier
pub(crate) unsafe extern "C" fn static_emitter_get_pitch_multiplier(this: Ptr) -> f32 {
    unsafe { *this.add(STATIC_EMITTER_M_PITCH_MUL).cast::<f32>() }
}

// StaticEmitter::SetPitchMultiplier
pub(crate) unsafe extern "C" fn static_emitter_set_pitch_multiplier(this: Ptr, mul: f32) {
    unsafe {
        *this.add(STATIC_EMITTER_M_PITCH_MUL).cast::<f32>() = mul;
    }
}

// StaticEmitter::SetVolume
pub(crate) unsafe extern "C" fn static_emitter_set_volume(this: Ptr, mut mul: f32) {
    unsafe {
        if mul > 1.0f32 {
            mul = 1.0f32;
        }
        if mul < 0.0f32 {
            mul = 0.0f32;
        }
        *this.add(STATIC_EMITTER_M_VOLUME).cast::<f32>() = mul;
    }
}

// StaticEmitter::SetVolumeMult
pub(crate) unsafe extern "C" fn static_emitter_set_volume_mult(this: Ptr, mul: f32) {
    unsafe {
        *this.add(STATIC_EMITTER_M_VOLUME_MULT).cast::<f32>() = mul;
    }
}

// StaticEmitter::SetPosition
pub(crate) unsafe extern "C" fn static_emitter_set_position(this: Ptr, pos: Ptr) {
    unsafe {
        view::Components::<3>::load(pos).store(this.add(STATIC_EMITTER_M_POSITION));
    }
}

// StaticEmitter::SetOcclusionPosition
pub(crate) unsafe extern "C" fn static_emitter_set_occlusion_position(this: Ptr, pos: Ptr) {
    unsafe {
        view::Components::<3>::load(pos).store(this.add(STATIC_EMITTER_M_OCCLUSION_POSITION));
    }
}

// StaticEmitter::SetVelocity
pub(crate) unsafe extern "C" fn static_emitter_set_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        view::Components::<3>::load(vel).store(this.add(STATIC_EMITTER_M_VELOCITY));
    }
}

// StaticEmitter::Unsubscribe
pub(crate) unsafe extern "C" fn static_emitter_unsubscribe(this: Ptr) {
    unsafe {
        // should call the audioEmitter destructor, all should be cleaned.
        ffi::delete_static_emitter(this);
    }
}

// StaticEmitter::GetPriority
pub(crate) unsafe extern "C" fn static_emitter_get_priority(this: Ptr) -> u8 {
    unsafe { *this.add(STATIC_EMITTER_M_PRIORITY).cast::<u8>() }
}

// AudioEmitter::link
pub(crate) unsafe extern "C" fn audio_emitter_link(this: Ptr, a: Ptr) {
    unsafe {
        *this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>() = a;
    }
}

// AudioEmitter::Unsubscribe
pub(crate) unsafe extern "C" fn audio_emitter_unsubscribe(this: Ptr) {
    unsafe {
        if !(*this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>()).is_null() {
            ffi::al_audio_unsubscribe(*this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>(), this);
            *this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>() = NULL;
        }
    }
}

// AudioEmitter::~AudioEmitter
pub(crate) unsafe extern "C" fn destroy_audio_emitter_audio_emitter(this: Ptr) {
    unsafe {
        if !(*this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>()).is_null() {
            ffi::al_audio_unsubscribe(*this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>(), this);
            *this.add(AUDIO_EMITTER_M_AUDIO).cast::<Ptr>() = NULL;
        }
    }
}

// alAudio::alAudio
pub(crate) unsafe extern "C" fn initialize_al_audio_al_audio(
    this: Ptr,
    preferred_device: Ptr,
    volume: f32,
    reference_distance: f32,
) {
    unsafe {
        *this.add(AL_AUDIO_M_DEVICE).cast::<Ptr>() = NULL;
        *this.add(AL_AUDIO_M_CONTEXT).cast::<Ptr>() = NULL;
        *this.add(AL_AUDIO_PRIORITY_LEVELS).cast::<u8>() = 0i32 as u8;
        ffi::init_deque(this.add(AL_AUDIO_M_SOURCES));
        ffi::init_map(this.add(AL_AUDIO_M_BUFFERS));
        ffi::init_vector(this.add(AL_AUDIO_AVAILABLE_DEVICE_LIST));
        ffi::init_basic_string(this.add(AL_AUDIO_USED_DEVICE));
        ffi::init_basic_string(this.add(AL_AUDIO_PREFERRED_DEVICE));
        *this.add(AL_AUDIO_M_HANDLE_CTR).cast::<u64>() = 0i32 as u64;
        ffi::init_map_2(this.add(AL_AUDIO_M_HANDLES));
        ffi::init_map_3(this.add(AL_AUDIO_M_STREAMERS));
        *this.add(AL_AUDIO_M_REFERENCE_DISTANCE).cast::<f32>() = reference_distance;
        *this.add(AL_AUDIO_M_GAIN).cast::<f32>() = volume;
        *this.add(AL_AUDIO_M_PITCH).cast::<f32>() = 1.0f32;
        (view::Components::<3>::splat(0.0)).store(this.add(AL_AUDIO_LISTENER_POS));
        let pref = if preferred_device.is_null() {
            ""
        } else {
            std::ffi::CStr::from_ptr(preferred_device.cast())
                .to_str()
                .unwrap_or_default()
        };
        let (devices, used) = mixer::start(pref);
        for (offset, name) in [
            (AL_AUDIO_PREFERRED_DEVICE, pref),
            (AL_AUDIO_USED_DEVICE, &used),
        ] {
            crate::text::assign_n(
                this.add(offset),
                name.as_ptr().cast_mut(),
                name.len() as u64,
            );
        }
        view::vector::collect::<32, _>(
            this.add(AL_AUDIO_AVAILABLE_DEVICE_LIST),
            &devices,
            |dst, name| crate::text::from_bytes(dst, name.as_ptr().cast_mut(), name.len() as u64),
        );
        al_audio_reset_listener(this);
        for _ in 0..32 {
            let storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
            let voice = storage.create(|dst| {
                ffi::init_reference_counter(dst);
            });
            ffi::al_audio_source_allocate(ffi::reference_counter_get(voice));
            ffi::deque_push_back(this.add(AL_AUDIO_M_SOURCES), voice);
        }
    }
}

// alAudio::Dispose
pub(crate) unsafe extern "C" fn al_audio_dispose(this: Ptr) {
    unsafe {
        ffi::deque_clear(this.add(AL_AUDIO_M_SOURCES));
        ffi::map_clear(this.add(AL_AUDIO_M_BUFFERS));
        // unsubscribe to all the audioEmitters,
        // this will also allow the staticEmitters that are still running to be deleted
        let ssi_storage = std::pin::pin!(Storage::<8>::new(None));
        let ssi = ssi_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    ssi,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    ssi,
                    tmp_2.create(|dst| {
                        ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                    }),
                )
            } {
                {
                    if !(ffi::basic_link_get_discard(
                        *ffi::rb_tree_iterator_get(ssi)
                            .add(PAIR_SECOND)
                            .cast::<Ptr>(),
                    )) {
                        ffi::audio_emitter_unsubscribe(ffi::basic_link_get_audio_emitter(
                            *ffi::rb_tree_iterator_get(ssi)
                                .add(PAIR_SECOND)
                                .cast::<Ptr>(),
                        ));
                    }
                }
                ffi::rb_tree_iterator_next(ssi);
            }
        }
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    ssi,
                    tmp_3.create(|dst| {
                        ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
                    }),
                );
            }
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    ssi,
                    tmp_4.create(|dst| {
                        ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                    }),
                )
            } {
                {
                    ffi::delete_al_audio_basic_link(
                        *ffi::rb_tree_iterator_get(ssi)
                            .add(PAIR_SECOND)
                            .cast::<Ptr>(),
                    );
                }
                ffi::rb_tree_iterator_next(ssi);
            }
        }
        mixer::shutdown();
    }
}

// alAudio::reset_listener
pub(crate) unsafe extern "C" fn al_audio_reset_listener(this: Ptr) {
    unsafe {
        this.add(AL_AUDIO_LISTENER_POS)
            .cast::<[f32; 3]>()
            .write([0.; 3]);
    }
    mixer::reset_listener()
}

// alAudio::set_listener_position
pub(crate) unsafe extern "C" fn al_audio_set_listener_position(this: Ptr, position: Ptr) {
    unsafe {
        view::Components::<3>::load(position).store(this.add(AL_AUDIO_LISTENER_POS));
        mixer::set_position(position.cast::<[f32; 3]>().read());
    }
}

// alAudio::set_listener_orientation
pub(crate) unsafe extern "C" fn al_audio_set_listener_orientation(
    _this: Ptr,
    facing: Ptr,
    up: Ptr,
) {
    unsafe {
        mixer::orientation(
            facing.cast::<[f32; 3]>().read(),
            up.cast::<[f32; 3]>().read(),
        );
    }
}

// alAudio::set_listener_velocity
pub(crate) unsafe extern "C" fn al_audio_set_listener_velocity(_this: Ptr, velocity: Ptr) {
    unsafe {
        mixer::set_velocity(velocity.cast::<[f32; 3]>().read());
    }
}

// alAudio::update
pub(crate) unsafe extern "C" fn al_audio_update(this: Ptr, timestep: f32) {
    unsafe {
        mixer::advance_silent(timestep);
        ffi::al_audio_update_subscribers(this, timestep);
    }
}

// alAudio::subscribe
pub(crate) unsafe extern "C" fn al_audio_subscribe(this: Ptr, streamer: Ptr) {
    unsafe {
        let source_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
        let source = source_storage.create(|dst| {
            ffi::init_reference_counter(dst);
        });
        if ffi::deque_empty(this.add(AL_AUDIO_M_SOURCES)) {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                ffi::reference_counter_assign(
                    source,
                    tmp.create(|dst| {
                        ffi::al_audio_find_free_source(dst, this);
                    }),
                );
            }
        } else {
            ffi::reference_counter_assign(source, ffi::deque_front(this.add(AL_AUDIO_M_SOURCES)));
            ffi::deque_pop_front(this.add(AL_AUDIO_M_SOURCES));
        }
        if ffi::al_audio_source_is_valid(ffi::reference_counter_get(source)) {
            ffi::audio_emitter_link(streamer, this);
            // set current values in source
            ffi::al_audio_source_sourcef(
                ffi::reference_counter_get(source),
                4128i32,
                *this.add(AL_AUDIO_M_REFERENCE_DISTANCE).cast::<f32>(),
            );
            ffi::al_audio_source_sourcef(
                ffi::reference_counter_get(source),
                4106i32,
                *this.add(AL_AUDIO_M_GAIN).cast::<f32>() * ffi::audio_emitter_get_volume(streamer),
            );
            ffi::al_audio_source_sourcef(
                ffi::reference_counter_get(source),
                4099i32,
                *this.add(AL_AUDIO_M_PITCH).cast::<f32>()
                    * ffi::audio_emitter_get_pitch_multiplier(streamer),
            );
            ffi::al_audio_source_sourcef(ffi::reference_counter_get(source), 4109i32, 0.0f32);
            ffi::al_audio_source_sourcef(ffi::reference_counter_get(source), 4110i32, 1.0f32);
            let mut link: Ptr = {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                ffi::new_streamer_link(
                    tmp_2.create(|dst| {
                        ffi::init_reference_counter_2(dst, source);
                    }),
                    streamer,
                )
            };
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                tmp_5.create(|dst| {
                    ffi::map_insert(
                        dst,
                        this.add(AL_AUDIO_M_STREAMERS),
                        tmp_4.create(|dst| {
                            ffi::init_pair(dst, tmp_3.put(streamer), (&raw mut link).cast::<u8>());
                        }),
                    );
                });
            }
        }
    }
}

// alAudio::unsubscribe
pub(crate) unsafe extern "C" fn al_audio_unsubscribe(this: Ptr, streamer: Ptr) {
    unsafe {
        let handle: Ptr = streamer.add(AUDIO_EMITTER_HANDLE);
        ffi::map_erase(this.add(AL_AUDIO_M_HANDLES), handle);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            it_storage.create(|dst| {
                ffi::map_find(dst, this.add(AL_AUDIO_M_STREAMERS), tmp.put(streamer));
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            ffi::basic_link_signal_discard(
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
            );
        }
    }
}

// alAudio::update_subscribers
pub(crate) unsafe extern "C" fn al_audio_update_subscribers(this: Ptr, timestep: f32) {
    unsafe {
        let current_tick: u32 = ffi::sdl_ts_get_ticks();
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            'body_1: {
                if ffi::basic_link_get_discard(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                ) {
                    ffi::rb_tree_iterator_next(it);
                    break 'body_1;
                }
                // set current values in source
                {
                    let tmp_2 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_sourcef(
                        ffi::reference_counter_get(tmp_2.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        })),
                        4128i32,
                        *this.add(AL_AUDIO_M_REFERENCE_DISTANCE).cast::<f32>(),
                    );
                }
                {
                    let tmp_3 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_sourcef(
                        ffi::reference_counter_get(tmp_3.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        })),
                        4106i32,
                        *this.add(AL_AUDIO_M_GAIN).cast::<f32>()
                            * ffi::audio_emitter_get_volume(ffi::basic_link_get_audio_emitter(
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            )),
                    );
                }
                {
                    let tmp_4 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_sourcef(
                        ffi::reference_counter_get(tmp_4.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        })),
                        4099i32,
                        *this.add(AL_AUDIO_M_PITCH).cast::<f32>()
                            * ffi::audio_emitter_get_pitch_multiplier(
                                ffi::basic_link_get_audio_emitter(
                                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                                ),
                            ),
                    );
                }
                let vel: Ptr = ffi::audio_emitter_get_velocity(ffi::basic_link_get_audio_emitter(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                ));
                {
                    let tmp_5 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_source3f(
                        ffi::reference_counter_get(tmp_5.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        })),
                        4102i32,
                        *(vel.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(vel.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(vel.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    );
                }
                ffi::basic_link_update(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                    timestep,
                    current_tick,
                );
                ffi::rb_tree_iterator_next(it);
            }
        }
        // sweep and remove discarded members
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            ffi::rb_tree_iterator_assign(
                it,
                tmp_6.create(|dst| {
                    ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            );
        }
        while {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp_7.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            if ffi::basic_link_get_discard(
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
            ) {
                {
                    let tmp_8 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_stop(ffi::reference_counter_get(tmp_8.create(|dst| {
                        ffi::basic_link_get_source(
                            dst,
                            *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                        );
                    })));
                }
                {
                    let tmp_9 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::deque_push_front(
                        this.add(AL_AUDIO_M_SOURCES),
                        tmp_9.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        }),
                    );
                }
                ffi::delete_al_audio_basic_link(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                );
                {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_11.create(|dst| {
                        ffi::map_erase_2(
                            dst,
                            this.add(AL_AUDIO_M_STREAMERS),
                            tmp_10.create(|dst| {
                                ffi::rb_tree_iterator_next_2(dst, it, 0i32);
                            }),
                        );
                    });
                }
            } else {
                ffi::rb_tree_iterator_next(it);
            }
        }
    }
}

// alAudio::load
pub(crate) unsafe extern "C" fn al_audio_load(this: Ptr, rel_path: Ptr, filter_info: Ptr) -> bool {
    unsafe {
        // prexisting file found, don't reload
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(AL_AUDIO_M_BUFFERS));
                }),
                tmp_3.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        this.add(AL_AUDIO_M_BUFFERS),
                        tmp_2.create(|dst| {
                            ffi::init_pair_2(dst, rel_path, filter_info.add(FILTER_INFO_PATH));
                        }),
                    );
                }),
            )
        } {
            return true;
        }
        if ((*(view::characters(rel_path)
            .get(view::characters(rel_path).len().wrapping_sub(1i32 as u64)))
        .cast::<i8>() as i32)
            == (103i8 as i32))
            || ((*(view::characters(rel_path)
                .get(view::characters(rel_path).len().wrapping_sub(1i32 as u64)))
            .cast::<i8>() as i32)
                == (71i8 as i32))
        {
            ffi::al_audio_load_ogg(this, rel_path, filter_info)
        } else {
            ffi::al_audio_load_wav(this, rel_path, filter_info)
        }
    }
}

// alAudio::load_ogg
pub(crate) unsafe extern "C" fn al_audio_load_ogg(
    this: Ptr,
    rel_path: Ptr,
    filter_info: Ptr,
) -> bool {
    unsafe {
        let mut retval: bool = true;
        let abs_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let abs_path = abs_path_storage.create(|dst| {
            ffi::find_file_path(dst, view::characters(rel_path).first, K_ANY_PATH as i32);
        });
        use lichenthrope_storage::OsStrExt;
        use std::{ffi::OsStr, path::Path};
        let path = Path::new(OsStr::from_bytes(
            (*abs_path.cast::<crate::internal::path::AssetPath>()).resolved(),
        ));
        let Ok((rate, mut pcm)) = super::loader::vorbis::Stream::mono(path) else {
            return false;
        };
        {
            let buffer_storage =
                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
            let buffer = buffer_storage.create(|dst| {
                ffi::init_reference_counter_3(dst);
            });
            ffi::al_audio_buffer_allocate(ffi::reference_counter_get_2(buffer));
            // Copy ogg data into AL Buffer
            ffi::al_audio_buffer_buffer_data(
                ffi::reference_counter_get_2(buffer),
                4353,
                pcm.as_mut_ptr(),
                pcm.len() as i32,
                rate as i32,
            );
            if 0i32 == mixer::error() {
                {
                    let tmp_3 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                    let tmp_4 = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_pair_2)));
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_5.create(|dst| {
                        ffi::map_insert_2(
                            dst,
                            this.add(AL_AUDIO_M_BUFFERS),
                            tmp_4.create(|dst| {
                                ffi::init_pair_3(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::init_pair_2(
                                            dst,
                                            rel_path,
                                            filter_info.add(FILTER_INFO_PATH),
                                        );
                                    }),
                                    buffer,
                                );
                            }),
                        );
                    });
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 503)
                        .bytes(b"Failed to buffer data")
                        .newline();
                }
                retval = false;
            }
        }
        retval
    }
}

// ParseWAV
pub(crate) unsafe extern "C" fn parse_wav(
    file_data: Ptr,
    format: Ptr,
    data: Ptr,
    size: Ptr,
    freq: Ptr,
) -> bool {
    unsafe {
        let mut data_index: Ptr = file_data;
        let xbuffer_storage = std::pin::pin!(Storage::<5>::new(None));
        let xbuffer = xbuffer_storage.zeroed();
        *xbuffer.wrapping_add(4).cast::<i8>() = 0i8;
        ffi::memcpy(xbuffer, data_index, 4i32 as u64);
        data_index = data_index.wrapping_offset(4i32 as isize);
        if ffi::strcmp(xbuffer, c_text(c"RIFF")) != 0i32 {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 546)
                    .bytes(b"WAV file has invalid header")
                    .newline();
            }
            return false;
        }
        data_index = data_index.wrapping_offset(4i32 as isize);
        ffi::memcpy(xbuffer, data_index, 4i32 as u64);
        data_index = data_index.wrapping_offset(4i32 as isize);
        if ffi::strcmp(xbuffer, c_text(c"WAVE")) != 0i32 {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 553)
                    .bytes(b"WAV file has invalid header")
                    .newline();
            }
            return false;
        }
        let mut found_format_chunk: bool = false;
        loop {
            {
                ffi::memcpy(xbuffer, data_index, 4i32 as u64);
                data_index = data_index.wrapping_offset(4i32 as isize);
                if ffi::strcmp(xbuffer, c_text(c"fmt ")) == 0i32 {
                    found_format_chunk = true;
                } else {
                    let chunk_size: i32 = *data_index.cast::<i32>();
                    data_index = data_index.wrapping_offset(4i32.wrapping_add(chunk_size) as isize);
                }
            }
            if !(!found_format_chunk) {
                break;
            }
        }
        data_index = data_index.wrapping_offset(4i32 as isize);
        let audio_format: i16 = *data_index.cast::<i16>();
        data_index = data_index.wrapping_offset(2i32 as isize);
        let channels: i16 = *data_index.cast::<i16>();
        data_index = data_index.wrapping_offset(2i32 as isize);
        let sample_rate: i32 = *data_index.cast::<i32>();
        data_index = data_index.wrapping_offset(4i32 as isize);
        data_index = data_index.wrapping_offset(6i32 as isize);
        let bits_per_sample: i16 = *data_index.cast::<i16>();
        data_index = data_index.wrapping_offset(2i32 as isize);
        if (audio_format as i32) != 1i32 {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 584)
                    .bytes(b"WAV file has unsupported non-PCM format")
                    .newline();
            }
            return false;
        }
        let mut found_data_chunk: bool = false;
        loop {
            {
                ffi::memcpy(xbuffer, data_index, 4i32 as u64);
                data_index = data_index.wrapping_offset(4i32 as isize);
                if ffi::strcmp(xbuffer, c_text(c"data")) == 0i32 {
                    found_data_chunk = true;
                } else {
                    let chunk_size_2: i32 = *data_index.cast::<i32>();
                    data_index =
                        data_index.wrapping_offset(4i32.wrapping_add(chunk_size_2) as isize);
                }
            }
            if !(!found_data_chunk) {
                break;
            }
        }
        let data_chunk_size: i32 = *data_index.cast::<i32>();
        data_index = data_index.wrapping_offset(4i32 as isize);
        if ((channels as i32) == 1i32) && ((bits_per_sample as i32) == 8i32) {
            *format.cast::<i32>() = 4352i32;
        } else {
            if ((channels as i32) == 2i32) && ((bits_per_sample as i32) == 8i32) {
                *format.cast::<i32>() = 4354i32;
            } else {
                if ((channels as i32) == 1i32) && ((bits_per_sample as i32) == 16i32) {
                    *format.cast::<i32>() = 4353i32;
                } else {
                    if ((channels as i32) == 2i32) && ((bits_per_sample as i32) == 16i32) {
                        *format.cast::<i32>() = 4355i32;
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 612)
                                .bytes(b"WAV file has unknown format")
                                .newline();
                        }
                        return false;
                    }
                }
            }
        }
        *freq.cast::<i32>() = sample_rate;
        *data.cast::<Ptr>() = ffi::og_malloc(data_chunk_size as u64, 0i32 as u8);
        *size.cast::<i32>() = data_chunk_size;
        ffi::memcpy(*data.cast::<Ptr>(), data_index, data_chunk_size as u64);
        true
    }
}

// GenerateEmptyData
pub(crate) unsafe extern "C" fn generate_empty_data(
    format: Ptr,
    data: Ptr,
    size: Ptr,
    freq: Ptr,
) -> bool {
    unsafe {
        *freq.cast::<i32>() = 44100i32;
        *format.cast::<i32>() = 4352i32;
        *size.cast::<i32>() = (*freq.cast::<i32>()).wrapping_mul(5i32);
        *data.cast::<Ptr>() = ffi::og_malloc(*size.cast::<i32>() as u64, 0i32 as u8);
        ffi::memset(*data.cast::<Ptr>(), 0i32, *size.cast::<i32>() as u64);
        true
    }
}

// LoadWAVFromFile
pub(crate) unsafe extern "C" fn load_wav_from_file(
    file_path: Ptr,
    format: Ptr,
    data: Ptr,
    size: Ptr,
    freq: Ptr,
) -> bool {
    unsafe {
        let file: Ptr = ffi::my_fopen(file_path, c_text(c"rb"));
        if file.is_null() {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 636)
                    .bytes(b"Could not open WAV file (fopen): ")
                    .c_string(file_path)
                    .bytes(b" ")
                    .optional_string(ffi::strerror(*ffi::errno_location().cast::<i32>()))
                    .newline();
            }
            return false;
        }
        ffi::fseek(file, 0i32 as i64, 2i32);
        let file_size: i32 = ffi::ftell(file) as i32;
        ffi::rewind(file);
        let mem: Ptr = ffi::og_malloc(file_size as u64, 0i32 as u8);
        if mem.is_null() {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 646)
                    .bytes(b"Could not allocate memory for file: ")
                    .c_string(file_path)
                    .newline();
            }
            ffi::fclose(file);
            return false;
        }
        ffi::fread(mem, 1i32 as u64, file_size as u64, file);
        ffi::fclose(file);
        let ret: bool = ffi::parse_wav(mem, format, data, size, freq);
        ffi::og_free(mem);
        ret
    }
}

// alAudio::load_wav
pub(crate) unsafe extern "C" fn al_audio_load_wav(
    this: Ptr,
    rel_path: Ptr,
    filter_info: Ptr,
) -> bool {
    unsafe {
        let mut retval: bool = true;
        let mut error: i32 = 0i32;
        let mut size: i32 = 0i32;
        let mut freq: i32 = 0i32;
        let mut format: i32 = 0i32;
        let mut data: Ptr = NULL;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path_2(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_MOD_PATHS as i32) | (K_DATA_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 669)
                    .bytes(b"Could not find sound file: ")
                    .c_string(view::characters(rel_path).first)
                    .bytes(b". Generating empty placeholder.")
                    .newline();
            }
            ffi::generate_empty_data(
                (&raw mut format).cast::<u8>(),
                (&raw mut data).cast::<u8>(),
                (&raw mut size).cast::<u8>(),
                (&raw mut freq).cast::<u8>(),
            );
        } else {
            if (ffi::load_wav_from_file(
                abs_path,
                (&raw mut format).cast::<u8>(),
                (&raw mut data).cast::<u8>(),
                (&raw mut size).cast::<u8>(),
                (&raw mut freq).cast::<u8>(),
            ) as i32)
                == (false as i32)
            {
                {
                    crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 673)
                        .bytes(b"Failed loading data, generating empty placeholder for ")
                        .c_string(view::characters(rel_path).first)
                        .newline();
                }
                ffi::generate_empty_data(
                    (&raw mut format).cast::<u8>(),
                    (&raw mut data).cast::<u8>(),
                    (&raw mut size).cast::<u8>(),
                    (&raw mut freq).cast::<u8>(),
                );
            }
        }
        if data == NULL {
            retval = false;
        } else {
            let buffer_storage =
                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
            let buffer = buffer_storage.create(|dst| {
                ffi::init_reference_counter_3(dst);
            });
            ffi::al_audio_buffer_allocate(ffi::reference_counter_get_2(buffer));
            let abd_storage = std::pin::pin!(Storage::<24>::new(None));
            let abd = abd_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            *abd.add(AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE)
                .cast::<u32>() = 1i32 as u32;
            if (format == 4353i32) || (format == 4355i32) {
                *abd.add(AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE)
                    .cast::<u32>() = 2i32 as u32;
            }
            *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>() = 1i32 as u32;
            if (format == 4354i32) || (format == 4355i32) {
                *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>() = 2i32 as u32;
            }
            *abd.add(AUDIO_BUFFER_DATA_NUM_BYTES).cast::<u32>() = size as u32;
            *abd.add(AUDIO_BUFFER_DATA_DATA).cast::<Ptr>() = data;
            if !(view::characters(filter_info.add(FILTER_INFO_PATH)).is_empty()) {
                if (*filter_info.add(FILTER_INFO_TYPE).cast::<u32>() as i32)
                    == (SIMPLE_FILTER as i32)
                {
                    let filter_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_simple_fir_filter)));
                    let filter = filter_storage.create(|dst| {
                        ffi::init_simple_fir_filter(dst);
                    });
                    if ffi::simple_fir_filter_load(filter, filter_info.add(FILTER_INFO_PATH)) {
                        ffi::simple_fir_filter_apply(filter, abd);
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 704)
                                .bytes(b"Failed loading fir filter: ")
                                .text(filter_info.add(FILTER_INFO_PATH))
                                .bytes(b" will not apply to sound of ")
                                .text(rel_path)
                                .newline();
                        }
                    }
                    ffi::al_audio_buffer_buffer_data(
                        ffi::reference_counter_get_2(buffer),
                        format,
                        data,
                        size,
                        freq,
                    );
                } else {
                    if (*filter_info.add(FILTER_INFO_TYPE).cast::<u32>() as i32)
                        == (CONVOLUTION_FILTER as i32)
                    {
                        {
                            crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 708)
                                .bytes(b"Game does not currently support _convolution_filter for audio, and the developer never expected it to be used, it was disabled because underlying library was removed after being deemed not in use.")
                                .newline();
                        }
                        ffi::al_audio_buffer_buffer_data(
                            ffi::reference_counter_get_2(buffer),
                            format,
                            data,
                            size,
                            freq,
                        );
                    }
                }
            } else {
                ffi::al_audio_buffer_buffer_data(
                    ffi::reference_counter_get_2(buffer),
                    format,
                    data,
                    size,
                    freq,
                );
            }
            if ({
                error = mixer::error();
                error
            } == 0i32)
            {
                {
                    let tmp_5 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                    let tmp_6 = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_pair_2)));
                    let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_7.create(|dst| {
                        ffi::map_insert_2(
                            dst,
                            this.add(AL_AUDIO_M_BUFFERS),
                            tmp_6.create(|dst| {
                                ffi::init_pair_3(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::init_pair_2(
                                            dst,
                                            rel_path,
                                            filter_info.add(FILTER_INFO_PATH),
                                        );
                                    }),
                                    buffer,
                                );
                            }),
                        );
                    });
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 735)
                        .bytes(b"Failed to buffer data: \x22")
                        .c_string(ffi::al_err_string((&raw mut error).cast::<u8>()))
                        .bytes(b"\x22")
                        .newline();
                }
                retval = false;
            }
        }
        ffi::og_free(data);
        retval
    }
}

// alAudio::set_master_volume
pub(crate) unsafe extern "C" fn al_audio_set_master_volume(_this: Ptr, volume: f32) {
    mixer::gain(volume.clamp(0., 1.));
}

// alAudio::set_pitch
pub(crate) unsafe extern "C" fn al_audio_set_pitch(this: Ptr, pitch: f32) {
    unsafe {
        *this.add(AL_AUDIO_M_PITCH).cast::<f32>() = pitch;
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            if !(ffi::basic_link_get_discard(
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
            )) {
                {
                    let tmp_2 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::al_audio_source_sourcef(
                        ffi::reference_counter_get(tmp_2.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        })),
                        4099i32,
                        *this.add(AL_AUDIO_M_PITCH).cast::<f32>()
                            * ffi::audio_emitter_get_pitch_multiplier(
                                ffi::basic_link_get_audio_emitter(
                                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                                ),
                            ),
                    );
                }
            }
            ffi::rb_tree_iterator_next(it);
        }
    }
}

// alAudio::set_distance_model
pub(crate) unsafe extern "C" fn al_audio_set_distance_model(_this: Ptr, model: i32) {
    mixer::model(model);
}

// alAudio::play
pub(crate) unsafe extern "C" fn al_audio_play(this: Ptr, handle: Ptr, spi: Ptr, owner: Ptr) {
    unsafe {
        ffi::al_audio_set_sound(this, handle, spi, owner);
    }
}

// alAudio::GetActiveSounds
pub(crate) unsafe extern "C" fn al_audio_get_active_sounds(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let active_sounds_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let active_sounds = active_sounds_storage.create(|dst| {
            ffi::init_vector_2(dst, ffi::map_size(this.add(AL_AUDIO_M_HANDLES)));
        });
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_iterator_2(dst);
        });
        let mut i: u32 = 0i32 as u32;
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign_2(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_begin_2(dst, this.add(AL_AUDIO_M_HANDLES));
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    iter,
                    tmp_2.create(|dst| {
                        ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                    }),
                )
            } {
                {
                    *(view::elements::<8>(active_sounds).get(i as u64)).cast::<Ptr>() =
                        *ffi::rb_tree_iterator_get_2(iter)
                            .add(PAIR_SECOND_2)
                            .cast::<Ptr>();
                    i = i.wrapping_add(1u32);
                }
                ffi::rb_tree_iterator_next_3(iter);
            }
        }
        ffi::init_vector_3(output, active_sounds);
        output
    }
}

// alAudio::set_sound
pub(crate) unsafe extern "C" fn al_audio_set_sound(
    this: Ptr,
    handle: Ptr,
    spi: Ptr,
    owner: Ptr,
) -> i32 {
    unsafe {
        if (!(*spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>())
            && !(((*spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() as i32) & (K_RELATIVE as i32))
                != 0i32))
            && (view::Components::<3>::load(spi.add(SOUND_PLAY_INFO_POSITION))
                .sub(view::Components::<3>::load(this.add(AL_AUDIO_LISTENER_POS)))
                .length_squared()
                > (*spi.add(SOUND_PLAY_INFO_MAX_DISTANCE).cast::<f32>()
                    * *spi.add(SOUND_PLAY_INFO_MAX_DISTANCE).cast::<f32>()))
        {
            return 1i32.wrapping_neg();
        }
        let mut rel_path: Ptr = view::characters(spi.add(SOUND_PLAY_INFO_PATH)).first;
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
            it_storage.create(|dst| {
                ffi::map_find_2(
                    dst,
                    this.add(AL_AUDIO_M_BUFFERS),
                    tmp.create(|dst| {
                        ffi::init_pair_4(
                            dst,
                            (&raw mut rel_path).cast::<u8>(),
                            spi.add(SOUND_PLAY_INFO_FILTER_INFO).add(FILTER_INFO_PATH),
                        );
                    }),
                );
            })
        };
        // if buffer isn't found, need to load.
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(AL_AUDIO_M_BUFFERS));
                }),
                it,
            )
        } {
            let str_size: u64 = ffi::strlen(rel_path);
            let buffer: Ptr = ffi::new_array_char(str_size.wrapping_add(1i32 as u64) as u64);
            ffi::memset(buffer, 0i32, str_size.wrapping_add(1i32 as u64));
            ffi::memcpy(buffer, rel_path, str_size);
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::al_audio_load(
                    this,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, buffer);
                    }),
                    spi.add(SOUND_PLAY_INFO_FILTER_INFO),
                )
            } {
                {
                    let tmp_4 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_iterator_assign_3(
                        it,
                        tmp_5.create(|dst| {
                            ffi::map_find_2(
                                dst,
                                this.add(AL_AUDIO_M_BUFFERS),
                                tmp_4.create(|dst| {
                                    ffi::init_pair_4(
                                        dst,
                                        (&raw mut rel_path).cast::<u8>(),
                                        spi.add(SOUND_PLAY_INFO_FILTER_INFO).add(FILTER_INFO_PATH),
                                    );
                                }),
                            );
                        }),
                    );
                }
            } else {
                {
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_iterator_assign_3(
                        it,
                        tmp_6.create(|dst| {
                            ffi::map_end_2(dst, this.add(AL_AUDIO_M_BUFFERS));
                        }),
                    );
                }
            }
            let mut err: i32 = mixer::error();
            if err != 0i32 {
                {
                    crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 841)
                        .c_string(ffi::al_err_string((&raw mut err).cast::<u8>()))
                        .newline();
                }
            }
            ffi::delete_char(buffer);
        }
        if {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp_8.create(|dst| {
                    ffi::map_end_2(dst, this.add(AL_AUDIO_M_BUFFERS));
                }),
                it,
            )
        } {
            // need to manage this better than dropping out.
            let source_storage =
                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
            let source = source_storage.create(|dst| {
                ffi::init_reference_counter(dst);
            });
            if ffi::deque_empty(this.add(AL_AUDIO_M_SOURCES)) {
                {
                    let tmp_9 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::reference_counter_assign(
                        source,
                        tmp_9.create(|dst| {
                            ffi::al_audio_find_free_source(dst, this);
                        }),
                    );
                }
            } else {
                ffi::reference_counter_assign(
                    source,
                    ffi::deque_front(this.add(AL_AUDIO_M_SOURCES)),
                );
                ffi::deque_pop_front(this.add(AL_AUDIO_M_SOURCES));
            }
            if ffi::al_audio_source_is_valid(ffi::reference_counter_get(source)) {
                *this.add(AL_AUDIO_PRIORITY_LEVELS).cast::<u8>() = crate::math::scalar::maximum::<u8>(
                    (this.add(AL_AUDIO_PRIORITY_LEVELS)).cast::<u8>().read(),
                    (spi.add(SOUND_PLAY_INFO_PRIORITY)).cast::<u8>().read(),
                );
                let mut emitter: Ptr = NULL;
                if owner == NULL {
                    emitter = ffi::new_static_emitter(
                        *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>(),
                        spi.add(SOUND_PLAY_INFO_POSITION),
                        *spi.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>(),
                        *spi.add(SOUND_PLAY_INFO_PITCH).cast::<f32>(),
                        *spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>(),
                        *spi.add(SOUND_PLAY_INFO_MAX_DISTANCE).cast::<f32>(),
                        *spi.add(SOUND_PLAY_INFO_PRIORITY).cast::<u8>(),
                    );
                    *emitter.add(AUDIO_EMITTER_HANDLE).cast::<u64>() = *handle.cast::<u64>();
                    {
                        let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_11.create(|dst| {
                            ffi::map_insert_3(
                                dst,
                                this.add(AL_AUDIO_M_HANDLES),
                                tmp_10.create(|dst| {
                                    ffi::init_pair_5(dst, handle, (&raw mut emitter).cast::<u8>());
                                }),
                            );
                        });
                    }
                } else {
                    emitter = owner;
                }
                ffi::check_al_error(873i32, c_text(c"Source/Sound/al_audio.cpp"));
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        emitter.add(AUDIO_EMITTER_DISPLAY_NAME),
                        tmp_12.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                spi.add(SOUND_PLAY_INFO_PATH),
                                (ffi::basic_string_rfind(spi.add(SOUND_PLAY_INFO_PATH), 47i8))
                                    .wrapping_add(1i32 as u64),
                            );
                        }),
                    );
                }
                ffi::audio_emitter_set_occlusion_position(
                    emitter,
                    spi.add(SOUND_PLAY_INFO_OCCLUSION_POSITION),
                );
                ffi::audio_emitter_set_volume_mult(
                    emitter,
                    *spi.add(SOUND_PLAY_INFO_VOLUME_MULT).cast::<f32>(),
                );
                // set current values in source
                ffi::al_audio_source_sourcef(
                    ffi::reference_counter_get(source),
                    4128i32,
                    *this.add(AL_AUDIO_M_REFERENCE_DISTANCE).cast::<f32>(),
                );
                ffi::al_audio_source_sourcef(
                    ffi::reference_counter_get(source),
                    4106i32,
                    *this.add(AL_AUDIO_M_GAIN).cast::<f32>()
                        * ffi::audio_emitter_get_volume(emitter),
                );
                ffi::al_audio_source_sourcef(
                    ffi::reference_counter_get(source),
                    4099i32,
                    *this.add(AL_AUDIO_M_PITCH).cast::<f32>()
                        * ffi::audio_emitter_get_pitch_multiplier(emitter),
                );
                ffi::al_audio_source_sourcef(ffi::reference_counter_get(source), 4109i32, 0.0f32);
                ffi::al_audio_source_sourcef(
                    ffi::reference_counter_get(source),
                    4110i32,
                    *spi.add(SOUND_PLAY_INFO_MAX_GAIN).cast::<f32>(),
                );
                ffi::check_al_error(885i32, c_text(c"Source/Sound/al_audio.cpp"));
                let p_storage = std::pin::pin!(Storage::<12>::new(None));
                let p = p_storage.create(|dst| {
                    (view::Components::<3>::splat(0.0)).store(dst);
                });
                ffi::al_audio_source_sourcei(
                    ffi::reference_counter_get(source),
                    514i32,
                    if ffi::audio_emitter_get_position(emitter, p) {
                        1i32
                    } else {
                        0i32
                    },
                );
                ffi::al_audio_source_source3f(
                    ffi::reference_counter_get(source),
                    4100i32,
                    *p.wrapping_add(0).cast::<f32>(),
                    *p.wrapping_add(4).cast::<f32>(),
                    *p.wrapping_add(8).cast::<f32>(),
                );
                ffi::audio_emitter_get_direction(emitter, p);
                ffi::al_audio_source_source3f(
                    ffi::reference_counter_get(source),
                    4101i32,
                    *p.wrapping_add(0).cast::<f32>(),
                    *p.wrapping_add(4).cast::<f32>(),
                    *p.wrapping_add(8).cast::<f32>(),
                );
                view::Components::<3>::load(ffi::audio_emitter_get_velocity(emitter)).store(p);
                ffi::al_audio_source_source3f(
                    ffi::reference_counter_get(source),
                    4102i32,
                    *p.wrapping_add(0).cast::<f32>(),
                    *p.wrapping_add(4).cast::<f32>(),
                    *p.wrapping_add(8).cast::<f32>(),
                );
                ffi::audio_emitter_link(emitter, this);
                let mut link: Ptr = {
                    let tmp_13 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    let tmp_14 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
                    ffi::new_static_link(
                        tmp_13.create(|dst| {
                            ffi::init_reference_counter_2(dst, source);
                        }),
                        emitter,
                        tmp_14.create(|dst| {
                            ffi::init_reference_counter_4(
                                dst,
                                ffi::rb_tree_iterator_get_3(it).add(PAIR_SECOND_3),
                            );
                        }),
                        spi,
                    )
                };
                {
                    let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_16.create(|dst| {
                        ffi::map_insert(
                            dst,
                            this.add(AL_AUDIO_M_STREAMERS),
                            tmp_15.create(|dst| {
                                ffi::init_pair_6(
                                    dst,
                                    (&raw mut emitter).cast::<u8>(),
                                    (&raw mut link).cast::<u8>(),
                                );
                            }),
                        );
                    });
                }
                ffi::check_al_error(899i32, c_text(c"Source/Sound/al_audio.cpp"));
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 902)
                    .bytes(b"Unable to load sound file: ")
                    .c_string(rel_path)
                    .newline();
            }
        }
        *handle.cast::<u64>() as i32
    }
}

// alAudio::find_free_source
pub(crate) unsafe extern "C" fn al_audio_find_free_source(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut i: i32 = *this.add(AL_AUDIO_PRIORITY_LEVELS).cast::<u8>() as i32;
        loop {
            {
                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                let it = it_storage.create(|dst| {
                    ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
                });
                while {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different(
                        it,
                        tmp.create(|dst| {
                            ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                        }),
                    )
                } {
                    if ffi::basic_link_get_discard(
                        *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                    ) || ((ffi::audio_emitter_get_priority(ffi::basic_link_get_audio_emitter(
                        *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                    )) as i32)
                        == i)
                    {
                        let source_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                        let source = source_storage.create(|dst| {
                            ffi::basic_link_get_source(
                                dst,
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            );
                        });
                        ffi::al_audio_source_stop(ffi::reference_counter_get(source));
                        // nuke handles.
                        let it_handle_storage = std::pin::pin!(Storage::<8>::new(None));
                        let it_handle = it_handle_storage.create(|dst| {
                            ffi::map_begin_2(dst, this.add(AL_AUDIO_M_HANDLES));
                        });
                        while {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_3(
                                it_handle,
                                tmp_2.create(|dst| {
                                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                                }),
                            )
                        } {
                            if ffi::basic_link_get_audio_emitter(
                                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                            ) == *ffi::rb_tree_iterator_get_2(it_handle)
                                .add(PAIR_SECOND_2)
                                .cast::<Ptr>()
                            {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_4.create(|dst| {
                                        ffi::map_erase_3(
                                            dst,
                                            this.add(AL_AUDIO_M_HANDLES),
                                            tmp_3.create(|dst| {
                                                ffi::rb_tree_iterator_next_4(dst, it_handle, 0i32);
                                            }),
                                        );
                                    });
                                }
                            } else {
                                ffi::rb_tree_iterator_next_3(it_handle);
                            }
                        }
                        ffi::delete_al_audio_basic_link(
                            *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                        );
                        {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_6.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    this.add(AL_AUDIO_M_STREAMERS),
                                    tmp_5.create(|dst| {
                                        ffi::rb_tree_iterator_next_2(dst, it, 0i32);
                                    }),
                                );
                            });
                        }
                        ffi::init_reference_counter_2(output, source);
                        return output;
                    }
                    ffi::rb_tree_iterator_next(it);
                }
                i = i.wrapping_sub(1i32);
            }
            if !(i >= 0i32) {
                break;
            }
        }
        ffi::init_reference_counter(output);
        output
    }
}

// GetALErrorString
pub(crate) unsafe extern "C" fn get_al_error_string(output: Ptr, err: i32) -> Ptr {
    unsafe {
        {
            match err {
                0i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_NO_ERROR"));
                    return output;
                }
                40961i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_INVALID_NAME"));
                    return output;
                }
                40962i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_INVALID_ENUM"));
                    return output;
                }
                40963i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_INVALID_VALUE"));
                    return output;
                }
                40964i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_INVALID_OPERATION"));
                    return output;
                }
                40965i32 => {
                    ffi::init_basic_string_2(output, c_text(c"AL_OUT_OF_MEMORY"));
                    return output;
                }
                _ => {}
            }
        }
        ffi::init_basic_string_2(output, c_text(c"Unknown OpenAL error"));
        output
    }
}

// CheckALError
pub(crate) unsafe extern "C" fn check_al_error(line: i32, file: Ptr) {
    unsafe {
        let mut err: i32 = 0i32;
        err = mixer::error();
        if err != 0i32 {
            let error_msg_storage = std::pin::pin!(Storage::<1024>::new(None));
            let error_msg = error_msg_storage.zeroed();
            let mut i: i32 = 0i32;
            let mut last_slash: i32 = 0i32;
            while (*(array_element::<1>(file, i as isize)).cast::<i8>() as i32) != (0i8 as i32) {
                if ((*(array_element::<1>(file, i as isize)).cast::<i8>() as i32) == (92i8 as i32))
                    || ((*(array_element::<1>(file, i as isize)).cast::<i8>() as i32)
                        == (47i8 as i32))
                {
                    last_slash = i.wrapping_add(1i32);
                }
                i = i.wrapping_add(1i32);
            }
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    error_msg,
                    1024i32,
                    c_text(c"On line %d of %s: \x0a%s"),
                    line,
                    array_element::<1>(file, last_slash as isize),
                    view::characters(tmp.create(|dst| {
                        ffi::get_al_error_string(dst, err);
                    }))
                    .first,
                );
            }
            ffi::display_error(c_text(c"OpenAL error"), error_msg);
        }
    }
}

// alAudio::streamerLink::streamerLink
pub(crate) unsafe extern "C" fn initialize_streamer_link_streamer_link(
    this: Ptr,
    _source: Ptr,
    streamer: Ptr,
) {
    unsafe {
        *this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>() = streamer;
        let mut i: u64 = 0i32 as u64;
        {
            i = 0i32 as u64;
            while i < ffi::audio_streamer_required_buffers(streamer) {
                {
                    let buf_storage =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
                    let buf = buf_storage.create(|dst| {
                        ffi::init_reference_counter_3(dst);
                    });
                    ffi::al_audio_buffer_allocate(ffi::reference_counter_get_2(buf));
                    ffi::vector_push_back_2(this.add(STREAMER_LINK_M_BUFFERS), buf);
                }
                i = i.wrapping_add(1u64);
            }
        }
        {
            i = 0i32 as u64;
            while i < view::elements::<16>(this.add(STREAMER_LINK_M_BUFFERS)).len() {
                {
                    {
                        let tmp =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
                        ffi::streamer_link_update(
                            this,
                            tmp.create(|dst| {
                                ffi::init_reference_counter_4(
                                    dst,
                                    view::elements::<16>(this.add(STREAMER_LINK_M_BUFFERS)).get(i),
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        ffi::check_al_error(998i32, c_text(c"Source/Sound/al_audio.cpp"));
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            ffi::al_audio_source_queue_buffers(
                ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
                tmp_5.create(|dst| {
                    ffi::init_vector_4(
                        dst,
                        tmp_2.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<16>(this.add(STREAMER_LINK_M_BUFFERS)).first,
                            );
                        }),
                        tmp_4.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::cursor(tmp_3.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<16>(this.add(STREAMER_LINK_M_BUFFERS))
                                            .first,
                                    );
                                }))
                                .wrapping_offset(
                                    ((ffi::audio_streamer_required_buffers(streamer) as i64)
                                        as isize)
                                        .wrapping_mul(16),
                                ),
                            );
                        }),
                    );
                }),
            );
        }
        ffi::check_al_error(1000i32, c_text(c"Source/Sound/al_audio.cpp"));
        ffi::al_audio_source_play(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
        ffi::check_al_error(1002i32, c_text(c"Source/Sound/al_audio.cpp"));
    }
}

// alAudio::streamerLink::~streamerLink
pub(crate) unsafe extern "C" fn destroy_streamer_link_streamer_link(this: Ptr) {
    unsafe {
        // may not be a safe assumption in the future
        ffi::al_audio_source_stop(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
    }
}

// alAudio::streamerLink::update
pub(crate) unsafe extern "C" fn streamer_link_update(this: Ptr, buffer: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
            ffi::audio_streamer_update(
                *this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_reference_counter_4(dst, buffer);
                }),
            );
        }
        ffi::streamer_link_update_position(this);
    }
}

// alAudio::streamerLink::update
pub(crate) unsafe extern "C" fn streamer_link_update_2(
    this: Ptr,
    _timestep: f32,
    _current_tick: u32,
) {
    unsafe {
        ffi::streamer_link_update_position(this);
        let buffers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let buffers = buffers_storage.create(|dst| {
            ffi::al_audio_source_dequeue_buffers(
                dst,
                ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            );
        });
        {
            let range1: Ptr = buffers;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let buffer: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(Some(
                                ffi::drop_reference_counter_2
                            )));
                            ffi::audio_streamer_update(
                                *this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(),
                                tmp.create(|dst| {
                                    ffi::init_reference_counter_4(dst, buffer);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            ffi::al_audio_source_queue_buffers(
                ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
                tmp_2.create(|dst| {
                    ffi::init_vector_5(dst, buffers);
                }),
            );
        }
        // check if playback stopped due to buffer timeout...
        let state: i32 = ffi::al_audio_source_get_sourcei(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4112i32,
        );
        if 4116i32 == state {
            if ffi::audio_emitter_keep_playing(*this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>()) {
                ffi::al_audio_source_play(ffi::reference_counter_get(
                    this.add(BASIC_LINK_M_SOURCE),
                ));
            } else {
                ffi::audio_emitter_unsubscribe(*this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>());
            }
        }
    }
}

// alAudio::streamerLink::update_position
pub(crate) unsafe extern "C" fn streamer_link_update_position(this: Ptr) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::al_audio_source_sourcei(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            514i32,
            if ffi::audio_emitter_get_position(*this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(), p)
            {
                1i32
            } else {
                0i32
            },
        );
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4100i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
        ffi::audio_emitter_get_direction(*this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(), p);
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4101i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
        view::Components::<3>::load(ffi::audio_emitter_get_velocity(
            *this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(),
        ))
        .store(p);
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4102i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
    }
}

// alAudio::streamerLink::stop
pub(crate) unsafe extern "C" fn streamer_link_stop(this: Ptr) {
    unsafe {
        ffi::audio_streamer_stop(*this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>());
        ffi::al_audio_source_stop(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
        let buffers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let buffers = buffers_storage.create(|dst| {
            ffi::al_audio_source_dequeue_buffers(
                dst,
                ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            );
        });
        {
            let range1: Ptr = buffers;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let buffer: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(Some(
                                ffi::drop_reference_counter_2
                            )));
                            ffi::audio_streamer_update(
                                *this.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>(),
                                tmp.create(|dst| {
                                    ffi::init_reference_counter_4(dst, buffer);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            ffi::al_audio_source_queue_buffers(
                ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
                tmp_2.create(|dst| {
                    ffi::init_vector_5(dst, buffers);
                }),
            );
        }
        ffi::al_audio_source_play(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
    }
}

// alAudio::staticLink::staticLink
pub(crate) unsafe extern "C" fn initialize_static_link_static_link(
    this: Ptr,
    source: Ptr,
    emitter: Ptr,
    _buffer: Ptr,
    spi: Ptr,
) {
    unsafe {
        *this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>() = emitter;
        *this.add(STATIC_LINK_PLAY_ON_TICK).cast::<u32>() =
            *spi.add(SOUND_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>();
        *this.add(STATIC_LINK_PLAYED).cast::<bool>() = false;
        ffi::sound_play_info_assign(this.add(BASIC_LINK_SPI), spi);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
            ffi::al_audio_source_set_buffer(
                ffi::reference_counter_get(source),
                tmp.create(|dst| {
                    ffi::init_reference_counter_4(dst, this.add(STATIC_LINK_M_BUFFER));
                }),
            );
        }
        ffi::al_audio_source_sourcei(
            ffi::reference_counter_get(source),
            4103i32,
            if *this
                .add(BASIC_LINK_SPI)
                .add(SOUND_PLAY_INFO_LOOPING)
                .cast::<bool>()
            {
                1i32
            } else {
                0i32
            },
        );
        ffi::al_audio_source_stop(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
    }
}

// alAudio::staticLink::update
pub(crate) unsafe extern "C" fn static_link_update(this: Ptr, _timestep: f32, current_tick: u32) {
    unsafe {
        ffi::static_link_update_position(this);
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::audio_emitter_get_position(*this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>(), p);
        if (current_tick >= *this.add(STATIC_LINK_PLAY_ON_TICK).cast::<u32>())
            && ((*this.add(STATIC_LINK_PLAYED).cast::<bool>() as i32) == (false as i32))
        {
            ffi::al_audio_source_play(ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)));
            *this.add(STATIC_LINK_PLAYED).cast::<bool>() = true;
        }
        let state: i32 = ffi::al_audio_source_get_sourcei(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4112i32,
        );
        if ((*this.add(STATIC_LINK_PLAYED).cast::<bool>() as i32) == (true as i32))
            && (4116i32 == state)
        {
            ffi::audio_emitter_unsubscribe(*this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>());
        }
    }
}

// alAudio::staticLink::update_position
pub(crate) unsafe extern "C" fn static_link_update_position(this: Ptr) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::al_audio_source_sourcei(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            514i32,
            if ffi::audio_emitter_get_position(*this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>(), p) {
                1i32
            } else {
                0i32
            },
        );
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4100i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
        ffi::audio_emitter_get_direction(*this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>(), p);
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4101i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
        view::Components::<3>::load(ffi::audio_emitter_get_velocity(
            *this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>(),
        ))
        .store(p);
        ffi::al_audio_source_source3f(
            ffi::reference_counter_get(this.add(BASIC_LINK_M_SOURCE)),
            4102i32,
            *p.wrapping_add(0).cast::<f32>(),
            *p.wrapping_add(4).cast::<f32>(),
            *p.wrapping_add(8).cast::<f32>(),
        );
    }
}

// alAudio::staticLink::stop
pub(crate) unsafe extern "C" fn static_link_stop(this: Ptr) {
    unsafe {
        ffi::audio_emitter_unsubscribe(*this.add(STATIC_LINK_M_EMITTER).cast::<Ptr>());
    }
}

// alAudio::get_next_handle
pub(crate) unsafe extern "C" fn al_audio_get_next_handle(this: Ptr) -> u64 {
    unsafe {
        {
            let place = this.add(AL_AUDIO_M_HANDLE_CTR);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
            *place.cast::<u64>()
        }
    }
}

// alAudio::GetUsedDevice
pub(crate) unsafe extern "C" fn al_audio_get_used_device(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_3(output, this.add(AL_AUDIO_USED_DEVICE));
        output
    }
}

// alAudio::GetAvailableDevices
pub(crate) unsafe extern "C" fn al_audio_get_available_devices(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_vector_6(output, this.add(AL_AUDIO_AVAILABLE_DEVICE_LIST));
        output
    }
}

// alAudio::SetPosition
pub(crate) unsafe extern "C" fn al_audio_set_position(this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_set_position(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
                new_pos,
            );
        }
    }
}

// alAudio::TranslatePosition
pub(crate) unsafe extern "C" fn al_audio_translate_position(this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                ffi::audio_emitter_set_position(
                    *ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_SECOND_2)
                        .cast::<Ptr>(),
                    tmp_3.create(|dst| {
                        view::Components::<3>::load(tmp_2.create(|dst| {
                            ffi::audio_emitter_get_position_2(
                                dst,
                                *ffi::rb_tree_iterator_get_2(it)
                                    .add(PAIR_SECOND_2)
                                    .cast::<Ptr>(),
                            );
                        }))
                        .add(view::Components::<3>::load(new_pos))
                        .store(dst);
                    }),
                );
            }
        }
    }
}

// alAudio::SetOcclusionPosition
pub(crate) unsafe extern "C" fn al_audio_set_occlusion_position(
    this: Ptr,
    handle: Ptr,
    new_pos: Ptr,
) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_set_occlusion_position(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
                new_pos,
            );
        }
    }
}

// alAudio::SetVelocity
pub(crate) unsafe extern "C" fn al_audio_set_velocity(this: Ptr, handle: Ptr, new_vel: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_set_velocity(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
                new_vel,
            );
        }
    }
}

// alAudio::IsHandleValid
pub(crate) unsafe extern "C" fn al_audio_is_handle_valid(this: Ptr, handle: Ptr) -> bool {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            return true;
        }
        false
    }
}

// alAudio::GetPosition
pub(crate) unsafe extern "C" fn al_audio_get_position(
    this: Ptr,
    handle: Ptr,
) -> crate::view::Components<3> {
    let mut returned = crate::view::Components::<3>::splat(0.0);
    let output = (&raw mut returned).cast::<u8>();

    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_get_position_2(
                output,
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
            );
            return returned;
        }
        view::Components::<3>::splat(0.0f32)
    }
}

// alAudio::SetPitch
pub(crate) unsafe extern "C" fn al_audio_set_pitch_2(this: Ptr, handle: Ptr, pitch: f32) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_set_pitch_multiplier(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
                pitch,
            );
        }
    }
}

// alAudio::SetVolume
pub(crate) unsafe extern "C" fn al_audio_set_volume_2(this: Ptr, handle: Ptr, volume: f32) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_set_volume(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
                volume,
            );
        }
    }
}

// alAudio::Stop
pub(crate) unsafe extern "C" fn al_audio_stop(this: Ptr, handle: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_3(dst, this.add(AL_AUDIO_M_HANDLES), handle);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                it,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, this.add(AL_AUDIO_M_HANDLES));
                }),
            )
        } {
            ffi::audio_emitter_unsubscribe(
                *ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_2)
                    .cast::<Ptr>(),
            );
        }
    }
}

// alAudio::StopAll
pub(crate) unsafe extern "C" fn al_audio_stop_all(this: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            'body_1: {
                if ffi::basic_link_get_discard(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                ) {
                    ffi::rb_tree_iterator_next(it);
                    break 'body_1;
                }
                ffi::basic_link_stop(*ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>());
                ffi::rb_tree_iterator_next(it);
            }
        }
    }
}

// alAudio::StopAllTransient
pub(crate) unsafe extern "C" fn al_audio_stop_all_transient(this: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_begin(dst, this.add(AL_AUDIO_M_STREAMERS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AL_AUDIO_M_STREAMERS));
                }),
            )
        } {
            'body_1: {
                if ffi::basic_link_get_discard(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                ) {
                    ffi::rb_tree_iterator_next(it);
                    break 'body_1;
                }
                if ffi::basic_link_is_transient(
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                ) {
                    ffi::basic_link_stop(
                        *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
                    );
                }
                ffi::rb_tree_iterator_next(it);
            }
        }
    }
}

// SimpleFIRFilter::Load
pub(crate) unsafe extern "C" fn simple_fir_filter_load(this: Ptr, path: Ptr) -> bool {
    unsafe {
        let mut size: i32 = 0i32;
        let mut freq: i32 = 0i32;
        let mut format: i32 = 0i32;
        let mut data: Ptr = NULL;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        ffi::find_file_path_2(
            view::characters(path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        );
        if ffi::load_wav_from_file(
            abs_path,
            (&raw mut format).cast::<u8>(),
            (&raw mut data).cast::<u8>(),
            (&raw mut size).cast::<u8>(),
            (&raw mut freq).cast::<u8>(),
        ) {
            if !data.is_null() {
                let mut bytes_per_channel_sample: u32 = 1i32 as u32;
                if (format == 4353i32) || (format == 4355i32) {
                    bytes_per_channel_sample = 2i32 as u32;
                }
                let mut channels: u32 = 1i32 as u32;
                if (format == 4354i32) || (format == 4355i32) {
                    channels = 2i32 as u32;
                }
                if (bytes_per_channel_sample == (2i32 as u32)) && (channels == (1i32 as u32)) {
                    let data_dbyte: Ptr = data;
                    ffi::vector_resize(
                        this.add(SIMPLE_FIR_FILTER_FILTER),
                        size.wrapping_div(2i32) as u64,
                    );
                    {
                        let mut i: i32 = 0i32;
                        while i < size.wrapping_div(2i32) {
                            {
                                *(view::elements::<4>(this.add(SIMPLE_FIR_FILTER_FILTER))
                                    .get(i as u64))
                                .cast::<f32>() =
                                    ((*(array_element::<2>(data_dbyte, i as isize)).cast::<i16>()
                                        as i32) as f32)
                                        / 32767.0f32;
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                } else {
                    ffi::og_free(data);
                    data = NULL;
                    {
                        crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 1287)
                            .bytes(b"Filter is not 16-bit mono: ")
                            .c_string(view::characters(path).first)
                            .newline();
                    }
                    return false;
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 1291)
                        .bytes(b"Unable to load fir filter from ")
                        .text(path)
                        .newline();
                }
                return false;
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"al", b"al_audio.cpp", 1295)
                    .bytes(b"Unable to load wav file for FIR filter")
                    .newline();
            }
            return false;
        }
        ffi::og_free(data);
        true
    }
}

// SimpleFIRFilter::Apply
pub(crate) unsafe extern "C" fn simple_fir_filter_apply(this: Ptr, abd: Ptr, _output_new: Ptr) {
    unsafe {
        let filter_mid: u32 = ((view::elements::<4>(this.add(SIMPLE_FIR_FILTER_FILTER)).len()
            as f32)
            * 0.5f32) as u32;
        let filter_size: u32 = view::elements::<4>(this.add(SIMPLE_FIR_FILTER_FILTER)).len() as u32;
        let filter_tip: u32 = filter_size.wrapping_sub(filter_mid);
        if *abd
            .add(AUDIO_BUFFER_DATA_BYTES_PER_CHANNEL_SAMPLE)
            .cast::<u32>()
            == (2i32 as u32)
        {
            {
                let mut k: u32 = 0i32 as u32;
                while k < *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>() {
                    {
                        let data_dbyte: Ptr = *abd.add(AUDIO_BUFFER_DATA_DATA).cast::<Ptr>();
                        let end: u32 = ((*abd.add(AUDIO_BUFFER_DATA_NUM_BYTES).cast::<u32>())
                            .wrapping_div(2i32 as u32))
                        .wrapping_div(*abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>());
                        let temp_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let temp_2 = temp_2_storage.create(|dst| {
                            ffi::init_vector_7(dst, filter_size as u64);
                        });
                        {
                            let mut i: u32 = 0i32 as u32;
                            while i < filter_mid {
                                {
                                    *(view::elements::<2>(temp_2).get(i as u64)).cast::<i16>() =
                                        0i32 as i16;
                                }
                                i = i.wrapping_add(1u32);
                            }
                        }
                        let next_step: u32 = {
                            crate::math::scalar::minimum::<u32>(
                                filter_size,
                                end.wrapping_add(filter_mid),
                            )
                        };
                        {
                            let mut i_2: u32 = filter_mid;
                            while i_2 < next_step {
                                {
                                    *(view::elements::<2>(temp_2).get(i_2 as u64)).cast::<i16>() =
                                        *(array_element::<2>(
                                            data_dbyte,
                                            (i_2.wrapping_sub(filter_mid).wrapping_mul(
                                                *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>(),
                                            ))
                                            .wrapping_add(k)
                                                as isize,
                                        ))
                                        .cast::<i16>();
                                }
                                i_2 = i_2.wrapping_add(1u32);
                            }
                        }
                        {
                            let mut i_3: u32 = end.wrapping_add(filter_mid);
                            while i_3 < filter_size {
                                {
                                    *(view::elements::<2>(temp_2).get(i_3 as u64)).cast::<i16>() =
                                        0i32 as i16;
                                }
                                i_3 = i_3.wrapping_add(1u32);
                            }
                        }
                        let mut offset: u32 = 0i32 as u32;
                        let mut total: f32 = 0.0f32;
                        {
                            let mut i_4: u32 = 0i32 as u32;
                            while i_4 < end {
                                {
                                    total = 0.0f32;
                                    {
                                        let mut j: u32 = 0i32 as u32;
                                        while (j as u64)
                                            < view::elements::<4>(
                                                this.add(SIMPLE_FIR_FILTER_FILTER),
                                            )
                                            .len()
                                        {
                                            {
                                                total = total
                                                    + ((*(view::elements::<2>(temp_2).get(
                                                        j.wrapping_add(offset)
                                                            .wrapping_rem(filter_size)
                                                            as u64,
                                                    ))
                                                    .cast::<i16>()
                                                        as f32)
                                                        * *(view::elements::<4>(
                                                            this.add(SIMPLE_FIR_FILTER_FILTER),
                                                        )
                                                        .get(j as u64))
                                                        .cast::<f32>());
                                            }
                                            j = j.wrapping_add(1u32);
                                        }
                                    }
                                    *(array_element::<2>(
                                        data_dbyte,
                                        (i_4.wrapping_mul(
                                            *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>(),
                                        ))
                                        .wrapping_add(k)
                                            as isize,
                                    ))
                                    .cast::<i16>() = total as i16;
                                    if i_4.wrapping_add(filter_tip) < end {
                                        *(view::elements::<2>(temp_2).get(offset as u64))
                                            .cast::<i16>() = *(array_element::<2>(
                                            data_dbyte,
                                            (i_4.wrapping_add(filter_tip).wrapping_mul(
                                                *abd.add(AUDIO_BUFFER_DATA_CHANNELS).cast::<u32>(),
                                            ))
                                            .wrapping_add(k)
                                                as isize,
                                        ))
                                        .cast::<i16>();
                                    } else {
                                        *(view::elements::<2>(temp_2).get(offset as u64))
                                            .cast::<i16>() = 0i32 as i16;
                                    }
                                    offset = offset.wrapping_add(1u32);
                                    offset = offset.wrapping_rem(filter_size);
                                }
                                i_4 = i_4.wrapping_add(1u32);
                            }
                        }
                    }
                    k = k.wrapping_add(1u32);
                }
            }
        }
    }
}

pub(crate) unsafe fn release(p: Ptr) {
    use view::nodes::{Field, Ordered, Pair, Text, Word};
    unsafe {
        Ordered::<Word, Word>::release(p.add(AL_AUDIO_M_STREAMERS));
        Ordered::<Word, Word>::release(p.add(AL_AUDIO_M_HANDLES));
        crate::text::destroy(p.add(AL_AUDIO_PREFERRED_DEVICE));
        crate::text::destroy(p.add(AL_AUDIO_USED_DEVICE));
        view::records::TEXT.free(p.add(AL_AUDIO_AVAILABLE_DEVICE_LIST));
        Ordered::<Pair<Text, Text>, view::handles::Buffer>::release(p.add(AL_AUDIO_M_BUFFERS));
        view::handles::SOURCES.deque_release(p.add(AL_AUDIO_M_SOURCES));
    }
}
