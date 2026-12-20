//! Sound/threaded_sound_wrapper from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: threaded_sound_wrapper.cpp
//      Developer: Wolfire Games LLC
//         Author: Max Danielsson
//    Description: Wrapper around the entire sound system, allowing all sound to be run
//                  in a separate thread. This is done using a message queue structure and a
//                  synchronized data structure for immediate reads.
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
#[path = "bindings/threaded_sound_wrapper.rs"]
mod ffi;
pub(crate) mod bridge;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const THREADED_SOUND_MESSAGE_DATALEN: usize = 80;
const THREADED_SOUND_MESSAGE_LOCAL_DATA: usize = 4;
const THREADED_SOUND_MESSAGE_DATA: usize = 72;
const THREADED_SOUND_MESSAGE_STRING_DATA: usize = 104;
const THREADED_SOUND_MESSAGE_TYPE: usize = 0;
const THREADED_SOUND_MESSAGE_HAS_HANDLE: usize = 88;
const THREADED_SOUND_MESSAGE_WSH: usize = 96;
const THREADED_SOUND_DATA_BRIDGE_MUTEX: usize = 0;
const THREADED_SOUND_DATA_BRIDGE_HANDLE_COUNTER: usize = 40;
const THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP: usize = 48;
const THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP: usize = 96;
const THREADED_SOUND_DATA_BRIDGE_SOUND_DATA: usize = 144;
const THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES: usize = 424;
const THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE: usize = 448;
const THREADED_SOUND_DATA_BRIDGE_USED_DEVICE: usize = 480;
const SOUND_INSTANCE_DATA_COPY_NAME: usize = 8;
const SOUND_INSTANCE_DATA_COPY_TYPE: usize = 40;
const SOUND_INSTANCE_DATA_COPY_ID: usize = 0;
const SOUND_INSTANCE_DATA_COPY_POSITION: usize = 48;
const THREADED_SOUND_MESSAGE_QUEUE_MUTEX: usize = 80;
const THREADED_SOUND_MESSAGE_QUEUE_MESSAGES: usize = 0;
const VEC3_ENTRIES: usize = 0;
const PAIR_SECOND: usize = 8;
const PAIR_FIRST: usize = 0;
const SOUND_DATA_COPY_CURRENT_SEGMENT: usize = 0;
const SOUND_DATA_COPY_CURRENT_SONG_NAME: usize = 32;
const SOUND_DATA_COPY_CURRENT_SONG_TYPE: usize = 64;
const SOUND_DATA_COPY_CURRENT_LAYER_NAMES: usize = 232;
const SOUND_DATA_COPY_CURRENT_LAYER_GAINS: usize = 184;
const SOUND_DATA_COPY_NEXT_SONG_NAME: usize = 96;
const SOUND_DATA_COPY_NEXT_SONG_TYPE: usize = 128;
const SOUND_DATA_COPY_AMBIENT_TRIANGLES: usize = 160;
const SOUND_SOURCE_INFO_NAME: usize = 12;
const AUDIO_EMITTER_DISPLAY_NAME: usize = 24;
const SOUND_SOURCE_INFO_POS: usize = 0;
const SOUND_DATA_COPY_SOUND_SOURCE: usize = 256;
const THREADED_SOUND_THREAD: usize = 0;
const THREADED_SOUND_INITIALIZED: usize = 8;
const SOUND_PLAY_INFO_PATH: usize = 48;
const SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK: usize = 200;
const FATAL: u32 = 32u32;
const NONE: u32 = 0u32;
const ERROR: u32 = 16u32;
const DISPOSE: u32 = 2u32;
const IN_F_UPDATE_GAME_TIMESTEP: u32 = 3u32;
const IN_F_UPDATE_GAME_TIMESCALE: u32 = 4u32;
const IN_F_SET_AIR_WHOOSH: u32 = 5u32;
const IN_F_UPDATE_LISTENER: u32 = 6u32;
const IN_F_PLAY: u32 = 7u32;
const IN_F_PLAY_GROUP: u32 = 8u32;
const IN_R_CREATE_HANDLE: u32 = 31u32;
const IN_F_SET_POSITION: u32 = 9u32;
const IN_F_TRANSLATE_POSITION: u32 = 10u32;
const IN_F_SET_VELOCITY: u32 = 11u32;
const IN_F_SET_PITCH: u32 = 12u32;
const IN_F_SET_VOLUME: u32 = 13u32;
const IN_F_STOP: u32 = 14u32;
const IN_F_ADD_MUSIC: u32 = 15u32;
const IN_F_REMOVE_MUSIC: u32 = 16u32;
const IN_F_QUEUE_SEGMENT: u32 = 17u32;
const IN_F_TRANSITION_TO_SEGMENT: u32 = 18u32;
const IN_F_TRANSITION_TO_SONG: u32 = 19u32;
const IN_F_SET_SEGMENT: u32 = 20u32;
const IN_F_SET_LAYER_GAIN: u32 = 21u32;
const IN_F_SET_SONG: u32 = 22u32;
const IN_F_ADD_AMBIENT_TRIANGLE: u32 = 23u32;
const IN_F_CLEAR: u32 = 24u32;
const IN_F_CLEAR_TRANSIENT: u32 = 25u32;
const IN_F_SET_MUSIC_VOLUME: u32 = 26u32;
const IN_F_SET_MASTER_VOLUME: u32 = 27u32;
const IN_F_SET_OCCLUSION_POSITION: u32 = 28u32;
const IN_F_LOAD_SOUND_FILE: u32 = 29u32;
const IN_F_ENABLE_LAYERED_SOUNDTRACK_LIMITER: u32 = 30u32;
const INFO: u32 = 4u32;

// ThreadedSoundMessage::Allocate
pub(crate) unsafe extern "C" fn threaded_sound_message_allocate(this: Ptr, size: u64) {
    unsafe {
        let mut new_ptr: Ptr = NULL;
        if !(*this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() <= size) {
            {
                crate::logging::Line::new(FATAL, b"__", b"threaded_sound_wrapper.cpp", 47)
                    .bytes(b"Failed assert \x22datalen <= size\x22")
                    .newline();
            }
        }
        if size > (64u8 as u64) {
            new_ptr = ffi::og_malloc(size, 0i32 as u8);
        } else {
            new_ptr = this.add(THREADED_SOUND_MESSAGE_LOCAL_DATA);
        }
        if *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() != NULL {
            if (*this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() != new_ptr)
                && (new_ptr != NULL)
            {
                ffi::memcpy(
                    new_ptr,
                    *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
                    crate::math::scalar::minimum::<u64>(
                        (this.add(THREADED_SOUND_MESSAGE_DATALEN))
                            .cast::<u64>()
                            .read(),
                        size,
                    ),
                );
            }
            if *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>()
                != this.add(THREADED_SOUND_MESSAGE_LOCAL_DATA)
            {
                ffi::og_free(*this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>());
            }
        }
        *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() = new_ptr;
        if size < (64u8 as u64) {
            *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() = 64u8 as u64;
        } else {
            *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() = size;
        }
    }
}

// ThreadedSoundMessage::Free
pub(crate) unsafe extern "C" fn threaded_sound_message_free(this: Ptr) {
    unsafe {
        if *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() != NULL {
            if *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() > (64u8 as u64) {
                ffi::og_free(*this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>());
            }
            *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() = NULL;
            *this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>() = false;
        }
    }
}

