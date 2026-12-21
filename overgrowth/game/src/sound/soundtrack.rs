//! Sound/soundtrack from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: soundtrack.cpp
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
#[path = "bindings/soundtrack.rs"]
mod ffi;
pub(crate) mod player;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, copy_bytes, view};

const PLAYED_INTERFACE_OWNER: usize = 8;
const PLAYED_SONG_INTERFACE_SONG: usize = 16;
const SONG_NAME: usize = 0;
const SONG_TYPE: usize = 64;
const PLAYED_SEGMENT_OVERLAPPED_TRANSITION: usize = 320;
const PLAYED_SEGMENT_STARTED: usize = 321;
const PLAYED_SEGMENT_SEGMENT: usize = 32;
const SEGMENT_PATH: usize = 32;
const PLAYED_SEGMENT_DATA: usize = 16;
const BUFFER_SEGMENT_CHANNELS: usize = 8;
const BUFFER_SEGMENT_SAMPLE_RATE: usize = 0;
const BUFFER_SEGMENT_DATA_SIZE: usize = 16;
const BUFFER_SEGMENT_BUF: usize = 28;
const BUFFER_SEGMENT_ERROR_CODE: usize = 24;
const SEGMENT_NAME: usize = 0;
const PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT: usize = 416;
const PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE: usize = 744;
const PLAYED_SEGMENTED_SONG_MIXER: usize = 824;
const HIGH_RES_BUFFER_SEGMENT_DATA_SIZE: usize = 16;
const PLAYED_SINGLE_SONG_STARTED: usize = 432;
const PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP: usize = 436;
const PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND: usize = 440;
const PLAYED_SINGLE_SONG_TARGET_GAIN: usize = 444;
const PLAYED_SINGLE_SONG_FROM_GAIN: usize = 448;
const PLAYED_SINGLE_SONG_CURRENT_GAIN: usize = 452;
const SONG_FILE_PATH: usize = 96;
const PLAYED_SINGLE_SONG_DATA: usize = 416;
const PLAYED_LAYERED_SONG_PCM_COUNT: usize = 440;
const PLAYED_LAYERED_SONG_PCM_POS: usize = 448;
const PLAYED_LAYERED_SONG_SAMPLE_RATE: usize = 456;
const PLAYED_LAYERED_SONG_CHANNELS: usize = 460;
const SONG_SONGREFS: usize = 376;
const SONG_REF_NAME: usize = 0;
const PLAYED_LAYERED_SONG_SUBSONGS: usize = 416;
const HIGH_RES_BUFFER_SEGMENT_BUF: usize = 28;
const HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE: usize = 0;
const HIGH_RES_BUFFER_SEGMENT_CHANNELS: usize = 8;
const TRANSITION_PLAYER_PLAYING: usize = 64;
const TRANSITION_PLAYER_SONG_QUEUE: usize = 104;
const TRANSITION_PLAYER_CURRENT_SONG: usize = 88;
const TRANSITION_PLAYER_MIXER: usize = 72;
const TRANSITION_PLAYER_STORED_PCM_POS: usize = 16;
const PAIR_SECOND: usize = 32;
const SONG_SEGMENTS: usize = 352;
const SOUNDTRACK_TRANSITION_PLAYER: usize = 65728;
const SOUNDTRACK_MUSIC: usize = 64;
const PAIR_SECOND_2: usize = 32;
const MUSIC_SONGS: usize = 0;
const SOUNDTRACK_CURRENT_VOLUME_STEP: usize = 65912;
const SOUNDTRACK_VOLUME_START: usize = 65920;
const SOUNDTRACK_VOLUME_TARGET: usize = 65924;
const SOUNDTRACK_VOLUME_CHANGE_PER_SECOND: usize = 65916;
const SOUNDTRACK_LIMITER: usize = 112;
const MUSIC_XML_PARSER_MUSIC: usize = 8;
const PAIR_FIRST: usize = 0;
const K_ANY_PATH: u32 = 31u32;
const ERROR: u32 = 16u32;
const INFO: u32 = 4u32;
const FATAL: u32 = 32u32;
const WARNING: u32 = 8u32;

// ToHighResBufferSegment
pub(crate) unsafe extern "C" fn to_high_res_buffer_segment(out_value: Ptr, in_value: Ptr) {
    unsafe {
        ffi::lich_audio_widen(out_value, in_value);
    }
}

// ToBufferSegment
pub(crate) unsafe extern "C" fn to_buffer_segment(out_value: Ptr, in_value: Ptr) {
    unsafe {
        ffi::lich_audio_narrow(out_value, in_value);
    }
}

// PlayedInterface::PlayedInterface
pub(crate) unsafe extern "C" fn initialize_played_interface_played_interface(
    this: Ptr,
    owner: Ptr,
) {
    unsafe {
        *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>() = owner;
    }
}

// PlayedSongInterface::GetSongName
pub(crate) unsafe extern "C" fn played_song_interface_get_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_NAME));
        output
    }
}

// PlayedSongInterface::GetSongType
pub(crate) unsafe extern "C" fn played_song_interface_get_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_TYPE));
        output
    }
}

// PlayedSongInterface::GetSong
pub(crate) unsafe extern "C" fn played_song_interface_get_song(this: Ptr) -> Ptr {
    unsafe { this.add(PLAYED_SONG_INTERFACE_SONG) }
}

// Soundtrack::PlayedSegment::PlayedSegment
pub(crate) unsafe extern "C" fn initialize_played_segment_played_segment(this: Ptr, _owner: Ptr) {
    unsafe {
        *this
            .add(PLAYED_SEGMENT_OVERLAPPED_TRANSITION)
            .cast::<bool>() = false;
        *this.add(PLAYED_SEGMENT_STARTED).cast::<bool>() = false;
    }
}

// Soundtrack::PlayedSegment::PlayedSegment
pub(crate) unsafe extern "C" fn initialize_played_segment_played_segment_2(
    this: Ptr,
    _owner: Ptr,
    _segment: Ptr,
    overlapped_transition: bool,
) {
    unsafe {
        *this
            .add(PLAYED_SEGMENT_OVERLAPPED_TRANSITION)
            .cast::<bool>() = overlapped_transition;
        *this.add(PLAYED_SEGMENT_STARTED).cast::<bool>() = false;
        if ffi::strlen(this.add(PLAYED_SEGMENT_SEGMENT).add(SEGMENT_PATH)) > (0i32 as u64) {
            let p_storage = std::pin::pin!(Storage::<4108>::new(None));
            let p = p_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    this.add(PLAYED_SEGMENT_SEGMENT).add(SEGMENT_PATH),
                    K_ANY_PATH as i32,
                );
            });
            if ffi::path_is_valid(p) {
                {
                    let tmp = std::pin::pin!(Storage::<4108>::new(None));
                    let tmp_2 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::reference_counter_assign(
                        this.add(PLAYED_SEGMENT_DATA),
                        tmp_2.create(|dst| {
                            ffi::init_reference_counter(
                                dst,
                                ffi::new_ogg_loader(tmp.create(|dst| {
                                    copy_bytes(p, dst, 4108);
                                })),
                            );
                        }),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 85)
                        .bytes(b"Segment ")
                        .detail(
                            crate::logging::music::segment,
                            this.add(PLAYED_SEGMENT_SEGMENT),
                        )
                        .bytes(b" doesn't refer to a valid resource")
                        .newline();
                }
            }
        }
    }
}

// Soundtrack::PlayedSegment::update
pub(crate) unsafe extern "C" fn played_segment_update(this: Ptr, out_value: Ptr) {
    unsafe {
        let mut result_2: i32 = 1i32;
        let buffer_storage = std::pin::pin!(Storage::<16416>::new(None));
        let buffer = buffer_storage.create(|dst| {
            ffi::init_buffer_segment(dst);
        });
        *buffer.add(BUFFER_SEGMENT_CHANNELS).cast::<u64>() = ffi::base_loader_get_channels(
            ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)),
        );
        *buffer.add(BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>() = ffi::base_loader_get_sample_rate(
            ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)),
        ) as u64;
        while (result_2 > 0i32) && (*buffer.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() < 16384u64)
        {
            result_2 = ffi::base_loader_stream_buffer_int16(
                ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)),
                buffer
                    .add(BUFFER_SEGMENT_BUF)
                    .wrapping_offset(*buffer.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() as isize),
                16384u64.wrapping_sub(*buffer.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>()) as i32,
            );
            if result_2 > 0i32 {
                {
                    let place = buffer.add(BUFFER_SEGMENT_DATA_SIZE);
                    *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(result_2 as u64);
                };
            } else {
                if result_2 < 0i32 {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 104)
                            .bytes(b"Got error from underlying stream_buffer_int16 call")
                            .newline();
                    }
                    *buffer.add(BUFFER_SEGMENT_ERROR_CODE).cast::<i32>() = result_2;
                }
            }
        }
        ffi::to_high_res_buffer_segment(out_value, buffer);
    }
}

// Soundtrack::PlayedSegment::GetSegment
pub(crate) unsafe extern "C" fn played_segment_get_segment(this: Ptr) -> Ptr {
    unsafe { this.add(PLAYED_SEGMENT_SEGMENT) }
}

// Soundtrack::PlayedSegment::IsAtEnd
pub(crate) unsafe extern "C" fn played_segment_is_at_end(this: Ptr) -> bool {
    unsafe { ffi::base_loader_is_at_end(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA))) }
}

// Soundtrack::PlayedSegment::Rewind
pub(crate) unsafe extern "C" fn played_segment_rewind(this: Ptr) {
    unsafe {
        ffi::base_loader_rewind(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)));
    }
}

// Soundtrack::PlayedSegment::GetPCMPos
pub(crate) unsafe extern "C" fn played_segment_get_pcm_pos(this: Ptr) -> i64 {
    unsafe {
        ffi::base_loader_get_pcm_pos(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)))
    }
}

// Soundtrack::PlayedSegment::SetPCMPos
pub(crate) unsafe extern "C" fn played_segment_set_pcm_pos(this: Ptr, pos: i64) {
    unsafe {
        ffi::base_loader_set_pcm_pos(
            ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)),
            pos,
        );
    }
}

// Soundtrack::PlayedSegment::GetPCMCount
pub(crate) unsafe extern "C" fn played_segment_get_pcm_count(this: Ptr) -> i64 {
    unsafe {
        ffi::base_loader_get_sample_count(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)))
            as i64
    }
}

// Soundtrack::PlayedSegment::SampleRate
pub(crate) unsafe extern "C" fn played_segment_sample_rate(this: Ptr) -> i32 {
    unsafe {
        ffi::base_loader_get_sample_rate(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)))
    }
}

// Soundtrack::PlayedSegment::Channels
pub(crate) unsafe extern "C" fn played_segment_channels(this: Ptr) -> i32 {
    unsafe {
        ffi::base_loader_get_channels(ffi::reference_counter_get(this.add(PLAYED_SEGMENT_DATA)))
            as i32
    }
}