// ThreadedSoundMessage::ThreadedSoundMessage
pub(crate) unsafe extern "C" fn initialize_threaded_sound_message_threaded_sound_message(
    this: Ptr,
) {
    unsafe {
        *this.add(THREADED_SOUND_MESSAGE_TYPE).cast::<u32>() = NONE;
        *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() = NULL;
        *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() = 0i32 as u64;
        *this.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>() = false;
        *this.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>() = 0i32 as u64;
        *this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>() = false;
    }
}

// ThreadedSoundMessage::ThreadedSoundMessage
pub(crate) unsafe extern "C" fn initialize_threaded_sound_message_threaded_sound_message_2(
    this: Ptr,
    t: u32,
) {
    unsafe {
        *this.add(THREADED_SOUND_MESSAGE_TYPE).cast::<u32>() = t;
        *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() = NULL;
        *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() = 0i32 as u64;
        *this.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>() = false;
        *this.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>() = 0i32 as u64;
        *this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>() = false;
    }
}

// ThreadedSoundMessage::~ThreadedSoundMessage
pub(crate) unsafe extern "C" fn destroy_threaded_sound_message_threaded_sound_message(this: Ptr) {
    unsafe {
        ffi::threaded_sound_message_free(this);
    }
}

// ThreadedSoundMessage::ThreadedSoundMessage
pub(crate) unsafe extern "C" fn initialize_threaded_sound_message_threaded_sound_message_3(
    this: Ptr,
    tsm: Ptr,
) {
    unsafe {
        *this.add(THREADED_SOUND_MESSAGE_TYPE).cast::<u32>() =
            *tsm.add(THREADED_SOUND_MESSAGE_TYPE).cast::<u32>();
        *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() = NULL;
        *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() = 0i32 as u64;
        *this.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>() =
            *tsm.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>();
        *this.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>() =
            *tsm.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>();
        *this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>() =
            *tsm.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>();
        if *tsm.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>() != NULL {
            ffi::threaded_sound_message_allocate(
                this,
                *tsm.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>(),
            );
            ffi::memcpy(
                *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
                *tsm.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
                *tsm.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>(),
            );
        }
    }
}

// ThreadedSoundMessage::operator=

// ThreadedSoundMessage::GetType
pub(crate) unsafe extern "C" fn threaded_sound_message_get_type(this: Ptr) -> u32 {
    unsafe { *this.add(THREADED_SOUND_MESSAGE_TYPE).cast::<u32>() }
}

// ThreadedSoundMessage::SetHandle
pub(crate) unsafe extern "C" fn threaded_sound_message_set_handle(this: Ptr, wsh: u64) {
    unsafe {
        *this.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>() = true;
        *this.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>() = wsh;
    }
}

// ThreadedSoundMessage::GetRealHandle
pub(crate) unsafe extern "C" fn threaded_sound_message_get_real_handle(this: Ptr) -> u64 {
    unsafe {
        if !(*this.add(THREADED_SOUND_MESSAGE_HAS_HANDLE).cast::<bool>()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"threaded_sound_wrapper.cpp", 148)
                    .bytes(b"Failed assert \x22has_handle\x22")
                    .newline();
            }
        }
        ffi::threaded_sound_data_bridge_get_handle(
            ffi::global_tsdb(),
            *this.add(THREADED_SOUND_MESSAGE_WSH).cast::<u64>(),
        )
    }
}

// ThreadedSoundMessage::SetData
pub(crate) unsafe extern "C" fn threaded_sound_message_set_data(
    this: Ptr,
    data_ptr: Ptr,
    offset: u64,
    datalen: u64,
) {
    unsafe {
        if offset.wrapping_add(datalen) > *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() {
            ffi::threaded_sound_message_allocate(this, offset.wrapping_add(datalen));
        }
        ffi::memcpy(
            (*this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>()).wrapping_offset(offset as isize),
            data_ptr,
            datalen,
        );
    }
}

// ThreadedSoundMessage::SetData
pub(crate) unsafe extern "C" fn threaded_sound_message_set_data_2(
    this: Ptr,
    data_ptr: Ptr,
    datalen: u64,
) {
    unsafe {
        if datalen > *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>() {
            ffi::threaded_sound_message_allocate(this, datalen);
        }
        ffi::memcpy(
            *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
            data_ptr,
            datalen,
        );
    }
}

// ThreadedSoundMessage::GetData
pub(crate) unsafe extern "C" fn threaded_sound_message_get_data(
    this: Ptr,
    data_ptr: Ptr,
    datalen: u64,
) {
    unsafe {
        if !(datalen <= *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"threaded_sound_wrapper.cpp", 167)
                    .bytes(b"Failed assert \x22_datalen <= datalen\x22")
                    .newline();
            }
        }
        ffi::memcpy(
            data_ptr,
            *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
            datalen,
        );
    }
}

// ThreadedSoundMessage::GetData
pub(crate) unsafe extern "C" fn threaded_sound_message_get_data_2(
    this: Ptr,
    data_ptr: Ptr,
    offset: u64,
    datalen: u64,
) {
    unsafe {
        if !(offset.wrapping_add(datalen)
            <= *this.add(THREADED_SOUND_MESSAGE_DATALEN).cast::<u64>())
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"threaded_sound_wrapper.cpp", 172)
                    .bytes(b"Failed assert \x22(_offset + _datalen) <= datalen\x22")
                    .newline();
            }
        }
        ffi::memcpy(
            data_ptr,
            (*this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>()).wrapping_offset(offset as isize),
            datalen,
        );
    }
}

// ThreadedSoundMessage::SetStringData
pub(crate) unsafe extern "C" fn threaded_sound_message_set_string_data(this: Ptr, str_value: Ptr) {
    unsafe {
        let str_size: u64 = view::characters(str_value)
            .len()
            .wrapping_mul(1u64)
            .wrapping_add(1i32 as u64);
        ffi::threaded_sound_message_allocate(this, str_size);
        ffi::memcpy(
            *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>(),
            view::characters(str_value).first,
            str_size,
        );
        *this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>() = true;
    }
}

// ThreadedSoundMessage::GetStringData
pub(crate) unsafe extern "C" fn threaded_sound_message_get_string_data(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        if !(*this.add(THREADED_SOUND_MESSAGE_STRING_DATA).cast::<bool>()) {
            {
                crate::logging::Line::new(FATAL, b"__", b"threaded_sound_wrapper.cpp", 184)
                    .bytes(b"Failed assert \x22string_data\x22")
                    .newline();
            }
        }
        let s_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let s = s_storage.create(|dst| {
            ffi::init_basic_string(dst, *this.add(THREADED_SOUND_MESSAGE_DATA).cast::<Ptr>());
        });
        ffi::init_basic_string_2(output, s);
        output
    }
}

// ThreadedSoundDataBridge::ThreadedSoundDataBridge
pub(crate) unsafe extern "C" fn initialize_threaded_sound_data_bridge_threaded_sound_data_bridge(
    this: Ptr,
) {
    unsafe {
        ffi::init_mutex(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        *this
            .add(THREADED_SOUND_DATA_BRIDGE_HANDLE_COUNTER)
            .cast::<u64>() = 0i32 as u64;
        ffi::init_map(this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
        ffi::init_map_2(this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
        ffi::init_sound_data_copy(this.add(THREADED_SOUND_DATA_BRIDGE_SOUND_DATA));
        ffi::init_vector(this.add(THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES));
        ffi::init_basic_string_3(this.add(THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE));
        ffi::init_basic_string_3(this.add(THREADED_SOUND_DATA_BRIDGE_USED_DEVICE));
    }
}

// ThreadedSoundDataBridge::CreateWrapperHandle
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_create_wrapper_handle(this: Ptr) -> u64 {
    unsafe {
        let mut val: u64 = 0i32 as u64;
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        while val == (0i32 as u64) {
            val = {
                let place = this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_COUNTER);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
                *place.cast::<u64>()
            };
        }
        // Zero is an invalid map name and good default.
        *(ffi::map_at(
            this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
            (&raw mut val).cast::<u8>(),
        ))
        .cast::<u64>() = 0i32 as u64;
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        val
    }
}

// ThreadedSoundDataBridge::SetHandle
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_handle(
    this: Ptr,
    mut wsh: u64,
    rsh: u64,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        *(ffi::map_at(
            this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
            (&raw mut wsh).cast::<u8>(),
        ))
        .cast::<u64>() = rsh;
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::SetValues
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_values(
    this: Ptr,
    mut wsh: u64,
    name: Ptr,
    type_value: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(
                        dst,
                        this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                        (&raw mut wsh).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
                }),
            )
        } {
            let d: Ptr = ffi::map_at_2(
                this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                (&raw mut wsh).cast::<u8>(),
            );
            ffi::strscpy(d.add(SOUND_INSTANCE_DATA_COPY_NAME), name, 32i32 as u64);
            ffi::strscpy(
                d.add(SOUND_INSTANCE_DATA_COPY_TYPE),
                type_value,
                8i32 as u64,
            );
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::SetIdentifier
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_identifier(
    this: Ptr,
    mut wsh: u64,
    id: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::strscpy(
            (ffi::map_at_2(
                this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                (&raw mut wsh).cast::<u8>(),
            ))
            .add(SOUND_INSTANCE_DATA_COPY_ID),
            id,
            8i32 as u64,
        );
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::SetPosition
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_position(
    this: Ptr,
    mut wsh: u64,
    position: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(
                        dst,
                        this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                        (&raw mut wsh).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
                }),
            )
        } {
            view::Components::<3>::load(position).store(
                (ffi::map_at_2(
                    this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                    (&raw mut wsh).cast::<u8>(),
                ))
                .add(SOUND_INSTANCE_DATA_COPY_POSITION),
            );
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::RemoveHandle
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_remove_handle(this: Ptr, mut wsh: u64) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        {
            let hmit_storage = std::pin::pin!(Storage::<8>::new(None));
            let hmit = hmit_storage.create(|dst| {
                ffi::map_find_2(
                    dst,
                    this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
                    (&raw mut wsh).cast::<u8>(),
                );
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    hmit,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
                    }),
                )
            } {
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_3.create(|dst| {
                        ffi::map_erase(
                            dst,
                            this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
                            tmp_2.create(|dst| {
                                copy_bytes(hmit, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
        {
            let dcpit_storage = std::pin::pin!(Storage::<8>::new(None));
            let dcpit = dcpit_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                    (&raw mut wsh).cast::<u8>(),
                );
            });
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    dcpit,
                    tmp_4.create(|dst| {
                        ffi::map_end(dst, this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
                    }),
                )
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_6.create(|dst| {
                        ffi::map_erase_2(
                            dst,
                            this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                            tmp_5.create(|dst| {
                                copy_bytes(dcpit, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::GetHandle
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_handle(
    this: Ptr,
    mut wsh: u64,
) -> u64 {
    unsafe {
        let mut rsh: u64 = 0i32 as u64;
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
                        (&raw mut wsh).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
                }),
            )
        } {
            rsh = *(ffi::map_at(
                this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
                (&raw mut wsh).cast::<u8>(),
            ))
            .cast::<u64>();
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        rsh
    }
}

// ThreadedSoundDataBridge::IsHandleValid
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_is_handle_valid(
    this: Ptr,
    mut wsh: u64,
) -> bool {
    unsafe {
        let mut out_value: bool = false;
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_2(
                dst,
                this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP),
                (&raw mut wsh).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                it,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
                }),
            )
        } {
            out_value = true;
        } else {
            out_value = false;
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        out_value
    }
}

// ThreadedSoundDataBridge::GetAllHandles
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_all_handles(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let v_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let v = v_storage.create(|dst| {
            ffi::init_map(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::map_assign(v, this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::init_map_3(output, v);
        output
    }
}

// ThreadedSoundDataBridge::GetHandleData
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_handle_data(
    output: Ptr,
    this: Ptr,
    mut wsh: u64,
) -> Ptr {
    unsafe {
        let v_storage = std::pin::pin!(Storage::<60>::new(None));
        let v = v_storage.create(|dst| {
            ffi::init_sound_instance_data_copy(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp.create(|dst| {
                    ffi::map_find(
                        dst,
                        this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                        (&raw mut wsh).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
                }),
            )
        } {
            ffi::sound_instance_data_copy_assign(
                v,
                ffi::map_at_2(
                    this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP),
                    (&raw mut wsh).cast::<u8>(),
                ),
            );
        }
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        copy_bytes(v, output, 60);
        output
    }
}

// ThreadedSoundDataBridge::GetData
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_data(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let out_value_storage =
            std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_sound_data_copy(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::sound_data_copy_assign(out_value, this.add(THREADED_SOUND_DATA_BRIDGE_SOUND_DATA));
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        <bridge::Snapshot as view::nodes::Field>::take(output, out_value);
        output
    }
}

// ThreadedSoundDataBridge::GetSoundHandleCount
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_sound_handle_count(
    this: Ptr,
) -> u64 {
    unsafe {
        let mut i: u64 = 0u64;
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        i = ffi::map_size(this.add(THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP));
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        i
    }
}

// ThreadedSoundDataBridge::GetSoundInstanceCount
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_sound_instance_count(
    this: Ptr,
) -> u64 {
    unsafe {
        let mut i: u64 = 0u64;
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        i = ffi::map_size_2(this.add(THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP));
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        i
    }
}

// ThreadedSoundDataBridge::SetData
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_data(this: Ptr, dat: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::sound_data_copy_assign(this.add(THREADED_SOUND_DATA_BRIDGE_SOUND_DATA), dat);
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::SetPreferredDevice
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_preferred_device(
    this: Ptr,
    name: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::basic_string_assign(this.add(THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE), name);
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::GetPreferredDevice
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_preferred_device(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let return_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let return_value = return_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::basic_string_assign(
            return_value,
            this.add(THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE),
        );
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::init_basic_string_2(output, return_value);
        output
    }
}

// ThreadedSoundDataBridge::SetUsedDevice
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_used_device(this: Ptr, name: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::basic_string_assign(this.add(THREADED_SOUND_DATA_BRIDGE_USED_DEVICE), name);
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundDataBridge::GetUsedDevice
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_used_device(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let return_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let return_value = return_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::basic_string_assign(
            return_value,
            this.add(THREADED_SOUND_DATA_BRIDGE_USED_DEVICE),
        );
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::init_basic_string_2(output, return_value);
        output
    }
}

// ThreadedSoundDataBridge::GetAvailableDevices
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_get_available_devices(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let ret_storage_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::vector_assign(ret, this.add(THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES));
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::init_vector_2(output, ret);
        output
    }
}

// ThreadedSoundDataBridge::SetAvailableDevices
pub(crate) unsafe extern "C" fn threaded_sound_data_bridge_set_available_devices(
    this: Ptr,
    devices: Ptr,
) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
        ffi::vector_assign(
            this.add(THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES),
            devices,
        );
        ffi::mutex_unlock(this.add(THREADED_SOUND_DATA_BRIDGE_MUTEX));
    }
}

// ThreadedSoundMessageQueue::Queue
pub(crate) unsafe extern "C" fn threaded_sound_message_queue_queue(this: Ptr, ev: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
        ffi::queue_push(this.add(THREADED_SOUND_MESSAGE_QUEUE_MESSAGES), ev);
        ffi::mutex_unlock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
    }
}

// ThreadedSoundMessageQueue::Pop
pub(crate) unsafe extern "C" fn threaded_sound_message_queue_pop(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::mutex_lock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
        let val_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let val = val_storage.create(|dst| {
            ffi::init_threaded_sound_message(
                dst,
                ffi::queue_front(this.add(THREADED_SOUND_MESSAGE_QUEUE_MESSAGES)),
            );
        });
        ffi::queue_pop(this.add(THREADED_SOUND_MESSAGE_QUEUE_MESSAGES));
        ffi::mutex_unlock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
        ffi::init_threaded_sound_message(output, val);
        output
    }
}

// ThreadedSoundMessageQueue::Count
pub(crate) unsafe extern "C" fn threaded_sound_message_queue_count(this: Ptr) -> u64 {
    unsafe {
        let mut c: u64 = 0i32 as u64;
        ffi::mutex_lock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
        c = ffi::queue_size(this.add(THREADED_SOUND_MESSAGE_QUEUE_MESSAGES));
        ffi::mutex_unlock(this.add(THREADED_SOUND_MESSAGE_QUEUE_MUTEX));
        c
    }
}

// Config can enqueue volume changes before the audio worker starts.
// Construct the device on its owning thread first, then drain those changes
// in FIFO order together with any commands posted during device discovery.
unsafe fn open_sound() -> Ptr {
    unsafe {
        ffi::name_current_thread(c_text(c"Sound thread"));
        let preferred_device_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let preferred_device = preferred_device_storage.create(|dst| {
            ffi::threaded_sound_data_bridge_get_preferred_device(dst, ffi::global_tsdb());
        });
        let sound = ffi::new_sound(view::characters(preferred_device).first);

        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::threaded_sound_data_bridge_set_used_device(
                ffi::global_tsdb(),
                tmp.create(|dst| {
                    ffi::sound_get_used_device(dst, sound);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::threaded_sound_data_bridge_set_available_devices(
                ffi::global_tsdb(),
                tmp_2.create(|dst| {
                    ffi::sound_get_available_devices(dst, sound);
                }),
            );
        }

        sound
    }
}

fn threaded_sound_loop() {
    let _audio = crate::job::presentation(true);
    unsafe {
        let sound = open_sound();
        loop {
            let start_time = ffi::sdl_ts_get_ticks();
            while ffi::threaded_sound_message_queue_count(ffi::global_message_queue_in()) != 0 {
                let msg_storage =
                    std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
                let msg = msg_storage.create(|dst| {
                    ffi::threaded_sound_message_queue_pop(dst, ffi::global_message_queue_in());
                });

                match ffi::threaded_sound_message_get_type(msg) {
                    DISPOSE => {
                        ffi::sound_dispose(sound);
                        ffi::delete_sound(sound);
                        return;
                    }
                    IN_F_UPDATE_GAME_TIMESTEP => {
                        let mut f: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(msg, (&raw mut f).cast::<u8>(), 4u64);
                        ffi::sound_update_game_timestep(sound, f);
                    }
                    IN_F_UPDATE_GAME_TIMESCALE => {
                        let mut f_2: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut f_2).cast::<u8>(),
                            4u64,
                        );
                        ffi::sound_update_game_timescale(sound, f_2);
                    }
                    IN_F_SET_AIR_WHOOSH => {
                        let v_storage = std::pin::pin!(Storage::<8>::new(None));
                        let v = v_storage.zeroed();
                        ffi::threaded_sound_message_get_data(msg, v, 8u64);
                        ffi::sound_set_air_whoosh(
                            sound,
                            *v.cast::<f32>(),
                            *v.wrapping_add(4).cast::<f32>(),
                        );
                    }
                    IN_F_UPDATE_LISTENER => {
                        let v_2_storage = std::pin::pin!(Storage::<48>::new(None));
                        let v_2 = v_2_storage.create(|dst| crate::math::values::clear::<12>(dst));
                        ffi::threaded_sound_message_get_data(msg, v_2, 48u64);
                        {
                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::sound_update_listener(
                                sound,
                                crate::view::Components::<3>::load(tmp_4.create(|dst| {
                                    copy_bytes(v_2, dst, 12);
                                })),
                                crate::view::Components::<3>::load(tmp_5.create(|dst| {
                                    copy_bytes(v_2.wrapping_add(12), dst, 12);
                                })),
                                crate::view::Components::<3>::load(tmp_6.create(|dst| {
                                    copy_bytes(v_2.wrapping_add(24), dst, 12);
                                })),
                                crate::view::Components::<3>::load(tmp_7.create(|dst| {
                                    copy_bytes(v_2.wrapping_add(36), dst, 12);
                                })),
                            );
                        }
                    }
                    IN_F_PLAY => {
                        let mut v_3: Ptr = NULL;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_3).cast::<u8>(),
                            8u64,
                        );
                        let mut rsh: u64 = ffi::threaded_sound_message_get_real_handle(msg);
                        {
                            let tmp_8 = std::pin::pin!(Storage::<136>::new(Some(
                                ffi::drop_sound_play_info,
                            )));
                            ffi::sound_play(
                                sound,
                                (&raw mut rsh).cast::<u8>(),
                                tmp_8.create(|dst| {
                                    ffi::init_sound_play_info(dst, v_3);
                                }),
                            );
                        }
                        ffi::delete_sound_play_info(v_3);
                    }
                    IN_F_PLAY_GROUP => {
                        let mut v_4: Ptr = NULL;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_4).cast::<u8>(),
                            8u64,
                        );
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_play_group(
                                sound,
                                tmp_9.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_4,
                            );
                        }
                        ffi::delete_sound_group_play_info(v_4);
                    }
                    IN_R_CREATE_HANDLE => {
                        let mut wsh: u64 = 0u64;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut wsh).cast::<u8>(),
                            8u64,
                        );
                        let rsh_2: u64 = ffi::sound_create_handle(sound);
                        ffi::threaded_sound_data_bridge_set_handle(ffi::global_tsdb(), wsh, rsh_2);
                    }
                    IN_F_SET_POSITION => {
                        let v_5_storage = std::pin::pin!(Storage::<12>::new(None));
                        let v_5 = v_5_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        ffi::threaded_sound_message_get_data(msg, v_5.add(VEC3_ENTRIES), 12u64);
                        {
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_set_position(
                                sound,
                                tmp_10.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_5,
                            );
                        }
                    }
                    IN_F_TRANSLATE_POSITION => {
                        let v_6_storage = std::pin::pin!(Storage::<12>::new(None));
                        let v_6 = v_6_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        ffi::threaded_sound_message_get_data(msg, v_6.add(VEC3_ENTRIES), 12u64);
                        {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_translate_position(
                                sound,
                                tmp_11.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_6,
                            );
                        }
                    }
                    IN_F_SET_VELOCITY => {
                        let v_7_storage = std::pin::pin!(Storage::<12>::new(None));
                        let v_7 = v_7_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        ffi::threaded_sound_message_get_data(msg, v_7.add(VEC3_ENTRIES), 12u64);
                        {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_set_velocity(
                                sound,
                                tmp_12.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_7,
                            );
                        }
                    }
                    IN_F_SET_PITCH => {
                        let mut v_8: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_8).cast::<u8>(),
                            4u64,
                        );
                        {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_set_pitch(
                                sound,
                                tmp_13.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_8,
                            );
                        }
                    }
                    IN_F_SET_VOLUME => {
                        let mut v_9: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_9).cast::<u8>(),
                            4u64,
                        );
                        {
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_set_volume(
                                sound,
                                tmp_14.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_9,
                            );
                        }
                    }
                    IN_F_STOP => {
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::sound_stop(
                            sound,
                            tmp_15.put(ffi::threaded_sound_message_get_real_handle(msg)),
                        );
                    }
                    IN_F_ADD_MUSIC => {
                        let mut p: Ptr = NULL;
                        ffi::threaded_sound_message_get_data(msg, (&raw mut p).cast::<u8>(), 8u64);
                        ffi::sound_add_music(sound, p);
                        ffi::delete_path(p);
                    }
                    IN_F_REMOVE_MUSIC => {
                        let mut p_2: Ptr = NULL;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut p_2).cast::<u8>(),
                            8u64,
                        );
                        ffi::sound_remove_music(sound, p_2);
                        ffi::delete_path(p_2);
                    }
                    IN_F_QUEUE_SEGMENT => {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_queue_segment(
                            sound,
                            tmp_16.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_TRANSITION_TO_SEGMENT => {
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_transition_to_segment(
                            sound,
                            tmp_17.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_TRANSITION_TO_SONG => {
                        let tmp_18 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_transition_to_song(
                            sound,
                            tmp_18.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_SET_SEGMENT => {
                        let tmp_19 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_set_segment(
                            sound,
                            tmp_19.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_SET_LAYER_GAIN => {
                        let layer_name_storage = std::pin::pin!(Storage::<32>::new(None));
                        let layer_name = layer_name_storage.zeroed();
                        let mut layer_gain: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data_2(msg, layer_name, 0i32 as u64, 32u64);
                        ffi::threaded_sound_message_get_data_2(
                            msg,
                            (&raw mut layer_gain).cast::<u8>(),
                            32u64,
                            4u64,
                        );
                        {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::sound_set_layer_gain(
                                sound,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string(dst, layer_name);
                                }),
                                layer_gain,
                            );
                        }
                    }
                    IN_F_SET_SONG => {
                        let tmp_21 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_set_song(
                            sound,
                            tmp_21.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_ADD_AMBIENT_TRIANGLE => {
                        let tmp_22 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_add_ambient_triangle(
                            sound,
                            tmp_22.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_CLEAR => {
                        ffi::sound_clear(sound);
                    }
                    IN_F_CLEAR_TRANSIENT => {
                        ffi::sound_clear_transient(sound);
                    }
                    IN_F_SET_MUSIC_VOLUME => {
                        let mut v_10: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_10).cast::<u8>(),
                            4u64,
                        );
                        ffi::sound_set_music_volume(sound, v_10);
                    }
                    IN_F_SET_MASTER_VOLUME => {
                        let mut v_11: f32 = 0.0f32;
                        ffi::threaded_sound_message_get_data(
                            msg,
                            (&raw mut v_11).cast::<u8>(),
                            4u64,
                        );
                        ffi::sound_set_master_volume(sound, v_11);
                    }
                    IN_F_SET_OCCLUSION_POSITION => {
                        let v_12_storage = std::pin::pin!(Storage::<12>::new(None));
                        let v_12 = v_12_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        ffi::threaded_sound_message_get_data(msg, v_12, 12u64);
                        {
                            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::sound_set_occlusion_position(
                                sound,
                                tmp_23.put(ffi::threaded_sound_message_get_real_handle(msg)),
                                v_12,
                            );
                        }
                    }
                    IN_F_LOAD_SOUND_FILE => {
                        let tmp_24 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::sound_load_sound_file(
                            sound,
                            tmp_24.create(|dst| {
                                ffi::threaded_sound_message_get_string_data(dst, msg);
                            }),
                        );
                    }
                    IN_F_ENABLE_LAYERED_SOUNDTRACK_LIMITER => {
                        let mut d: u8 = 0u8;
                        ffi::threaded_sound_message_get_data(msg, (&raw mut d).cast::<u8>(), 1u64);
                        ffi::sound_enable_layered_soundtrack_limiter(sound, d != 0u8);
                    }
                    NONE => {
                        crate::logging::Line::new(INFO, b"__", b"threaded_sound_wrapper.cpp", 556)
                            .bytes(b"Got None. Invalid")
                            .newline();
                    }
                    other => {
                        crate::logging::Line::new(ERROR, b"__", b"threaded_sound_wrapper.cpp", 558)
                            .bytes(b"Unknown sound message ")
                            .number(other as i32)
                            .newline();
                    }
                }
            }
            ffi::sound_update(sound);
            publish_sound_state(sound);
            let duration = ffi::sdl_ts_get_ticks().wrapping_sub(start_time);
            if duration < 16 {
                std::thread::sleep(std::time::Duration::from_millis(u64::from(16 - duration)));
            } else {
                std::thread::yield_now();
            }
        }
    }
}

unsafe fn publish_sound_state(sound: Ptr) {
    unsafe {
        // Now we update the data from sound to a protected structure for some get functions.
        let sounds_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let sounds = sounds_storage.create(|dst| {
            ffi::threaded_sound_data_bridge_get_all_handles(dst, ffi::global_tsdb());
        });
        let sounds_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let sounds_it = sounds_it_storage.create(|dst| {
            ffi::map_begin(dst, sounds);
        });
        while {
            let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                sounds_it,
                tmp_30.create(|dst| {
                    ffi::map_end_2(dst, sounds);
                }),
            )
        } {
            {
                if *ffi::rb_tree_iterator_get(sounds_it)
                    .add(PAIR_SECOND)
                    .cast::<u64>()
                    != (0i32 as u64)
                {
                    if ffi::sound_is_handle_valid(
                        sound,
                        ffi::rb_tree_iterator_get(sounds_it).add(PAIR_SECOND),
                    ) {
                        {
                            let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::threaded_sound_data_bridge_set_position(
                                ffi::global_tsdb(),
                                *ffi::rb_tree_iterator_get(sounds_it)
                                    .add(PAIR_FIRST)
                                    .cast::<u64>(),
                                tmp_31.create(|dst| {
                                    ffi::sound_get_position(
                                        sound,
                                        ffi::rb_tree_iterator_get(sounds_it).add(PAIR_SECOND),
                                    )
                                    .store(dst);
                                }),
                            );
                        }
                    } else {
                        if *ffi::rb_tree_iterator_get(sounds_it)
                            .add(PAIR_SECOND)
                            .cast::<u64>()
                            != (0i32 as u64)
                        {
                            ffi::threaded_sound_data_bridge_remove_handle(
                                ffi::global_tsdb(),
                                *ffi::rb_tree_iterator_get(sounds_it)
                                    .add(PAIR_FIRST)
                                    .cast::<u64>(),
                            );
                        }
                    }
                }
            }
            {
                let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                tmp_29.create(|dst| {
                    ffi::rb_tree_iterator_next(dst, sounds_it, 0i32);
                });
            }
        }
        let sdc_storage = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
        let sdc = sdc_storage.create(|dst| {
            ffi::init_sound_data_copy(dst);
        });
        {
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                sdc.add(SOUND_DATA_COPY_CURRENT_SEGMENT),
                tmp_32.create(|dst| {
                    ffi::sound_get_segment(dst, sound);
                }),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                sdc.add(SOUND_DATA_COPY_CURRENT_SONG_NAME),
                tmp_33.create(|dst| {
                    ffi::sound_get_song_name(dst, sound);
                }),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                sdc.add(SOUND_DATA_COPY_CURRENT_SONG_TYPE),
                tmp_34.create(|dst| {
                    ffi::sound_get_song_type(dst, sound);
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::vector_assign(
                sdc.add(SOUND_DATA_COPY_CURRENT_LAYER_NAMES),
                tmp_35.create(|dst| {
                    ffi::sound_get_layer_names(dst, sound);
                }),
            );
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            ffi::map_assign_2(
                sdc.add(SOUND_DATA_COPY_CURRENT_LAYER_GAINS),
                tmp_36.create(|dst| {
                    ffi::sound_get_layer_gains(dst, sound);
                }),
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                sdc.add(SOUND_DATA_COPY_NEXT_SONG_NAME),
                tmp_37.create(|dst| {
                    ffi::sound_get_next_song_name(dst, sound);
                }),
            );
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                sdc.add(SOUND_DATA_COPY_NEXT_SONG_TYPE),
                tmp_38.create(|dst| {
                    ffi::sound_get_next_song_type(dst, sound);
                }),
            );
        }
        ffi::vector_assign_2(
            sdc.add(SOUND_DATA_COPY_AMBIENT_TRIANGLES),
            ffi::sound_get_ambient_triangles(sound),
        );
        let emitters_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let emitters = emitters_storage.create(|dst| {
            ffi::sound_get_active_sounds(dst, sound);
        });
        {
            let range3: Ptr = emitters;
            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin3 = begin3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range3).first);
            });
            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end3 = end3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range3).last);
            });
            while view::cursor(begin3) != view::cursor(end3) {
                {
                    let emitter: Ptr = view::cursor(begin3);
                    {
                        let ss_storage = std::pin::pin!(Storage::<140>::new(None));
                        let ss = ss_storage.create(|dst| {
                            ffi::init_sound_source_info(dst);
                        });
                        ffi::strscpy(
                            ss.add(SOUND_SOURCE_INFO_NAME),
                            view::characters(
                                (*emitter.cast::<Ptr>()).add(AUDIO_EMITTER_DISPLAY_NAME),
                            )
                            .first,
                            128u64,
                        );
                        {
                            let tmp_39 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_39.create(|dst| {
                                ffi::audio_emitter_get_position(dst, *emitter.cast::<Ptr>());
                            }))
                            .store(ss.add(SOUND_SOURCE_INFO_POS));
                        }
                        ffi::vector_push_back(sdc.add(SOUND_DATA_COPY_SOUND_SOURCE), ss);
                    }
                }
                view::advance_cursor(begin3, 8);
            }
        }
        ffi::threaded_sound_data_bridge_set_data(ffi::global_tsdb(), sdc);
    }
}