// Soundtrack::PlayedSegment::GetSegmentName
pub(crate) unsafe extern "C" fn played_segment_get_segment_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, this.add(PLAYED_SEGMENT_SEGMENT).add(SEGMENT_NAME));
        output
    }
}

// Soundtrack::PlayedSegmentedSong::SetGain
pub(crate) unsafe extern "C" fn played_segmented_song_set_gain(_this: Ptr, _v: f32) {
    {}
}

// Soundtrack::PlayedSegmentedSong::GetGain
pub(crate) unsafe extern "C" fn played_segmented_song_get_gain(_this: Ptr) -> f32 {
    1.0f32
}

// Soundtrack::PlayedSegmentedSong::update
pub(crate) unsafe extern "C" fn played_segmented_song_update(this: Ptr, buffer: Ptr) {
    unsafe {
        // If we _just_ started playing this song, set position of segment to be what it was last this song played.
        if (*this
            .add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)
            .add(PLAYED_SEGMENT_STARTED)
            .cast::<bool>() as i32)
            == (false as i32)
        {
            *this
                .add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)
                .add(PLAYED_SEGMENT_STARTED)
                .cast::<bool>() = true;
        }
        // Aligned transition is a quick transition where the next song is set to the same raw position
        // And we mix together the two buffers.
        if (ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (0i32 as u64))
            && *((ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)))
                .add(PLAYED_SEGMENT_OVERLAPPED_TRANSITION))
            .cast::<bool>()
        {
            let mut first_storage = Box::pin(Storage::<32800>::new(None));
            let first_storage = first_storage.as_mut();
            let first = first_storage.create(|dst| {
                ffi::init_high_res_buffer_segment(dst);
            });
            let mut second_storage = Box::pin(Storage::<32800>::new(None));
            let second_storage = second_storage.as_mut();
            let second = second_storage.create(|dst| {
                ffi::init_high_res_buffer_segment(dst);
            });
            if (*((ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)))
                .add(PLAYED_SEGMENT_STARTED))
            .cast::<bool>() as i32)
                == (false as i32)
            {
                let pos: i64 = ffi::played_segment_get_pcm_pos(
                    this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
                );
                ffi::played_segment_set_pcm_pos(
                    ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)),
                    pos,
                );
                *((ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)))
                    .add(PLAYED_SEGMENT_STARTED))
                .cast::<bool>() = true;
                ffi::transition_mixer_reset(this.add(PLAYED_SEGMENTED_SONG_MIXER));
            }
            ffi::played_segment_update(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT), first);
            ffi::played_segment_update(
                ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)),
                second,
            );
            if ffi::played_segment_is_at_end(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT))
                || ffi::played_segment_is_at_end(ffi::deque_front(
                    this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                ))
            {
                ffi::played_segment_rewind(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT));
                ffi::played_segment_rewind(ffi::deque_front(
                    this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                ));
            }
            // If we're done transitioning, go to next.
            if ffi::transition_mixer_step(
                this.add(PLAYED_SEGMENTED_SONG_MIXER),
                buffer,
                first,
                second,
            ) {
                ffi::played_segment_assign(
                    this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
                    ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)),
                );
                ffi::deque_pop_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
            }
        } else {
            ffi::played_segment_update(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT), buffer);
            if ffi::played_segment_is_at_end(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)) {
                if ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (0i32 as u64) {
                    ffi::played_segment_assign(
                        this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
                        ffi::deque_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)),
                    );
                    ffi::deque_pop_front(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
                } else {
                    ffi::played_segment_rewind(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT));
                }
            }
        }
        if *buffer.add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() == (0i32 as u64) {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 212)
                    .bytes(b"Buffer empty in PlayedSegmentedSong")
                    .newline();
            }
        }
    }
}

// Soundtrack::PlayedSegmentedSong::QueueSegment
pub(crate) unsafe extern "C" fn played_segmented_song_queue_segment(
    this: Ptr,
    next_seg: Ptr,
) -> bool {
    unsafe {
        if (ffi::deque_empty(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE))
            && different_segment(
                ffi::played_segment_get_segment(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)),
                next_seg,
            ))
            || ((ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (0i32 as u64))
                && different_segment(
                    ffi::played_segment_get_segment(ffi::deque_back(
                        this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                    )),
                    next_seg,
                ))
        {
            {
                crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 218)
                    .bytes(b"Queueing segment ")
                    .detail(crate::logging::music::segment, next_seg)
                    .newline();
            }
            while ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (1i32 as u64) {
                ffi::deque_pop_back(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<328>::new(Some(ffi::drop_played_segment)));
                ffi::deque_push_back(
                    this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                    tmp_2.create(|dst| {
                        ffi::init_played_segment(
                            dst,
                            *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                            next_seg,
                            false,
                        );
                    }),
                );
            }
            return true;
        } else {
            return false;
        }
        false
    }
}

// Soundtrack::PlayedSegmentedSong::TransitionIntoSegment
pub(crate) unsafe extern "C" fn played_segmented_song_transition_into_segment(
    this: Ptr,
    new_seg: Ptr,
) -> bool {
    unsafe {
        if (ffi::deque_empty(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE))
            && different_segment(
                ffi::played_segment_get_segment(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)),
                new_seg,
            ))
            || ((ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (0i32 as u64))
                && different_segment(
                    ffi::played_segment_get_segment(ffi::deque_back(
                        this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                    )),
                    new_seg,
                ))
        {
            {
                crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 235)
                    .bytes(b"Transitioning into segment ")
                    .detail(crate::logging::music::segment, new_seg)
                    .newline();
            }
            while ffi::deque_size(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE)) > (1i32 as u64) {
                ffi::deque_pop_back(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<328>::new(Some(ffi::drop_played_segment)));
                ffi::deque_push_back(
                    this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE),
                    tmp_2.create(|dst| {
                        ffi::init_played_segment(
                            dst,
                            *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                            new_seg,
                            true,
                        );
                    }),
                );
            }
            true
        } else {
            false
        }
    }
}

// Soundtrack::PlayedSegmentedSong::SetSegment
pub(crate) unsafe extern "C" fn played_segmented_song_set_segment(
    this: Ptr,
    next_seg: Ptr,
) -> bool {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 249)
                .bytes(b"Setting segment ")
                .detail(crate::logging::music::segment, next_seg)
                .newline();
        }
        ffi::deque_clear(this.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
        {
            let tmp_2 = std::pin::pin!(Storage::<328>::new(Some(ffi::drop_played_segment)));
            ffi::played_segment_assign(
                this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
                tmp_2.create(|dst| {
                    ffi::init_played_segment(
                        dst,
                        *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                        next_seg,
                        false,
                    );
                }),
            );
        }
        true
    }
}

// Soundtrack::PlayedSegmentedSong::GetSegmentName
pub(crate) unsafe extern "C" fn played_segmented_song_get_segment_name(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        ffi::played_segment_get_segment_name(
            output,
            this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
        );
        output
    }
}

// Soundtrack::PlayedSegmentedSong::SampleRate
pub(crate) unsafe extern "C" fn played_segmented_song_sample_rate(this: Ptr) -> i32 {
    unsafe { ffi::played_segment_sample_rate(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)) }
}

// Soundtrack::PlayedSegmentedSong::Channels
pub(crate) unsafe extern "C" fn played_segmented_song_channels(this: Ptr) -> i32 {
    unsafe { ffi::played_segment_channels(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)) }
}

// Soundtrack::PlayedSegmentedSong::Rewind
pub(crate) unsafe extern "C" fn played_segmented_song_rewind(_this: Ptr) {
    {}
}

// Soundtrack::PlayedSegmentedSong::IsAtEnd
pub(crate) unsafe extern "C" fn played_segmented_song_is_at_end(_this: Ptr) -> bool {
    false
}

// Soundtrack::PlayedSegmentedSong::SetPCMPos
pub(crate) unsafe extern "C" fn played_segmented_song_set_pcm_pos(this: Ptr, c: i64) {
    unsafe {
        ffi::played_segment_set_pcm_pos(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT), c);
    }
}

// Soundtrack::PlayedSegmentedSong::GetPCMPos
pub(crate) unsafe extern "C" fn played_segmented_song_get_pcm_pos(this: Ptr) -> i64 {
    unsafe { ffi::played_segment_get_pcm_pos(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)) }
}

// Soundtrack::PlayedSegmentedSong::GetPCMCount
pub(crate) unsafe extern "C" fn played_segmented_song_get_pcm_count(this: Ptr) -> i64 {
    unsafe { ffi::played_segment_get_pcm_count(this.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)) }
}

// Soundtrack::PlayedSingleSong::PlayedSingleSong
pub(crate) unsafe extern "C" fn initialize_played_single_song_played_single_song(
    this: Ptr,
    _owner: Ptr,
) {
    unsafe {
        *this.add(PLAYED_SINGLE_SONG_STARTED).cast::<bool>() = false;
        *this
            .add(PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP)
            .cast::<i32>() = 0i32;
        *this
            .add(PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND)
            .cast::<f32>() = 1.0f32;
        *this.add(PLAYED_SINGLE_SONG_TARGET_GAIN).cast::<f32>() = 1.0f32;
        *this.add(PLAYED_SINGLE_SONG_FROM_GAIN).cast::<f32>() = 0.0f32;
        *this.add(PLAYED_SINGLE_SONG_CURRENT_GAIN).cast::<f32>() = 0.0f32;
    }
}

// Soundtrack::PlayedSingleSong::PlayedSingleSong
pub(crate) unsafe extern "C" fn initialize_played_single_song_played_single_song_2(
    this: Ptr,
    _owner: Ptr,
    _song: Ptr,
) {
    unsafe {
        *this.add(PLAYED_SINGLE_SONG_STARTED).cast::<bool>() = false;
        *this
            .add(PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP)
            .cast::<i32>() = 0i32;
        *this
            .add(PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND)
            .cast::<f32>() = 1.0f32;
        *this.add(PLAYED_SINGLE_SONG_TARGET_GAIN).cast::<f32>() = 1.0f32;
        *this.add(PLAYED_SINGLE_SONG_FROM_GAIN).cast::<f32>() = 0.0f32;
        *this.add(PLAYED_SINGLE_SONG_CURRENT_GAIN).cast::<f32>() = 0.0f32;
        if ffi::strlen(this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_FILE_PATH)) > (0i32 as u64) {
            let p_storage = std::pin::pin!(Storage::<4108>::new(None));
            let p = p_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_FILE_PATH),
                    K_ANY_PATH as i32,
                );
            });
            if ffi::path_is_valid(p) {
                {
                    let tmp = std::pin::pin!(Storage::<4108>::new(None));
                    let tmp_2 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                    ffi::reference_counter_assign(
                        this.add(PLAYED_SINGLE_SONG_DATA),
                        tmp_2.create(|dst| {
                            ffi::init_reference_counter(
                                dst,
                                ffi::new_ogg_loader(tmp.create(|dst| {
                                    copy_bytes(p, dst, 4108);
                                })),
                            );
                        }),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 310)
                        .bytes(b"Segment ")
                        .detail(
                            crate::logging::music::song,
                            this.add(PLAYED_SONG_INTERFACE_SONG),
                        )
                        .bytes(b" doesn't refer to a valid resource")
                        .newline();
                }
            }
        }
    }
}