// ThreadedSound::ThreadedSound
pub(crate) unsafe extern "C" fn initialize_threaded_sound_threaded_sound(this: Ptr) {
    unsafe {
        ffi::init_thread(this.add(THREADED_SOUND_THREAD));
        *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = false;
    }
}

// ThreadedSound::Initialize
pub(crate) unsafe extern "C" fn threaded_sound_initialize(this: Ptr, preferred_device: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::threaded_sound_data_bridge_set_preferred_device(
                ffi::global_tsdb(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, preferred_device);
                }),
            );
        }

        if crate::workers::AUDIO.start(threaded_sound_loop) {
            *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = true;
        }
    }
}

// ThreadedSound::~ThreadedSound
pub(crate) unsafe extern "C" fn destroy_threaded_sound_threaded_sound(this: Ptr) {
    unsafe {
        ffi::threaded_sound_dispose(this);
    }
}

// ThreadedSound::Update

// Because this function is called every frame, it's a perfect candidate for
// dealing with return messages from the sound system into the main program thread.
pub(crate) unsafe extern "C" fn threaded_sound_update(_this: Ptr) {
    {}
}

// ThreadedSound::UpdateGameTimestep
pub(crate) unsafe extern "C" fn threaded_sound_update_game_timestep(_this: Ptr, mut timestep: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_UPDATE_GAME_TIMESTEP);
        });
        ffi::threaded_sound_message_set_data(tsm, (&raw mut timestep).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::UpdateGameTimescale
pub(crate) unsafe extern "C" fn threaded_sound_update_game_timescale(
    _this: Ptr,
    mut time_scale: f32,
) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_UPDATE_GAME_TIMESCALE);
        });
        ffi::threaded_sound_message_set_data(tsm, (&raw mut time_scale).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::setAirWhoosh
pub(crate) unsafe extern "C" fn threaded_sound_set_air_whoosh(_this: Ptr, amount: f32, pitch: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_AIR_WHOOSH);
        });
        let f_storage = std::pin::pin!(Storage::<8>::new(None));
        let f = f_storage.zeroed();
        *f.cast::<f32>() = amount;
        *f.wrapping_add(4).cast::<f32>() = pitch;
        ffi::threaded_sound_message_set_data(tsm, f, 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::updateListener
pub(crate) unsafe extern "C" fn threaded_sound_update_listener(
    _this: Ptr,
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
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_UPDATE_LISTENER);
        });
        let v_storage = std::pin::pin!(Storage::<48>::new(None));
        let v = v_storage.create(|dst| crate::math::values::clear::<12>(dst));
        view::Components::<3>::load(pos).store(v);
        view::Components::<3>::load(vel).store(v.wrapping_add(12));
        view::Components::<3>::load(facing).store(v.wrapping_add(24));
        view::Components::<3>::load(up).store(v.wrapping_add(36));
        ffi::threaded_sound_message_set_data(tsm, v, 48u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::CreateHandle
pub(crate) unsafe extern "C" fn threaded_sound_create_handle(_this: Ptr, ident: Ptr) -> u64 {
    unsafe {
        let mut wsh: u64 =
            ffi::threaded_sound_data_bridge_create_wrapper_handle(ffi::global_tsdb());
        ffi::threaded_sound_data_bridge_set_identifier(ffi::global_tsdb(), wsh, ident);
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_R_CREATE_HANDLE);
        });
        ffi::threaded_sound_message_set_data(tsm, (&raw mut wsh).cast::<u8>(), 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
        wsh
    }
}

// ThreadedSound::Play
pub(crate) unsafe extern "C" fn threaded_sound_play(_this: Ptr, handle: Ptr, spi: Ptr) {
    unsafe {
        ffi::threaded_sound_data_bridge_set_values(
            ffi::global_tsdb(),
            *handle.cast::<u64>(),
            view::characters(spi.add(SOUND_PLAY_INFO_PATH)).first,
            c_text(c"Play"),
        );
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_PLAY);
        });
        let mut v: Ptr = ffi::new_sound_play_info(spi);
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, (&raw mut v).cast::<u8>(), 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::PlayGroup
pub(crate) unsafe extern "C" fn threaded_sound_play_group(_this: Ptr, handle: Ptr, sgpi: Ptr) {
    unsafe {
        ffi::threaded_sound_data_bridge_set_values(
            ffi::global_tsdb(),
            *handle.cast::<u64>(),
            view::characters(ffi::sound_group_play_info_get_path(sgpi)).first,
            c_text(c"Group"),
        );
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_PLAY_GROUP);
        });
        let mut v: Ptr = NULL;
        v = ffi::new_sound_group_play_info(sgpi);
        *v.add(SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>() =
            *sgpi.add(SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK).cast::<u32>();
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, (&raw mut v).cast::<u8>(), 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::GetName
pub(crate) unsafe extern "C" fn threaded_sound_get_name(
    output: Ptr,
    _this: Ptr,
    handle: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<60>::new(None));
            ffi::init_basic_string(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_handle_data(
                        dst,
                        ffi::global_tsdb(),
                        *handle.cast::<u64>(),
                    );
                }))
                .add(SOUND_INSTANCE_DATA_COPY_NAME),
            );
            output
        }
    }
}