// Soundtrack::PlayedSingleSong::update
pub(crate) unsafe extern "C" fn played_single_song_update(this: Ptr, buffer: Ptr) {
    unsafe {
        let mut result_2: i32 = 1i32;
        let songbuf_storage = std::pin::pin!(Storage::<16416>::new(None));
        let songbuf = songbuf_storage.create(|dst| {
            ffi::init_buffer_segment(dst);
        });
        *songbuf.add(BUFFER_SEGMENT_CHANNELS).cast::<u64>() = ffi::base_loader_get_channels(
            ffi::reference_counter_get(this.add(PLAYED_SINGLE_SONG_DATA)),
        );
        *songbuf.add(BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>() = ffi::base_loader_get_sample_rate(
            ffi::reference_counter_get(this.add(PLAYED_SINGLE_SONG_DATA)),
        ) as u64;
        while (result_2 > 0i32) && (*songbuf.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() < 16384u64)
        {
            result_2 = ffi::base_loader_stream_buffer_int16(
                ffi::reference_counter_get(this.add(PLAYED_SINGLE_SONG_DATA)),
                songbuf
                    .add(BUFFER_SEGMENT_BUF)
                    .wrapping_offset(*songbuf.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() as isize),
                16384u64.wrapping_sub(*songbuf.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>()) as i32,
            );
            if result_2 > 0i32 {
                {
                    let place = songbuf.add(BUFFER_SEGMENT_DATA_SIZE);
                    *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(result_2 as u64);
                };
            } else {
                if result_2 < 0i32 {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 328)
                            .bytes(b"Got error from underlying stream_buffer_int16 call")
                            .newline();
                    }
                    *songbuf.add(BUFFER_SEGMENT_ERROR_CODE).cast::<i32>() = result_2;
                }
            }
        }
        ffi::lich_channel_gain(
            songbuf,
            this.add(PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP),
            this.add(PLAYED_SINGLE_SONG_FROM_GAIN),
            *this.add(PLAYED_SINGLE_SONG_TARGET_GAIN).cast::<f32>(),
            this.add(PLAYED_SINGLE_SONG_CURRENT_GAIN),
            *this
                .add(PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND)
                .cast::<f32>(),
        );
        if ffi::played_single_song_is_at_end(this) {
            ffi::played_single_song_rewind(this);
        }
        ffi::to_high_res_buffer_segment(buffer, songbuf);
    }
}

// Soundtrack::PlayedSingleSong::IsAtEnd
pub(crate) unsafe extern "C" fn played_single_song_is_at_end(this: Ptr) -> bool {
    unsafe {
        ffi::base_loader_is_at_end(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        ))
    }
}

// Soundtrack::PlayedSingleSong::Rewind
pub(crate) unsafe extern "C" fn played_single_song_rewind(this: Ptr) {
    unsafe {
        ffi::base_loader_rewind(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        ));
    }
}

// Soundtrack::PlayedSingleSong::GetPCMPos
pub(crate) unsafe extern "C" fn played_single_song_get_pcm_pos(this: Ptr) -> i64 {
    unsafe {
        ffi::base_loader_get_pcm_pos(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        ))
    }
}

// Soundtrack::PlayedSingleSong::SetPCMPos
pub(crate) unsafe extern "C" fn played_single_song_set_pcm_pos(this: Ptr, pos: i64) {
    unsafe {
        ffi::base_loader_set_pcm_pos(
            ffi::reference_counter_get(this.add(PLAYED_SINGLE_SONG_DATA)),
            pos,
        );
    }
}

// Soundtrack::PlayedSingleSong::GetPCMCount
pub(crate) unsafe extern "C" fn played_single_song_get_pcm_count(this: Ptr) -> i64 {
    unsafe {
        ffi::base_loader_get_sample_count(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        )) as i64
    }
}

// Soundtrack::PlayedSingleSong::SetGain
pub(crate) unsafe extern "C" fn played_single_song_set_gain(this: Ptr, v: f32) {
    unsafe {
        *this.add(PLAYED_SINGLE_SONG_FROM_GAIN).cast::<f32>() =
            *this.add(PLAYED_SINGLE_SONG_CURRENT_GAIN).cast::<f32>();
        *this.add(PLAYED_SINGLE_SONG_TARGET_GAIN).cast::<f32>() = v;
    }
}

// Soundtrack::PlayedSingleSong::GetGain
pub(crate) unsafe extern "C" fn played_single_song_get_gain(this: Ptr) -> f32 {
    unsafe { *this.add(PLAYED_SINGLE_SONG_CURRENT_GAIN).cast::<f32>() }
}

// Soundtrack::PlayedSingleSong::SampleRate
pub(crate) unsafe extern "C" fn played_single_song_sample_rate(this: Ptr) -> i32 {
    unsafe {
        ffi::base_loader_get_sample_rate(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        ))
    }
}

// Soundtrack::PlayedSingleSong::Channels
pub(crate) unsafe extern "C" fn played_single_song_channels(this: Ptr) -> i32 {
    unsafe {
        ffi::base_loader_get_channels(ffi::reference_counter_get(
            this.add(PLAYED_SINGLE_SONG_DATA),
        )) as i32
    }
}

// Soundtrack::PlayedLayeredSong::PlayedLayeredSong
pub(crate) unsafe extern "C" fn initialize_played_layered_song_played_layered_song(
    this: Ptr,
    _owner: Ptr,
) {
    unsafe {
        *this.add(PLAYED_LAYERED_SONG_PCM_COUNT).cast::<i64>() = 0i32 as i64;
        *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() = 0i32 as i64;
        *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>() = 0i32;
        *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>() = 0i32;
    }
}