// ThreadedSound::GetType
pub(crate) unsafe extern "C" fn threaded_sound_get_type(
    output: Ptr,
    _this: Ptr,
    handle: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<60>::new(None));
            ffi::init_basic_string(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_handle_data(
                        dst,
                        ffi::global_tsdb(),
                        *handle.cast::<u64>(),
                    );
                }))
                .add(SOUND_INSTANCE_DATA_COPY_TYPE),
            );
            output
        }
    }
}

// ThreadedSound::GetID
pub(crate) unsafe extern "C" fn threaded_sound_get_id(output: Ptr, _this: Ptr, handle: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<60>::new(None));
            ffi::init_basic_string(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_handle_data(
                        dst,
                        ffi::global_tsdb(),
                        *handle.cast::<u64>(),
                    );
                }))
                .add(SOUND_INSTANCE_DATA_COPY_ID),
            );
            output
        }
    }
}

// ThreadedSound::SetPosition
pub(crate) unsafe extern "C" fn threaded_sound_set_position(_this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_POSITION);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, new_pos.add(VEC3_ENTRIES), 12u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::TranslatePosition
pub(crate) unsafe extern "C" fn threaded_sound_translate_position(
    _this: Ptr,
    handle: Ptr,
    trans: Ptr,
) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_TRANSLATE_POSITION);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, trans.add(VEC3_ENTRIES), 12u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetVelocity
pub(crate) unsafe extern "C" fn threaded_sound_set_velocity(_this: Ptr, handle: Ptr, new_vel: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_VELOCITY);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, new_vel.add(VEC3_ENTRIES), 12u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetPitch
pub(crate) unsafe extern "C" fn threaded_sound_set_pitch(_this: Ptr, handle: Ptr, mut pitch: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_PITCH);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, (&raw mut pitch).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetVolume
pub(crate) unsafe extern "C" fn threaded_sound_set_volume(
    _this: Ptr,
    handle: Ptr,
    mut volume: f32,
) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_VOLUME);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, (&raw mut volume).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::Stop
pub(crate) unsafe extern "C" fn threaded_sound_stop(_this: Ptr, handle: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_STOP);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::IsHandleValid
pub(crate) unsafe extern "C" fn threaded_sound_is_handle_valid(_this: Ptr, handle: Ptr) -> bool {
    unsafe {
        ffi::threaded_sound_data_bridge_is_handle_valid(ffi::global_tsdb(), *handle.cast::<u64>())
    }
}

// ThreadedSound::AddMusic
pub(crate) unsafe extern "C" fn threaded_sound_add_music(_this: Ptr, path: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_ADD_MUSIC);
        });
        let mut p: Ptr = ffi::new_path(path);
        ffi::threaded_sound_message_set_data(tsm, (&raw mut p).cast::<u8>(), 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::RemoveMusic
pub(crate) unsafe extern "C" fn threaded_sound_remove_music(_this: Ptr, path: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_REMOVE_MUSIC);
        });
        let mut p: Ptr = ffi::new_path(path);
        ffi::threaded_sound_message_set_data(tsm, (&raw mut p).cast::<u8>(), 8u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::QueueSegment
pub(crate) unsafe extern "C" fn threaded_sound_queue_segment(_this: Ptr, string: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_QUEUE_SEGMENT);
        });
        ffi::threaded_sound_message_set_string_data(tsm, string);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::TransitionToSegment
pub(crate) unsafe extern "C" fn threaded_sound_transition_to_segment(_this: Ptr, string: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_TRANSITION_TO_SEGMENT);
        });
        ffi::threaded_sound_message_set_string_data(tsm, string);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::TransitionToSong
pub(crate) unsafe extern "C" fn threaded_sound_transition_to_song(_this: Ptr, string: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_TRANSITION_TO_SONG);
        });
        ffi::threaded_sound_message_set_string_data(tsm, string);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetSegment
pub(crate) unsafe extern "C" fn threaded_sound_set_segment(_this: Ptr, string: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_SEGMENT);
        });
        ffi::threaded_sound_message_set_string_data(tsm, string);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetLayerGain
pub(crate) unsafe extern "C" fn threaded_sound_set_layer_gain(_this: Ptr, string: Ptr, mut v: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_LAYER_GAIN);
        });
        let str_value_storage = std::pin::pin!(Storage::<32>::new(None));
        let str_value = str_value_storage.zeroed();
        ffi::strscpy(str_value, view::characters(string).first, 32u64);
        ffi::threaded_sound_message_set_data_2(tsm, str_value, 0i32 as u64, 32u64);
        ffi::threaded_sound_message_set_data_2(tsm, (&raw mut v).cast::<u8>(), 32u64, 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetSong
pub(crate) unsafe extern "C" fn threaded_sound_set_song(_this: Ptr, string: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_SONG);
        });
        ffi::threaded_sound_message_set_string_data(tsm, string);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::GetSegment
pub(crate) unsafe extern "C" fn threaded_sound_get_segment(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_basic_string_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_SEGMENT),
            );
            output
        }
    }
}