// Soundtrack::PlayedLayeredSong::PlayedLayeredSong
pub(crate) unsafe extern "C" fn initialize_played_layered_song_played_layered_song_2(
    this: Ptr,
    _owner: Ptr,
    _song: Ptr,
) {
    unsafe {
        *this.add(PLAYED_LAYERED_SONG_PCM_COUNT).cast::<i64>() = 0i32 as i64;
        *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() = 0i32 as i64;
        *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>() = 0i32;
        *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>() = 0i32;
        let mut first_creation: bool = true;
        {
            let range1: Ptr = this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_SONGREFS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let songref: Ptr = view::cursor(begin1);
                    {
                        let mut ps: Ptr = NULL;
                        let ns_storage = std::pin::pin!(Storage::<400>::new(Some(ffi::drop_song)));
                        let ns = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ns_storage.create(|dst| {
                                ffi::soundtrack_get_song(
                                    dst,
                                    *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, songref.add(SONG_REF_NAME));
                                    }),
                                );
                            })
                        };
                        {
                            crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 399)
                                .bytes(b"Creating a PlayedLayeredSong layer: ")
                                .c_string(ns.add(SONG_NAME))
                                .newline();
                        }
                        if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"segmented")) {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 402)
                                    .bytes(b"No support for segmented songs in layered songs")
                                    .newline();
                            }
                        } else {
                            if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"single")) {
                                ps = ffi::new_played_single_song(
                                    *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                                    ns,
                                );
                            } else {
                                if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"layered")) {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"soundtrack.cpp",
                                            406,
                                        )
                                        .bytes(b"No support for layered songs in layered songs")
                                        .newline();
                                    }
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"soundtrack.cpp",
                                            408,
                                        )
                                        .bytes(b"Unknown song type in ")
                                        .detail(crate::logging::music::song, ns)
                                        .newline();
                                    }
                                }
                            }
                        }
                        if !ps.is_null() {
                            if *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>() == 0i32 {
                                *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>() =
                                    ffi::played_interface_channels(ps);
                            } else {
                                if *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>()
                                    != ffi::played_interface_channels(ps)
                                {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"soundtrack.cpp",
                                            415,
                                        )
                                        .bytes(b"Mimatching sample rates in layered song ")
                                        .detail(
                                            crate::logging::music::song,
                                            this.add(PLAYED_SONG_INTERFACE_SONG),
                                        )
                                        .newline();
                                    }
                                }
                            }
                            if *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>() == 0i32 {
                                *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>() =
                                    ffi::played_interface_sample_rate(ps);
                            } else {
                                if *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>()
                                    != ffi::played_interface_sample_rate(ps)
                                {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"soundtrack.cpp",
                                            421,
                                        )
                                        .bytes(b"Misamtching sample rates in layered Song ")
                                        .detail(
                                            crate::logging::music::song,
                                            this.add(PLAYED_SONG_INTERFACE_SONG),
                                        )
                                        .newline();
                                    }
                                }
                            }
                            if *this.add(PLAYED_LAYERED_SONG_PCM_COUNT).cast::<i64>()
                                < ffi::played_interface_get_pcm_count(ps)
                            {
                                *this.add(PLAYED_LAYERED_SONG_PCM_COUNT).cast::<i64>() =
                                    ffi::played_interface_get_pcm_count(ps);
                            }
                            if (first_creation as i32) == (false as i32) {
                                ffi::played_song_interface_set_gain(ps, 0.0f32);
                            } else {
                                first_creation = false;
                            }
                            {
                                let tmp_8 = std::pin::pin!(Storage::<16>::new(Some(
                                    ffi::drop_reference_counter_2
                                )));
                                ffi::vector_push_back(
                                    this.add(PLAYED_LAYERED_SONG_SUBSONGS),
                                    tmp_8.create(|dst| {
                                        ffi::init_reference_counter_2(dst, ps);
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
    }
}

// Soundtrack::PlayedLayeredSong::SetGain
pub(crate) unsafe extern "C" fn played_layered_song_set_gain(_this: Ptr, _v: f32) {
    {}
}

// Soundtrack::PlayedLayeredSong::GetGain
pub(crate) unsafe extern "C" fn played_layered_song_get_gain(_this: Ptr) -> f32 {
    1.0f32
}

// Soundtrack::PlayedLayeredSong::update
pub(crate) unsafe extern "C" fn played_layered_song_update(this: Ptr, buffer: Ptr) {
    unsafe {
        let first: Ptr = buffer;
        let mut second_storage = Box::pin(Storage::<32800>::new(None));
        let second_storage = second_storage.as_mut();
        let second = second_storage.create(|dst| {
            ffi::init_high_res_buffer_segment(dst);
        });
        ffi::memset(first.add(HIGH_RES_BUFFER_SEGMENT_BUF), 0i32, 32768u64);
        *first.add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() = 32768u64;
        let mut max_pcm_pos: i64 = 0i32 as i64;
        let mut max_sample_count: u32 = 0i32 as u32;
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<16>(this.add(PLAYED_LAYERED_SONG_SUBSONGS)).len() {
                {
                    {
                        let mut tmp = Box::pin(Storage::<32800>::new(None));
                        let tmp = tmp.as_mut();
                        ffi::high_res_buffer_segment_assign(
                            second,
                            tmp.create(|dst| {
                                ffi::init_high_res_buffer_segment(dst);
                            }),
                        );
                    }
                    ffi::played_interface_update(
                        ffi::reference_counter_get_2(
                            view::elements::<16>(this.add(PLAYED_LAYERED_SONG_SUBSONGS))
                                .get(i as u64),
                        ),
                        second,
                    );
                    if i != (0i32 as u32) {
                        if !(*first.add(HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>()
                            == *second
                                .add(HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE)
                                .cast::<u64>())
                        {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"soundtrack.cpp", 467)
                                    .bytes(b"Failed assert \x22first.sample_rate == second.sample_rate\x22")
                                    .newline();
                            }
                        }
                        if !(*first.add(HIGH_RES_BUFFER_SEGMENT_CHANNELS).cast::<u64>()
                            == *second.add(HIGH_RES_BUFFER_SEGMENT_CHANNELS).cast::<u64>())
                        {
                            {
                                crate::logging::Line::new(FATAL, b"__", b"soundtrack.cpp", 468)
                                    .bytes(
                                        b"Failed assert \x22first.channels == second.channels\x22",
                                    )
                                    .newline();
                            }
                        }
                    } else {
                        *first.add(HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>() = *second
                            .add(HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE)
                            .cast::<u64>();
                        *first.add(HIGH_RES_BUFFER_SEGMENT_CHANNELS).cast::<u64>() =
                            *second.add(HIGH_RES_BUFFER_SEGMENT_CHANNELS).cast::<u64>();
                    }
                    {
                        let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                        max_sample_count = *(ffi::std_max(
                            (&raw mut max_sample_count).cast::<u8>(),
                            tmp_4
                                .put(ffi::high_res_buffer_segment_flat_sample_count(second) as u32),
                        ))
                        .cast::<u32>();
                    }
                    ffi::lich_audio_add(
                        first,
                        second,
                        ffi::played_song_interface_get_gain(ffi::reference_counter_get_2(
                            view::elements::<16>(this.add(PLAYED_LAYERED_SONG_SUBSONGS))
                                .get(i as u64),
                        )) > 0.0f32,
                    );
                    let pcm_pos: i64 =
                        ffi::played_interface_get_pcm_pos(ffi::reference_counter_get_2(
                            view::elements::<16>(this.add(PLAYED_LAYERED_SONG_SUBSONGS))
                                .get(i as u64),
                        ));
                    if max_pcm_pos < pcm_pos {
                        max_pcm_pos = pcm_pos;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() = max_pcm_pos;
        *first.add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() =
            (max_sample_count as u64).wrapping_mul(ffi::high_res_buffer_segment_sample_size(first));
        if ffi::played_layered_song_is_at_end(this) {
            ffi::played_layered_song_rewind(this);
        }
    }
}

// Soundtrack::PlayedLayeredSong::IsAtEnd
pub(crate) unsafe extern "C" fn played_layered_song_is_at_end(this: Ptr) -> bool {
    unsafe {
        let mut is_at_end: bool = true;
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        is_at_end = is_at_end
                            && ffi::played_song_interface_is_at_end(ffi::reference_counter_get_2(
                                subsong,
                            ));
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        is_at_end
    }
}

// Soundtrack::PlayedLayeredSong::Rewind
pub(crate) unsafe extern "C" fn played_layered_song_rewind(this: Ptr) {
    unsafe {
        *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() = 0i32 as i64;
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        ffi::played_song_interface_rewind(ffi::reference_counter_get_2(subsong));
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
    }
}

// Soundtrack::PlayedLayeredSong::GetPCMPos
pub(crate) unsafe extern "C" fn played_layered_song_get_pcm_pos(this: Ptr) -> i64 {
    unsafe { *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() }
}

// Soundtrack::PlayedLayeredSong::SetPCMPos
pub(crate) unsafe extern "C" fn played_layered_song_set_pcm_pos(this: Ptr, pos: i64) {
    unsafe {
        *this.add(PLAYED_LAYERED_SONG_PCM_POS).cast::<i64>() = pos;
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        if pos
                            < ffi::played_interface_get_pcm_count(ffi::reference_counter_get_2(
                                subsong,
                            ))
                        {
                            ffi::played_interface_set_pcm_pos(
                                ffi::reference_counter_get_2(subsong),
                                pos,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
    }
}

// Soundtrack::PlayedLayeredSong::GetPCMCount
pub(crate) unsafe extern "C" fn played_layered_song_get_pcm_count(this: Ptr) -> i64 {
    unsafe {
        let mut max: i64 = 0i32 as i64;
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        if max
                            < ffi::played_interface_get_pcm_count(ffi::reference_counter_get_2(
                                subsong,
                            ))
                        {
                            max = ffi::played_interface_get_pcm_count(
                                ffi::reference_counter_get_2(subsong),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        max
    }
}

// Soundtrack::PlayedLayeredSong::SampleRate
pub(crate) unsafe extern "C" fn played_layered_song_sample_rate(this: Ptr) -> i32 {
    unsafe { *this.add(PLAYED_LAYERED_SONG_SAMPLE_RATE).cast::<i32>() }
}

// Soundtrack::PlayedLayeredSong::Channels
pub(crate) unsafe extern "C" fn played_layered_song_channels(this: Ptr) -> i32 {
    unsafe { *this.add(PLAYED_LAYERED_SONG_CHANNELS).cast::<i32>() }
}

// Soundtrack::PlayedLayeredSong::SetLayerGain
pub(crate) unsafe extern "C" fn played_layered_song_set_layer_gain(
    this: Ptr,
    name: Ptr,
    mut gain: f32,
) -> bool {
    unsafe {
        if gain > 1.0f32 {
            gain = 1.0f32;
        }
        if gain < 0.0f32 {
            gain = 0.0f32;
        }
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::std_equal(
                                tmp.create(|dst| {
                                    ffi::played_song_interface_get_song_name(
                                        dst,
                                        ffi::reference_counter_get_2(subsong),
                                    );
                                }),
                                name,
                            )
                        } {
                            ffi::played_song_interface_set_gain(
                                ffi::reference_counter_get_2(subsong),
                                gain,
                            );
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        false
    }
}

// Soundtrack::PlayedLayeredSong::GetLayerGains
pub(crate) unsafe extern "C" fn played_layered_song_get_layer_gains(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let gains_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let gains = gains_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range1: Ptr = this.add(PLAYED_LAYERED_SONG_SUBSONGS);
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
                    let subsong: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *(ffi::map_at(
                                gains,
                                tmp.create(|dst| {
                                    ffi::played_song_interface_get_song_name(
                                        dst,
                                        ffi::reference_counter_get_2(subsong),
                                    );
                                }),
                            ))
                            .cast::<f32>() = ffi::played_song_interface_get_gain(
                                ffi::reference_counter_get_2(subsong),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        ffi::init_map_2(output, gains);
        output
    }
}

// Soundtrack::PlayedLayeredSong::GetLayerNames
pub(crate) unsafe extern "C" fn played_layered_song_get_layer_names(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let layers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let layers = layers_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1: Ptr = this.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_SONGREFS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let songref: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_2(
                                layers,
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, songref.add(SONG_REF_NAME));
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        ffi::init_vector_2(output, layers);
        output
    }
}

// Soundtrack::TransitionPlayer::TransitionPlayer
pub(crate) unsafe extern "C" fn initialize_transition_player_transition_player(
    this: Ptr,
    _owner: Ptr,
) {
    unsafe {
        *this.add(TRANSITION_PLAYER_PLAYING).cast::<bool>() = true;
    }
}

// Soundtrack::TransitionPlayer::update
pub(crate) unsafe extern "C" fn transition_player_update(this: Ptr, buffer: Ptr) {
    unsafe {
        // Play normally.
        if ffi::deque_empty_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) {
            ffi::played_interface_update(
                ffi::reference_counter_get_2(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
                buffer,
            );
            if *buffer.add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() <= (0i32 as u64) {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 596)
                        .bytes(b"Empty buffer in transition")
                        .newline();
                }
            }
            ffi::transition_mixer_reset(this.add(TRANSITION_PLAYER_MIXER));
        } else {
            if ffi::played_interface_sample_rate(ffi::reference_counter_get_2(
                this.add(TRANSITION_PLAYER_CURRENT_SONG),
            )) == ffi::played_interface_sample_rate(ffi::reference_counter_get_2(
                ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
            )) {
                if ffi::played_interface_channels(ffi::reference_counter_get_2(
                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                )) == ffi::played_interface_channels(ffi::reference_counter_get_2(
                    ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                )) {
                    let mut first_storage = Box::pin(Storage::<32800>::new(None));
                    let first_storage = first_storage.as_mut();
                    let first = first_storage.create(|dst| {
                        ffi::init_high_res_buffer_segment(dst);
                    });
                    let mut second_storage = Box::pin(Storage::<32800>::new(None));
                    let second_storage = second_storage.as_mut();
                    let second = second_storage.create(|dst| {
                        ffi::init_high_res_buffer_segment(dst);
                    });
                    ffi::played_interface_update(
                        ffi::reference_counter_get_2(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
                        first,
                    );
                    ffi::played_interface_update(
                        ffi::reference_counter_get_2(ffi::deque_front_2(
                            this.add(TRANSITION_PLAYER_SONG_QUEUE),
                        )),
                        second,
                    );
                    if ffi::transition_mixer_step(
                        this.add(TRANSITION_PLAYER_MIXER),
                        buffer,
                        first,
                        second,
                    ) {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *(ffi::map_at_2(
                                this.add(TRANSITION_PLAYER_STORED_PCM_POS),
                                tmp_2.create(|dst| {
                                    ffi::played_song_interface_get_song_name(
                                        dst,
                                        ffi::reference_counter_get_2(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        ),
                                    );
                                }),
                            ))
                            .cast::<i64>() =
                                ffi::played_interface_get_pcm_pos(ffi::reference_counter_get_2(
                                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                ));
                        }
                        ffi::reference_counter_assign_2(
                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                        );
                        ffi::deque_pop_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE));
                        ffi::transition_mixer_reset(this.add(TRANSITION_PLAYER_MIXER));
                    }
                } else {
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 617)
                            .bytes(b"Unable to transition as the two segments ")
                            .text(tmp_4.create(|dst| {
                                ffi::played_song_interface_get_song_name(
                                    dst,
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                );
                            }))
                            .bytes(b"(")
                            .number(
                                (ffi::played_interface_channels(ffi::reference_counter_get_2(
                                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                ))) as i32,
                            )
                            .bytes(b")")
                            .bytes(b" and ")
                            .text(tmp_6.create(|dst| {
                                ffi::played_song_interface_get_song_name(
                                    dst,
                                    ffi::reference_counter_get_2(ffi::deque_front_2(
                                        this.add(TRANSITION_PLAYER_SONG_QUEUE),
                                    )),
                                );
                            }))
                            .bytes(b"(")
                            .number(
                                (ffi::played_interface_channels(ffi::reference_counter_get_2(
                                    ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                                ))) as i32,
                            )
                            .bytes(b")")
                            .bytes(b" don't have the same number of Channels, skipping transition")
                            .newline();
                    }
                    ffi::reference_counter_assign_2(
                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                        ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                    );
                    ffi::deque_pop_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE));
                    ffi::transition_mixer_reset(this.add(TRANSITION_PLAYER_MIXER));
                }
            } else {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 628)
                        .bytes(b"Unable to transition as the two segments ")
                        .text(tmp_9.create(|dst| {
                            ffi::played_song_interface_get_song_name(
                                dst,
                                ffi::reference_counter_get_2(
                                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                ),
                            );
                        }))
                        .bytes(b"(")
                        .number(
                            (ffi::played_interface_sample_rate(ffi::reference_counter_get_2(
                                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            ))) as i32,
                        )
                        .bytes(b")")
                        .bytes(b" and ")
                        .text(tmp_11.create(|dst| {
                            ffi::played_song_interface_get_song_name(
                                dst,
                                ffi::reference_counter_get_2(ffi::deque_front_2(
                                    this.add(TRANSITION_PLAYER_SONG_QUEUE),
                                )),
                            );
                        }))
                        .bytes(b"(")
                        .number(
                            (ffi::played_interface_sample_rate(ffi::reference_counter_get_2(
                                ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                            ))) as i32,
                        )
                        .bytes(b")")
                        .bytes(b" don't have the same sample rate, skipping transition")
                        .newline();
                }
                ffi::reference_counter_assign_2(
                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                    ffi::deque_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                );
                ffi::deque_pop_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE));
                ffi::transition_mixer_reset(this.add(TRANSITION_PLAYER_MIXER));
            }
        }
    }
}

// Soundtrack::TransitionPlayer::TransitionToSong
pub(crate) unsafe extern "C" fn transition_player_transition_to_song(this: Ptr, ns: Ptr) -> bool {
    unsafe {
        if ((ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) == (0i32 as u64))
            && different_song(
                ffi::played_song_interface_get_song(ffi::reference_counter_get_2(
                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                )),
                ns,
            ))
            || ((ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64))
                && different_song(
                    ffi::played_song_interface_get_song(ffi::reference_counter_get_2(
                        ffi::deque_back_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)),
                    )),
                    ns,
                ))
        {
            while ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (1i32 as u64) {
                ffi::deque_pop_back_2(this.add(TRANSITION_PLAYER_SONG_QUEUE));
            }
            let mut ps: Ptr = NULL;
            if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"segmented")) {
                ps = ffi::new_played_segmented_song(
                    *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                    ns,
                );
            } else {
                if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"single")) {
                    ps = ffi::new_played_single_song(
                        *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                        ns,
                    );
                } else {
                    if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"layered")) {
                        ps = ffi::new_played_layered_song(
                            *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                            ns,
                        );
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 656)
                                .bytes(b"Unknown song type ")
                                .c_string(ns.add(SONG_TYPE))
                                .newline();
                        }
                    }
                }
            }
            if !ps.is_null() {
                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                let it = {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    it_storage.create(|dst| {
                        ffi::map_find(
                            dst,
                            this.add(TRANSITION_PLAYER_STORED_PCM_POS),
                            tmp_2.create(|dst| {
                                ffi::played_song_interface_get_song_name(dst, ps);
                            }),
                        );
                    })
                };
                if {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different(
                        it,
                        tmp_3.create(|dst| {
                            ffi::map_end(dst, this.add(TRANSITION_PLAYER_STORED_PCM_POS));
                        }),
                    )
                } {
                    let size: i64 = ffi::played_interface_get_pcm_count(ps);
                    if size > (0i32 as i64) {
                        let v: i64 =
                            (*ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<i64>())
                                .wrapping_rem(size);
                        ffi::played_interface_set_pcm_pos(ps, v);
                    }
                }
                {
                    let tmp_4 =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter_2)));
                    ffi::deque_push_back_2(
                        this.add(TRANSITION_PLAYER_SONG_QUEUE),
                        tmp_4.create(|dst| {
                            ffi::init_reference_counter_2(dst, ps);
                        }),
                    );
                }
                true
            } else {
                false
            }
        } else {
            false
        }
    }
}

// Soundtrack::TransitionPlayer::SetSong
pub(crate) unsafe extern "C" fn transition_player_set_song(this: Ptr, ns: Ptr) -> bool {
    unsafe {
        ffi::transition_mixer_reset(this.add(TRANSITION_PLAYER_MIXER));
        {
            crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 682)
                .bytes(b"Setting song to ")
                .detail(crate::logging::music::song, ns)
                .newline();
        }
        if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"segmented")) {
            ffi::reference_counter_set(
                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                ffi::new_played_segmented_song(*this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(), ns),
            );
        } else {
            if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"single")) {
                ffi::reference_counter_set(
                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                    ffi::new_played_single_song(
                        *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                        ns,
                    ),
                );
            } else {
                if ffi::strmtch(ns.add(SONG_TYPE), c_text(c"layered")) {
                    ffi::reference_counter_set(
                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                        ffi::new_played_layered_song(
                            *this.add(PLAYED_INTERFACE_OWNER).cast::<Ptr>(),
                            ns,
                        ),
                    );
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 691)
                            .bytes(b"Unknown song type ")
                            .c_string(ns.add(SONG_TYPE))
                            .newline();
                    }
                }
            }
        }
        while ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64) {
            ffi::deque_pop_front_2(this.add(TRANSITION_PLAYER_SONG_QUEUE));
        }
        true
    }
}

// Soundtrack::TransitionPlayer::GetSegmentName
pub(crate) unsafe extern "C" fn transition_player_get_segment_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::strmtch(
                view::characters(tmp.create(|dst| {
                    ffi::transition_player_get_song_type(dst, this);
                }))
                .first,
                c_text(c"segmented"),
            )
        } {
            let pss: Ptr =
                ffi::reference_counter_get_const_ptr(this.add(TRANSITION_PLAYER_CURRENT_SONG));
            ffi::played_segmented_song_get_segment_name(output, pss);
            output
        } else {
            ffi::init_basic_string_2(output);
            output
        }
    }
}

// Soundtrack::TransitionPlayer::GetSongName
pub(crate) unsafe extern "C" fn transition_player_get_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::played_song_interface_get_song_name(
            output,
            ffi::reference_counter_get_const(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
        );
        output
    }
}

// Soundtrack::TransitionPlayer::GetSongType
pub(crate) unsafe extern "C" fn transition_player_get_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::played_song_interface_get_song_type(
            output,
            ffi::reference_counter_get_const(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
        );
        output
    }
}

// Soundtrack::TransitionPlayer::GetNextSongName
pub(crate) unsafe extern "C" fn transition_player_get_next_song_name(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        if ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64) {
            ffi::played_song_interface_get_song_name(
                output,
                ffi::reference_counter_get_const(ffi::deque_at(
                    this.add(TRANSITION_PLAYER_SONG_QUEUE),
                    0i32 as u64,
                )),
            );
            output
        } else {
            ffi::init_basic_string_2(output);
            output
        }
    }
}

// Soundtrack::TransitionPlayer::GetNextSongType
pub(crate) unsafe extern "C" fn transition_player_get_next_song_type(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        if ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64) {
            ffi::played_song_interface_get_song_type(
                output,
                ffi::reference_counter_get_const(ffi::deque_at(
                    this.add(TRANSITION_PLAYER_SONG_QUEUE),
                    0i32 as u64,
                )),
            );
            output
        } else {
            ffi::init_basic_string_2(output);
            output
        }
    }
}

// Soundtrack::TransitionPlayer::QueueSegment
pub(crate) unsafe extern "C" fn transition_player_queue_segment(
    this: Ptr,
    segment_name: Ptr,
) -> bool {
    unsafe {
        let mut found_match: bool = false;
        let segmentit_storage = std::pin::pin!(Storage::<8>::new(None));
        let segmentit = segmentit_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    segmentit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(segmentit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .last,
                        );
                    }))
            } {
                {
                    if ffi::std_equal_2(view::cursor(segmentit).add(SEGMENT_NAME), segment_name) {
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::strmtch_2(
                                tmp_4.create(|dst| {
                                    ffi::played_song_interface_get_song_type(
                                        dst,
                                        ffi::reference_counter_get_2(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        ),
                                    );
                                }),
                                c_text(c"segmented"),
                            )
                        } {
                            let pss: Ptr = ffi::reference_counter_get_ptr(
                                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            );
                            ffi::played_segmented_song_queue_segment(pss, view::cursor(segmentit));
                            found_match = true;
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, segmentit, 0i32);
                    });
                }
            }
        }
        let songit_storage = std::pin::pin!(Storage::<32>::new(None));
        let songit = songit_storage.create(|dst| {
            ffi::init_deque_iterator(dst);
        });
        {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(None));
                ffi::deque_iterator_assign(
                    songit,
                    tmp_6.create(|dst| {
                        ffi::init_deque_iterator_2(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::deque_begin(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                            }),
                        );
                    }),
                );
            }
            while {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_2(
                    songit,
                    tmp_8.create(|dst| {
                        ffi::deque_end(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                    }),
                )
            } {
                {
                    let segmentit_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let segmentit_2 = segmentit_2_storage.create(|dst| {
                        ffi::init_normal_iterator(dst);
                    });
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign(
                                segmentit_2,
                                tmp_9.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(segmentit_2)
                                != view::cursor(tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(
                                    view::cursor(segmentit_2).add(SEGMENT_NAME),
                                    segment_name,
                                ) {
                                    if {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::strmtch_2(
                                            tmp_12.create(|dst| {
                                                ffi::played_song_interface_get_song_type(
                                                    dst,
                                                    ffi::reference_counter_get_2(
                                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                                    ),
                                                );
                                            }),
                                            c_text(c"segmented"),
                                        )
                                    } {
                                        let pss_2: Ptr = ffi::reference_counter_get_ptr(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        );
                                        ffi::played_segmented_song_queue_segment(
                                            pss_2,
                                            view::cursor(segmentit_2),
                                        );
                                        found_match = true;
                                    }
                                }
                            }
                            {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_10.create(|dst| {
                                    ffi::normal_iterator_next(dst, segmentit_2, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(None));
                    tmp_7.create(|dst| {
                        ffi::deque_iterator_next(dst, songit, 0i32);
                    });
                }
            }
        }
        if !found_match {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 766)
                    .bytes(b"Unable to find matching segment ")
                    .text(segment_name)
                    .bytes(b" in current song: ")
                    .detail(
                        crate::logging::music::song,
                        ffi::played_song_interface_get_song(ffi::reference_counter_get_2(
                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                        )),
                    )
                    .newline();
            }
        }
        found_match
    }
}