// ThreadedSound::GetLayerNames
pub(crate) unsafe extern "C" fn threaded_sound_get_layer_names(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_vector_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_LAYER_NAMES),
            );
            output
        }
    }
}

// ThreadedSound::GetLayerGains
pub(crate) unsafe extern "C" fn threaded_sound_get_layer_gains(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_map_4(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_LAYER_GAINS),
            );
            output
        }
    }
}

// ThreadedSound::GetLayerGain
pub(crate) unsafe extern "C" fn threaded_sound_get_layer_gain(_this: Ptr, layer: Ptr) -> f32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            *(ffi::map_at_3(
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_LAYER_GAINS),
                layer,
            ))
            .cast::<f32>()
        }
    }
}

// ThreadedSound::GetSongName
pub(crate) unsafe extern "C" fn threaded_sound_get_song_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_basic_string_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_SONG_NAME),
            );
            output
        }
    }
}

// ThreadedSound::GetSongType
pub(crate) unsafe extern "C" fn threaded_sound_get_song_type(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_basic_string_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_CURRENT_SONG_TYPE),
            );
            output
        }
    }
}

// ThreadedSound::GetNextSongName
pub(crate) unsafe extern "C" fn threaded_sound_get_next_song_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_basic_string_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_NEXT_SONG_NAME),
            );
            output
        }
    }
}

// ThreadedSound::GetNextSongType
pub(crate) unsafe extern "C" fn threaded_sound_get_next_song_type(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            ffi::init_basic_string_2(
                output,
                (tmp.create(|dst| {
                    ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                }))
                .add(SOUND_DATA_COPY_NEXT_SONG_TYPE),
            );
            output
        }
    }
}

// ThreadedSound::AddAmbientTriangle
pub(crate) unsafe extern "C" fn threaded_sound_add_ambient_triangle(_this: Ptr, path: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_ADD_AMBIENT_TRIANGLE);
        });
        ffi::threaded_sound_message_set_string_data(tsm, path);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::GetAmbientTriangles
pub(crate) unsafe extern "C" fn threaded_sound_get_ambient_triangles(
    output: Ptr,
    _this: Ptr,
) -> Ptr {
    unsafe {
        let d_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let d = {
            let tmp = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
            d_storage.create(|dst| {
                ffi::init_vector_3(
                    dst,
                    (tmp.create(|dst| {
                        ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
                    }))
                    .add(SOUND_DATA_COPY_AMBIENT_TRIANGLES),
                );
            })
        };
        ffi::init_vector_3(output, d);
        output
    }
}

// ThreadedSound::ClearTransient
pub(crate) unsafe extern "C" fn threaded_sound_clear_transient(_this: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_CLEAR_TRANSIENT);
        });
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::Dispose
pub(crate) unsafe extern "C" fn threaded_sound_dispose(this: Ptr) {
    unsafe {
        if *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() {
            let tsm_storage =
                std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
            let tsm = tsm_storage.create(|dst| {
                ffi::init_threaded_sound_message_2(dst, DISPOSE);
            });
            ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
            crate::workers::AUDIO.join();
            *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = false;
        }
    }
}

// ThreadedSound::SetMusicVolume
pub(crate) unsafe extern "C" fn threaded_sound_set_music_volume(_this: Ptr, mut val: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_MUSIC_VOLUME);
        });
        ffi::threaded_sound_message_set_data(tsm, (&raw mut val).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetMasterVolume
pub(crate) unsafe extern "C" fn threaded_sound_set_master_volume(_this: Ptr, mut val: f32) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_MASTER_VOLUME);
        });
        ffi::threaded_sound_message_set_data(tsm, (&raw mut val).cast::<u8>(), 4u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::SetOcclusionPosition
pub(crate) unsafe extern "C" fn threaded_sound_set_occlusion_position(
    _this: Ptr,
    handle: Ptr,
    new_pos: Ptr,
) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_SET_OCCLUSION_POSITION);
        });
        ffi::threaded_sound_message_set_handle(tsm, *handle.cast::<u64>());
        ffi::threaded_sound_message_set_data(tsm, new_pos, 12u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::LoadSoundFile
pub(crate) unsafe extern "C" fn threaded_sound_load_sound_file(_this: Ptr, path: Ptr) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_LOAD_SOUND_FILE);
        });
        ffi::threaded_sound_message_set_string_data(tsm, path);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

// ThreadedSound::GetCurrentSoundSources
pub(crate) unsafe extern "C" fn threaded_sound_get_current_sound_sources(
    output: Ptr,
    _this: Ptr,
) -> Ptr {
    unsafe {
        let sdc_storage = std::pin::pin!(Storage::<280>::new(Some(ffi::drop_sound_data_copy)));
        let sdc = sdc_storage.create(|dst| {
            ffi::threaded_sound_data_bridge_get_data(dst, ffi::global_tsdb());
        });
        ffi::init_vector_4(output, sdc.add(SOUND_DATA_COPY_SOUND_SOURCE));
        output
    }
}

// ThreadedSound::GetSoundHandleCount
pub(crate) unsafe extern "C" fn threaded_sound_get_sound_handle_count(_this: Ptr) -> u64 {
    unsafe { ffi::threaded_sound_data_bridge_get_sound_handle_count(ffi::global_tsdb()) }
}

// ThreadedSound::GetSoundInstanceCount
pub(crate) unsafe extern "C" fn threaded_sound_get_sound_instance_count(_this: Ptr) -> u64 {
    unsafe { ffi::threaded_sound_data_bridge_get_sound_instance_count(ffi::global_tsdb()) }
}

// ThreadedSound::GetAllHandles
pub(crate) unsafe extern "C" fn threaded_sound_get_all_handles(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::threaded_sound_data_bridge_get_all_handles(output, ffi::global_tsdb());
        output
    }
}

// ThreadedSound::GetUsedDevice
pub(crate) unsafe extern "C" fn threaded_sound_get_used_device(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::threaded_sound_data_bridge_get_used_device(output, ffi::global_tsdb());
        output
    }
}

// ThreadedSound::GetAvailableDevices
pub(crate) unsafe extern "C" fn threaded_sound_get_available_devices(
    output: Ptr,
    _this: Ptr,
) -> Ptr {
    unsafe {
        ffi::threaded_sound_data_bridge_get_available_devices(output, ffi::global_tsdb());
        output
    }
}

// ThreadedSound::EnableLayeredSoundtrackLimiter
pub(crate) unsafe extern "C" fn threaded_sound_enable_layered_soundtrack_limiter(
    _this: Ptr,
    val: bool,
) {
    unsafe {
        let tsm_storage =
            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_threaded_sound_message)));
        let tsm = tsm_storage.create(|dst| {
            ffi::init_threaded_sound_message_2(dst, IN_F_ENABLE_LAYERED_SOUNDTRACK_LIMITER);
        });
        let mut d: u8 = (if val { 1i32 } else { 0i32 }) as u8;
        ffi::threaded_sound_message_set_data(tsm, (&raw mut d).cast::<u8>(), 1u64);
        ffi::threaded_sound_message_queue_queue(ffi::global_message_queue_in(), tsm);
    }
}

unsafe fn copy_path(path: Ptr) -> Ptr {
    unsafe {
        let destination = view::allocations::new_scalar::<4108>();
        destination.copy_from_nonoverlapping(path, 4108);
        destination
    }
}