// Soundtrack::TransitionPlayer::TransitionIntoSegment
pub(crate) unsafe extern "C" fn transition_player_transition_into_segment(
    this: Ptr,
    segment_name: Ptr,
) -> bool {
    unsafe {
        let mut found_match: bool = false;
        let segmentit_storage = std::pin::pin!(Storage::<8>::new(None));
        let segmentit = segmentit_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    segmentit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(segmentit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .last,
                        );
                    }))
            } {
                {
                    if ffi::std_equal_2(view::cursor(segmentit).add(SEGMENT_NAME), segment_name) {
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::strmtch_2(
                                tmp_4.create(|dst| {
                                    ffi::played_song_interface_get_song_type(
                                        dst,
                                        ffi::reference_counter_get_2(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        ),
                                    );
                                }),
                                c_text(c"segmented"),
                            )
                        } {
                            let pss: Ptr = ffi::reference_counter_get_ptr(
                                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            );
                            ffi::played_segmented_song_transition_into_segment(
                                pss,
                                view::cursor(segmentit),
                            );
                            found_match = true;
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, segmentit, 0i32);
                    });
                }
            }
        }
        let songit_storage = std::pin::pin!(Storage::<32>::new(None));
        let songit = songit_storage.create(|dst| {
            ffi::init_deque_iterator(dst);
        });
        {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(None));
                ffi::deque_iterator_assign(
                    songit,
                    tmp_6.create(|dst| {
                        ffi::init_deque_iterator_2(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::deque_begin(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                            }),
                        );
                    }),
                );
            }
            while {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_2(
                    songit,
                    tmp_8.create(|dst| {
                        ffi::deque_end(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                    }),
                )
            } {
                {
                    let segmentit_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let segmentit_2 = segmentit_2_storage.create(|dst| {
                        ffi::init_normal_iterator(dst);
                    });
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign(
                                segmentit_2,
                                tmp_9.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(segmentit_2)
                                != view::cursor(tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(
                                    view::cursor(segmentit_2).add(SEGMENT_NAME),
                                    segment_name,
                                ) {
                                    if {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::strmtch_2(
                                            tmp_12.create(|dst| {
                                                ffi::played_song_interface_get_song_type(
                                                    dst,
                                                    ffi::reference_counter_get_2(
                                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                                    ),
                                                );
                                            }),
                                            c_text(c"segmented"),
                                        )
                                    } {
                                        let pss_2: Ptr = ffi::reference_counter_get_ptr(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        );
                                        ffi::played_segmented_song_transition_into_segment(
                                            pss_2,
                                            view::cursor(segmentit_2),
                                        );
                                        found_match = true;
                                    }
                                }
                            }
                            {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_10.create(|dst| {
                                    ffi::normal_iterator_next(dst, segmentit_2, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(None));
                    tmp_7.create(|dst| {
                        ffi::deque_iterator_next(dst, songit, 0i32);
                    });
                }
            }
        }
        if !found_match {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 804)
                    .bytes(b"Unable to find matching segment ")
                    .text(segment_name)
                    .bytes(b" in current song: ")
                    .detail(
                        crate::logging::music::song,
                        ffi::played_song_interface_get_song(ffi::reference_counter_get_2(
                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                        )),
                    )
                    .newline();
            }
        }
        found_match
    }
}

// Soundtrack::TransitionPlayer::SetSegment
pub(crate) unsafe extern "C" fn transition_player_set_segment(
    this: Ptr,
    segment_name: Ptr,
) -> bool {
    unsafe {
        let mut found_match: bool = false;
        let segmentit_storage = std::pin::pin!(Storage::<8>::new(None));
        let segmentit = segmentit_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    segmentit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(segmentit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(
                                (ffi::played_song_interface_get_song(
                                    ffi::reference_counter_get_2(
                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                    ),
                                ))
                                .add(SONG_SEGMENTS),
                            )
                            .last,
                        );
                    }))
            } {
                {
                    if ffi::std_equal_2(view::cursor(segmentit).add(SEGMENT_NAME), segment_name) {
                        if {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::strmtch_2(
                                tmp_4.create(|dst| {
                                    ffi::played_song_interface_get_song_type(
                                        dst,
                                        ffi::reference_counter_get_2(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        ),
                                    );
                                }),
                                c_text(c"segmented"),
                            )
                        } {
                            let pss: Ptr = ffi::reference_counter_get_ptr(
                                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            );
                            ffi::played_segmented_song_set_segment(pss, view::cursor(segmentit));
                            found_match = true;
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, segmentit, 0i32);
                    });
                }
            }
        }
        let songit_storage = std::pin::pin!(Storage::<32>::new(None));
        let songit = songit_storage.create(|dst| {
            ffi::init_deque_iterator(dst);
        });
        {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(None));
                ffi::deque_iterator_assign(
                    songit,
                    tmp_6.create(|dst| {
                        ffi::init_deque_iterator_2(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::deque_begin(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                            }),
                        );
                    }),
                );
            }
            while {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_2(
                    songit,
                    tmp_8.create(|dst| {
                        ffi::deque_end(dst, this.add(TRANSITION_PLAYER_SONG_QUEUE));
                    }),
                )
            } {
                {
                    let segmentit_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let segmentit_2 = segmentit_2_storage.create(|dst| {
                        ffi::init_normal_iterator(dst);
                    });
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign(
                                segmentit_2,
                                tmp_9.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(segmentit_2)
                                != view::cursor(tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<288>(
                                            (ffi::played_song_interface_get_song(
                                                ffi::reference_counter_get_const(
                                                    ffi::deque_iterator_star(songit),
                                                ),
                                            ))
                                            .add(SONG_SEGMENTS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(
                                    view::cursor(segmentit_2).add(SEGMENT_NAME),
                                    segment_name,
                                ) {
                                    if {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::strmtch_2(
                                            tmp_12.create(|dst| {
                                                ffi::played_song_interface_get_song_type(
                                                    dst,
                                                    ffi::reference_counter_get_2(
                                                        this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                                    ),
                                                );
                                            }),
                                            c_text(c"segmented"),
                                        )
                                    } {
                                        let pss_2: Ptr = ffi::reference_counter_get_ptr(
                                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                                        );
                                        ffi::played_segmented_song_set_segment(
                                            pss_2,
                                            view::cursor(segmentit_2),
                                        );
                                        found_match = true;
                                    }
                                }
                            }
                            {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_10.create(|dst| {
                                    ffi::normal_iterator_next(dst, segmentit_2, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(None));
                    tmp_7.create(|dst| {
                        ffi::deque_iterator_next(dst, songit, 0i32);
                    });
                }
            }
        }
        if !found_match {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 842)
                    .bytes(b"Unable to find matching segment ")
                    .text(segment_name)
                    .bytes(b" in current song: ")
                    .detail(
                        crate::logging::music::song,
                        ffi::played_song_interface_get_song(ffi::reference_counter_get_2(
                            this.add(TRANSITION_PLAYER_CURRENT_SONG),
                        )),
                    )
                    .newline();
            }
        }
        found_match
    }
}

// Soundtrack::TransitionPlayer::SetPCMPos
pub(crate) unsafe extern "C" fn transition_player_set_pcm_pos(this: Ptr, c: i64) {
    unsafe {
        ffi::played_interface_set_pcm_pos(
            ffi::reference_counter_get_2(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
            c,
        );
    }
}

// Soundtrack::TransitionPlayer::GetPCMCount
pub(crate) unsafe extern "C" fn transition_player_get_pcm_count(this: Ptr) -> i64 {
    unsafe {
        ffi::played_interface_get_pcm_count(ffi::reference_counter_get_2(
            this.add(TRANSITION_PLAYER_CURRENT_SONG),
        ))
    }
}

// Soundtrack::TransitionPlayer::GetPCMPos
pub(crate) unsafe extern "C" fn transition_player_get_pcm_pos(this: Ptr) -> i64 {
    unsafe {
        ffi::played_interface_get_pcm_pos(ffi::reference_counter_get_2(
            this.add(TRANSITION_PLAYER_CURRENT_SONG),
        ))
    }
}

// Soundtrack::TransitionPlayer::SampleRate
pub(crate) unsafe extern "C" fn transition_player_sample_rate(this: Ptr) -> i32 {
    unsafe {
        ffi::played_interface_sample_rate(ffi::reference_counter_get_2(
            this.add(TRANSITION_PLAYER_CURRENT_SONG),
        ))
    }
}

// Soundtrack::TransitionPlayer::Channels
pub(crate) unsafe extern "C" fn transition_player_channels(this: Ptr) -> i32 {
    unsafe {
        ffi::played_interface_channels(ffi::reference_counter_get_2(
            this.add(TRANSITION_PLAYER_CURRENT_SONG),
        ))
    }
}

// Soundtrack::TransitionPlayer::SetLayerGain
pub(crate) unsafe extern "C" fn transition_player_set_layer_gain(
    this: Ptr,
    name: Ptr,
    gain: f32,
) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64))
                && ffi::strmtch_2(
                    tmp.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_2(ffi::deque_at_2(
                                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                                0i32 as u64,
                            )),
                        );
                    }),
                    c_text(c"layered"),
                )
        } {
            let pss: Ptr = ffi::reference_counter_get_ptr_2(ffi::deque_at_2(
                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                0i32 as u64,
            ));
            ffi::played_layered_song_set_layer_gain(pss, name, gain)
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::strmtch_2(
                    tmp_2.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_2(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
                        );
                    }),
                    c_text(c"layered"),
                )
            } {
                let pss_2: Ptr =
                    ffi::reference_counter_get_ptr_2(this.add(TRANSITION_PLAYER_CURRENT_SONG));
                ffi::played_layered_song_set_layer_gain(pss_2, name, gain)
            } else {
                false
            }
        }
    }
}

// Soundtrack::TransitionPlayer::GetLayerNames
pub(crate) unsafe extern "C" fn transition_player_get_layer_names(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64))
                && ffi::strmtch_2(
                    tmp.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_const(ffi::deque_at(
                                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                                0i32 as u64,
                            )),
                        );
                    }),
                    c_text(c"layered"),
                )
        } {
            let pss: Ptr = ffi::reference_counter_get_const_ptr_2(ffi::deque_at(
                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                0i32 as u64,
            ));
            ffi::played_layered_song_get_layer_names(output, pss);
            return output;
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::strmtch_2(
                    tmp_2.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_const(
                                this.add(TRANSITION_PLAYER_CURRENT_SONG),
                            ),
                        );
                    }),
                    c_text(c"layered"),
                )
            } {
                let pss_2: Ptr = ffi::reference_counter_get_const_ptr_2(
                    this.add(TRANSITION_PLAYER_CURRENT_SONG),
                );
                ffi::played_layered_song_get_layer_names(output, pss_2);
                return output;
            }
        }
        ffi::init_vector(output);
        output
    }
}

// Soundtrack::TransitionPlayer::GetLayerGains
pub(crate) unsafe extern "C" fn transition_player_get_layer_gains(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::deque_size_2(this.add(TRANSITION_PLAYER_SONG_QUEUE)) > (0i32 as u64))
                && ffi::strmtch_2(
                    tmp.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_2(ffi::deque_at_2(
                                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                                0i32 as u64,
                            )),
                        );
                    }),
                    c_text(c"layered"),
                )
        } {
            let pss: Ptr = ffi::reference_counter_get_ptr_2(ffi::deque_at_2(
                this.add(TRANSITION_PLAYER_SONG_QUEUE),
                0i32 as u64,
            ));
            ffi::played_layered_song_get_layer_gains(output, pss);
            return output;
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::strmtch_2(
                    tmp_2.create(|dst| {
                        ffi::played_song_interface_get_song_type(
                            dst,
                            ffi::reference_counter_get_2(this.add(TRANSITION_PLAYER_CURRENT_SONG)),
                        );
                    }),
                    c_text(c"layered"),
                )
            } {
                let pss_2: Ptr =
                    ffi::reference_counter_get_ptr_2(this.add(TRANSITION_PLAYER_CURRENT_SONG));
                ffi::played_layered_song_get_layer_gains(output, pss_2);
                return output;
            }
        }
        ffi::init_map(output);
        output
    }
}

// Soundtrack::QueueSegment
pub(crate) unsafe extern "C" fn soundtrack_queue_segment(this: Ptr, name: Ptr) -> bool {
    unsafe { ffi::transition_player_queue_segment(this.add(SOUNDTRACK_TRANSITION_PLAYER), name) }
}

// Soundtrack::TransitionIntoSegment
pub(crate) unsafe extern "C" fn soundtrack_transition_into_segment(this: Ptr, name: Ptr) -> bool {
    unsafe {
        ffi::transition_player_transition_into_segment(this.add(SOUNDTRACK_TRANSITION_PLAYER), name)
    }
}

// Soundtrack::SetSegment
pub(crate) unsafe extern "C" fn soundtrack_set_segment(this: Ptr, name: Ptr) -> bool {
    unsafe { ffi::transition_player_set_segment(this.add(SOUNDTRACK_TRANSITION_PLAYER), name) }
}

// Soundtrack::GetSegment
pub(crate) unsafe extern "C" fn soundtrack_get_segment(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_segment_name(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::TransitionToSong
pub(crate) unsafe extern "C" fn soundtrack_transition_to_song(this: Ptr, name: Ptr) -> bool {
    unsafe {
        let musicit_storage = std::pin::pin!(Storage::<8>::new(None));
        let musicit = musicit_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        if ffi::std_equal_3(name, c_text(c"overgrowth_silence")) {
            let song_storage = std::pin::pin!(Storage::<400>::new(Some(ffi::drop_song)));
            let song = song_storage.create(|dst| {
                ffi::init_song(dst);
            });
            ffi::strcpy(song.add(SONG_TYPE), c_text(c"single"));
            ffi::strcpy(song.add(SONG_FILE_PATH), c_text(c"Data/Music/silence.ogg"));
            return ffi::transition_player_transition_to_song(
                this.add(SOUNDTRACK_TRANSITION_PLAYER),
                song,
            );
        }
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    musicit,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    musicit,
                    tmp_3.create(|dst| {
                        ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                )
            } {
                {
                    let songit_storage = std::pin::pin!(Storage::<8>::new(None));
                    let songit = songit_storage.create(|dst| {
                        ffi::init_normal_iterator_2(dst);
                    });
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign_2(
                                songit,
                                tmp_4.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(songit)
                                != view::cursor(tmp_6.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(view::cursor(songit).add(SONG_NAME), name) {
                                    return ffi::transition_player_transition_to_song(
                                        this.add(SOUNDTRACK_TRANSITION_PLAYER),
                                        view::cursor(songit),
                                    );
                                }
                            }
                            {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::normal_iterator_next_2(dst, songit, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::rb_tree_iterator_next(dst, musicit, 0i32);
                    });
                }
            }
        }
        loop {
            {
                static WARNED: crate::switch::Switch = crate::switch::Switch::new(false);
                if !WARNED.get() && !WARNED.replace(true) {
                    {
                        crate::logging::Line::new(WARNING, b"__", b"soundtrack.cpp", 949)
                            .bytes(b"Did not find song \x22")
                            .text(name)
                            .bytes(b"\x22")
                            .newline();
                    }
                }
            }
            if !false {
                break;
            }
        }
        false
    }
}

// Soundtrack::SetSong
pub(crate) unsafe extern "C" fn soundtrack_set_song(this: Ptr, name: Ptr) -> bool {
    unsafe {
        let musicit_storage = std::pin::pin!(Storage::<8>::new(None));
        let musicit = musicit_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    musicit,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    musicit,
                    tmp_3.create(|dst| {
                        ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                )
            } {
                {
                    let songit_storage = std::pin::pin!(Storage::<8>::new(None));
                    let songit = songit_storage.create(|dst| {
                        ffi::init_normal_iterator_2(dst);
                    });
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign_2(
                                songit,
                                tmp_4.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(songit)
                                != view::cursor(tmp_6.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(view::cursor(songit).add(SONG_NAME), name) {
                                    return ffi::transition_player_set_song(
                                        this.add(SOUNDTRACK_TRANSITION_PLAYER),
                                        view::cursor(songit),
                                    );
                                }
                            }
                            {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::normal_iterator_next_2(dst, songit, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::rb_tree_iterator_next(dst, musicit, 0i32);
                    });
                }
            }
        }
        false
    }
}

// Soundtrack::SetLayerGain
pub(crate) unsafe extern "C" fn soundtrack_set_layer_gain(this: Ptr, layer: Ptr, v: f32) {
    unsafe {
        ffi::transition_player_set_layer_gain(this.add(SOUNDTRACK_TRANSITION_PLAYER), layer, v);
    }
}

// Soundtrack::GetSongName
pub(crate) unsafe extern "C" fn soundtrack_get_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_song_name(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::GetSongType
pub(crate) unsafe extern "C" fn soundtrack_get_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_song_type(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::GetNextSongName
pub(crate) unsafe extern "C" fn soundtrack_get_next_song_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_next_song_name(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::GetNextSongType
pub(crate) unsafe extern "C" fn soundtrack_get_next_song_type(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_next_song_type(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::GetSong
pub(crate) unsafe extern "C" fn soundtrack_get_song(output: Ptr, this: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let musicit_storage = std::pin::pin!(Storage::<8>::new(None));
        let musicit = musicit_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    musicit,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    musicit,
                    tmp_3.create(|dst| {
                        ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                    }),
                )
            } {
                {
                    let songit_storage = std::pin::pin!(Storage::<8>::new(None));
                    let songit = songit_storage.create(|dst| {
                        ffi::init_normal_iterator_2(dst);
                    });
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::normal_iterator_assign_2(
                                songit,
                                tmp_4.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(songit)
                                != view::cursor(tmp_6.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            ffi::rb_tree_iterator_get_2(musicit)
                                                .add(PAIR_SECOND_2)
                                                .add(MUSIC_SONGS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                if ffi::std_equal_2(view::cursor(songit).add(SONG_NAME), name) {
                                    ffi::init_song_2(output, view::cursor(songit));
                                    return output;
                                }
                            }
                            {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::normal_iterator_next_2(dst, songit, 0i32);
                                });
                            }
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::rb_tree_iterator_next(dst, musicit, 0i32);
                    });
                }
            }
        }
        loop {
            {
                static WARNED: crate::switch::Switch = crate::switch::Switch::new(false);
                if !WARNED.get() && !WARNED.replace(true) {
                    {
                        crate::logging::Line::new(WARNING, b"__", b"soundtrack.cpp", 1003)
                            .bytes(b"Did not find song \x22")
                            .text(name)
                            .bytes(b"\x22")
                            .newline();
                    }
                }
            }
            if !false {
                break;
            }
        }
        ffi::init_song(output);
        output
    }
}

// Soundtrack::GetLayerGains
pub(crate) unsafe extern "C" fn soundtrack_get_layer_gains(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_layer_gains(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::GetLayerNames
pub(crate) unsafe extern "C" fn soundtrack_get_layer_names(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::transition_player_get_layer_names(output, this.add(SOUNDTRACK_TRANSITION_PLAYER));
        output
    }
}

// Soundtrack::PostProcessVolume
pub(crate) unsafe extern "C" fn soundtrack_post_process_volume(this: Ptr, buffer: Ptr) {
    unsafe {
        ffi::lich_master_gain(
            buffer,
            this.add(SOUNDTRACK_CURRENT_VOLUME_STEP),
            this.add(SOUNDTRACK_VOLUME_START),
            *this.add(SOUNDTRACK_VOLUME_TARGET).cast::<f32>(),
            *this.add(SOUNDTRACK_VOLUME_CHANGE_PER_SECOND).cast::<f32>(),
        );
    }
}

// Soundtrack::Dispose
pub(crate) unsafe extern "C" fn soundtrack_dispose(_this: Ptr) {
    {}
}

// Soundtrack::update
pub(crate) unsafe extern "C" fn soundtrack_update(this: Ptr, buffer: Ptr) {
    unsafe {
        let mut hbs_storage = Box::pin(Storage::<32800>::new(None));
        let hbs_storage = hbs_storage.as_mut();
        let hbs = hbs_storage.create(|dst| {
            ffi::init_high_res_buffer_segment(dst);
        });
        let mix = || {
            ffi::transition_player_update(this.add(SOUNDTRACK_TRANSITION_PLAYER), hbs);
            ffi::soundtrack_post_process_volume(this, hbs);
        };
        let has_samples = || {
            *hbs.add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() != 0
                && *hbs.add(HIGH_RES_BUFFER_SEGMENT_CHANNELS).cast::<u64>() != 0
        };
        mix();
        if crate::globals::SOUND_ENABLE_LAYERED_SOUNDTRACK_LIMITER.get() {
            let limiter = this.add(SOUNDTRACK_LIMITER);
            let valid_input = has_samples();
            ffi::limiter_audio_filter_step(limiter, hbs);
            // The limiter retains a block for lookahead. During priming
            // the first valid input has no predecessor to send to OpenAL.
            // Mix one more block so the first output contains that initial
            // audio. Do not retry an empty source or discard its diagnostic.
            if valid_input && !has_samples() {
                ffi::init_high_res_buffer_segment(hbs);
                mix();
                ffi::limiter_audio_filter_step(limiter, hbs);
            }
        }
        if has_samples() {
            let bs_storage = std::pin::pin!(Storage::<16416>::new(None));
            let bs = bs_storage.create(|dst| {
                ffi::init_buffer_segment(dst);
            });
            ffi::to_buffer_segment(bs, hbs);
            if ffi::buffer_segment_full_sample_count(bs) == (0i32 as u64) {
                {
                    crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 1037)
                        .bytes(b"Feeding a null buffer to soundtrack")
                        .newline();
                }
                ffi::memset(bs.add(BUFFER_SEGMENT_BUF), 0i32, 16384u64);
                *bs.add(BUFFER_SEGMENT_CHANNELS).cast::<u64>() = 2i32 as u64;
                *bs.add(BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>() = 44100i32 as u64;
                *bs.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() = 16384u64;
            }
            ffi::al_audio_buffer_buffer_data(
                ffi::reference_counter_get_3(buffer),
                if *bs.add(BUFFER_SEGMENT_CHANNELS).cast::<u64>() == (1i32 as u64) {
                    4353i32
                } else {
                    4355i32
                },
                bs.add(BUFFER_SEGMENT_BUF),
                *bs.add(BUFFER_SEGMENT_DATA_SIZE).cast::<u64>() as i32,
                *bs.add(BUFFER_SEGMENT_SAMPLE_RATE).cast::<u64>() as i32,
            );
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 1046)
                    .bytes(b"Unable to stream data from file")
                    .newline();
            }
        }
    }
}

// Soundtrack::required_buffers
pub(crate) unsafe extern "C" fn soundtrack_required_buffers(_this: Ptr) -> u64 {
    4i32 as u64
}

// Soundtrack::Stop
pub(crate) unsafe extern "C" fn soundtrack_stop(this: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 1055)
                .bytes(b"Stopping playing")
                .newline();
        }
        // Reset all cursors, queued songs and the temporary mixer together.
        let player = this.add(SOUNDTRACK_TRANSITION_PLAYER);
        ffi::drop_transition_player(player);
        ffi::init_transition_player(player, this);
    }
}

// Soundtrack::Soundtrack
pub(crate) unsafe extern "C" fn initialize_soundtrack_soundtrack(this: Ptr, volume: f32) {
    unsafe {
        *this.add(SOUNDTRACK_CURRENT_VOLUME_STEP).cast::<i32>() = 0i32;
        *this.add(SOUNDTRACK_VOLUME_CHANGE_PER_SECOND).cast::<f32>() = 1.0f32;
        *this.add(SOUNDTRACK_VOLUME_START).cast::<f32>() = volume;
        *this.add(SOUNDTRACK_VOLUME_TARGET).cast::<f32>() = volume;
    }
}

// Soundtrack::AddMusic
pub(crate) unsafe extern "C" fn soundtrack_add_music(this: Ptr, path: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"soundtrack.cpp", 1071)
                .bytes(b"Adding music sheet:")
                .path(&*(path).cast::<crate::AssetPath>())
                .newline();
        }
        let parser_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_music_xml_parser)));
        let parser = parser_storage.create(|dst| {
            ffi::init_music_xml_parser(dst);
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_4(
                tmp_3.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        this.add(SOUNDTRACK_MUSIC),
                        tmp_2.create(|dst| {
                            ffi::path_get_original_path_str(dst, path);
                        }),
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                }),
            )
        } {
            if {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::music_xml_parser_load(
                    parser,
                    tmp_5.create(|dst| {
                        ffi::path_get_full_path_str(dst, path);
                    }),
                ) == 0u32
            } {
                let musit_storage = std::pin::pin!(Storage::<8>::new(None));
                let musit = musit_storage.create(|dst| {
                    ffi::init_rb_tree_iterator(dst);
                });
                {
                    {
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            musit,
                            tmp_6.create(|dst| {
                                ffi::map_begin(dst, this.add(SOUNDTRACK_MUSIC));
                            }),
                        );
                    }
                    'cycle_1: while {
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_3(
                            musit,
                            tmp_7.create(|dst| {
                                ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                            }),
                        )
                    } {
                        {
                            let mut replace: bool = false;
                            {
                                let range4: Ptr =
                                    parser.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS);
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<400>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<400>(range4).last);
                                });
                                while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let song: Ptr = view::cursor(begin4);
                                        {
                                            {
                                                let mut old_i: u64 = 0i32 as u64;
                                                'cycle_3: while old_i
                                                    < view::elements::<400>(
                                                        ffi::rb_tree_iterator_get_2(musit)
                                                            .add(PAIR_SECOND_2)
                                                            .add(MUSIC_SONGS),
                                                    )
                                                    .len()
                                                {
                                                    {
                                                        if ffi::strmtch(
                                                            song.add(SONG_NAME),
                                                            (view::elements::<400>(
                                                                ffi::rb_tree_iterator_get_2(musit)
                                                                    .add(PAIR_SECOND_2)
                                                                    .add(MUSIC_SONGS),
                                                            )
                                                            .get(old_i))
                                                            .add(SONG_NAME),
                                                        ) {
                                                            {
                                                                crate::logging::Line::new(WARNING, b"__", b"soundtrack.cpp", 1082)
                                                                    .bytes(b"Track ")
                                                                    .c_string(song.add(SONG_NAME))
                                                                    .bytes(b" already found in ")
                                                                    .text(ffi::rb_tree_iterator_get_2(musit).add(PAIR_FIRST))
                                                                    .bytes(b", old music set will be overwritten")
                                                                    .newline();
                                                            }
                                                            replace = true;
                                                            if {
                                                                let tmp_9 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                let tmp_10 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::std_equal(
                                                                    tmp_9.create(|dst|{
                                                                        ffi::transition_player_get_song_name(dst, this.add(SOUNDTRACK_TRANSITION_PLAYER));
                                                                    }),
                                                                     tmp_10.create(|dst|{ffi::init_basic_string(dst, song.add(SONG_NAME));})
                                                                )
                                                            } {
                                                                ffi::soundtrack_stop(this);
                                                            }
                                                            break 'cycle_3;
                                                        }
                                                    }
                                                    old_i = old_i.wrapping_add(1u64);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 400);
                                }
                            }
                            // Loop to print all track collisions, but break here
                            if replace {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_12.create(|dst| {
                                        ffi::map_erase(
                                            dst,
                                            this.add(SOUNDTRACK_MUSIC),
                                            tmp_11.create(|dst| {
                                                copy_bytes(musit, dst, 8);
                                            }),
                                        );
                                    });
                                }
                                break 'cycle_1;
                            }
                        }
                        ffi::rb_tree_iterator_next_2(musit);
                    }
                }
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::music_assign(
                        ffi::map_at_3(
                            this.add(SOUNDTRACK_MUSIC),
                            tmp_13.create(|dst| {
                                ffi::path_get_original_path_str(dst, path);
                            }),
                        ),
                        parser.add(MUSIC_XML_PARSER_MUSIC),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundtrack.cpp", 1101)
                        .bytes(b"Unable to load music file ")
                        .path(&*(path).cast::<crate::AssetPath>())
                        .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"soundtrack.cpp", 1104)
                    .bytes(b"Music is already loaded, will not reload: ")
                    .path(&*(path).cast::<crate::AssetPath>())
                    .newline();
            }
        }
    }
}

// Soundtrack::RemoveMusic
pub(crate) unsafe extern "C" fn soundtrack_remove_music(this: Ptr, path: Ptr) {
    unsafe {
        let musit_storage = std::pin::pin!(Storage::<8>::new(None));
        let musit = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            musit_storage.create(|dst| {
                ffi::map_find_2(
                    dst,
                    this.add(SOUNDTRACK_MUSIC),
                    tmp.create(|dst| {
                        ffi::path_get_original_path_str(dst, path);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_3(
                musit,
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, this.add(SOUNDTRACK_MUSIC));
                }),
            )
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(SOUNDTRACK_MUSIC),
                        tmp_3.create(|dst| {
                            copy_bytes(musit, dst, 8);
                        }),
                    );
                });
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"soundtrack.cpp", 1114)
                    .bytes(b"Tried to remove not loaded music file: ")
                    .path(&*(path).cast::<crate::AssetPath>())
                    .newline();
            }
        }
    }
}

// Soundtrack::KeepPlaying
pub(crate) unsafe extern "C" fn soundtrack_keep_playing(_this: Ptr) -> bool {
    true
}

// Soundtrack::GetPosition
pub(crate) unsafe extern "C" fn soundtrack_get_position(_this: Ptr, p: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(p);
        }
        false
    }
}

// Soundtrack::GetDirection
pub(crate) unsafe extern "C" fn soundtrack_get_direction(_this: Ptr, p: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(p);
        }
    }
}

// Soundtrack::GetVelocity
pub(crate) unsafe extern "C" fn soundtrack_get_velocity(_this: Ptr) -> Ptr {
    unsafe {
        static ONCE_V: OnceValue<12> = OnceValue::new(None);
        let v = ONCE_V.get(|dst| {
            (view::Components::<3>::splat(0.0f32)).store(dst);
        });
        v
    }
}

// Soundtrack::GetPosition
pub(crate) unsafe extern "C" fn soundtrack_get_position_2(
    _this: Ptr,
) -> crate::view::Components<3> {
    view::Components::splat(0.0)
}

// Soundtrack::GetOcclusionPosition
pub(crate) unsafe extern "C" fn soundtrack_get_occlusion_position(
    _this: Ptr,
) -> crate::view::Components<3> {
    view::Components::splat(0.0)
}

// Soundtrack::GetPriority
pub(crate) unsafe extern "C" fn soundtrack_get_priority(_this: Ptr) -> u8 {
    1i32.wrapping_neg() as u8
}

// Soundtrack::SetVolume
pub(crate) unsafe extern "C" fn soundtrack_set_volume(this: Ptr, mut volume: f32) {
    unsafe {
        if volume > 1.0f32 {
            volume = 1.0f32;
        }
        if volume < 0.0f32 {
            volume = 0.0f32;
        }
        *this.add(SOUNDTRACK_CURRENT_VOLUME_STEP).cast::<i32>() = 0i32;
        *this.add(SOUNDTRACK_VOLUME_TARGET).cast::<f32>() = volume;
    }
}

// Soundtrack::IsTransient
pub(crate) unsafe extern "C" fn soundtrack_is_transient(_this: Ptr) -> bool {
    false
}

// The music XML format identifies a track by name even when its
// file, gain or section list changes.
unsafe fn different_segment(a: Ptr, b: Ptr) -> bool {
    unsafe { !ffi::strmtch(a.add(SEGMENT_NAME), b.add(SEGMENT_NAME)) }
}

// The music XML format identifies a track by name even when its
// file, gain or section list changes.
unsafe fn different_song(a: Ptr, b: Ptr) -> bool {
    unsafe { !ffi::strmtch(a.add(SONG_NAME), b.add(SONG_NAME)) }
}
