// ABI storage, native library calls and class dispatch for Sound/soundtrack.
// Game logic lives in ../src/sound/soundtrack.rs.
#include "support.h"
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
#include "soundtrack.h"

#include <Sound/Loader/void_loader.h>
#include <Sound/Loader/ogg_loader.h>

#include <Logging/logdata.h>
#include <Utility/strings.h>

#include <algorithm>
#include <cmath>

static_assert(sizeof(HighResBufferSegment)==32800 && sizeof(BufferSegment)==16416 &&
              sizeof(TransitionMixer)==16 && sizeof(LimiterAudioFilter)==65616,
              "PCM ABI mismatch");
namespace { namespace check_PLAYED_INTERFACE_OWNER { using lc_type=PlayedInterface; static_assert(__builtin_offsetof(lc_type, owner)==8, "Check PLAYED_INTERFACE_OWNER offset"); } }
namespace { namespace check_PLAYED_SONG_INTERFACE_SONG { using lc_type=PlayedSongInterface; static_assert(__builtin_offsetof(lc_type, song)==16, "Check PLAYED_SONG_INTERFACE_SONG offset"); } }
namespace { namespace check_SONG_NAME { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SONG_NAME offset"); } }
namespace { namespace check_SONG_TYPE { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, type)==64, "Check SONG_TYPE offset"); } }
namespace { namespace check_PLAYED_SEGMENT_OVERLAPPED_TRANSITION { using lc_type=Soundtrack::PlayedSegment; static_assert(__builtin_offsetof(lc_type, overlapped_transition)==320, "Check PLAYED_SEGMENT_OVERLAPPED_TRANSITION offset"); } }
namespace { namespace check_PLAYED_SEGMENT_STARTED { using lc_type=Soundtrack::PlayedSegment; static_assert(__builtin_offsetof(lc_type, started)==321, "Check PLAYED_SEGMENT_STARTED offset"); } }
namespace { namespace check_PLAYED_SEGMENT_SEGMENT { using lc_type=Soundtrack::PlayedSegment; static_assert(__builtin_offsetof(lc_type, segment)==32, "Check PLAYED_SEGMENT_SEGMENT offset"); } }
namespace { namespace check_SEGMENT_PATH { using lc_type=MusicXMLParser::Segment; static_assert(__builtin_offsetof(lc_type, path)==32, "Check SEGMENT_PATH offset"); } }
namespace { namespace check_PLAYED_SEGMENT_DATA { using lc_type=Soundtrack::PlayedSegment; static_assert(__builtin_offsetof(lc_type, data)==16, "Check PLAYED_SEGMENT_DATA offset"); } }
namespace { namespace check_BUFFER_SEGMENT_CHANNELS { using lc_type=BufferSegment; static_assert(__builtin_offsetof(lc_type, channels)==8, "Check BUFFER_SEGMENT_CHANNELS offset"); } }
namespace { namespace check_BUFFER_SEGMENT_SAMPLE_RATE { using lc_type=BufferSegment; static_assert(__builtin_offsetof(lc_type, sample_rate)==0, "Check BUFFER_SEGMENT_SAMPLE_RATE offset"); } }
namespace { namespace check_BUFFER_SEGMENT_DATA_SIZE { using lc_type=BufferSegment; static_assert(__builtin_offsetof(lc_type, data_size)==16, "Check BUFFER_SEGMENT_DATA_SIZE offset"); } }
namespace { namespace check_BUFFER_SEGMENT_BUF { using lc_type=BufferSegment; static_assert(__builtin_offsetof(lc_type, buf)==28, "Check BUFFER_SEGMENT_BUF offset"); } }
namespace { namespace check_BUFFER_SEGMENT_ERROR_CODE { using lc_type=BufferSegment; static_assert(__builtin_offsetof(lc_type, error_code)==24, "Check BUFFER_SEGMENT_ERROR_CODE offset"); } }
namespace { namespace check_SEGMENT_NAME { using lc_type=MusicXMLParser::Segment; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SEGMENT_NAME offset"); } }
namespace { namespace check_PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT { using lc_type=Soundtrack::PlayedSegmentedSong; static_assert(__builtin_offsetof(lc_type, currentSegment)==416, "Check PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT offset"); } }
namespace { namespace check_PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE { using lc_type=Soundtrack::PlayedSegmentedSong; static_assert(__builtin_offsetof(lc_type, segmentQueue)==744, "Check PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE offset"); } }
namespace { namespace check_PLAYED_SEGMENTED_SONG_MIXER { using lc_type=Soundtrack::PlayedSegmentedSong; static_assert(__builtin_offsetof(lc_type, mixer)==824, "Check PLAYED_SEGMENTED_SONG_MIXER offset"); } }
namespace { namespace check_HIGH_RES_BUFFER_SEGMENT_DATA_SIZE { using lc_type=HighResBufferSegment; static_assert(__builtin_offsetof(lc_type, data_size)==16, "Check HIGH_RES_BUFFER_SEGMENT_DATA_SIZE offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_STARTED { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, started)==432, "Check PLAYED_SINGLE_SONG_STARTED offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, current_volume_step)==436, "Check PLAYED_SINGLE_SONG_CURRENT_VOLUME_STEP offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, volume_change_per_second)==440, "Check PLAYED_SINGLE_SONG_VOLUME_CHANGE_PER_SECOND offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_TARGET_GAIN { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, target_gain)==444, "Check PLAYED_SINGLE_SONG_TARGET_GAIN offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_FROM_GAIN { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, from_gain)==448, "Check PLAYED_SINGLE_SONG_FROM_GAIN offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_CURRENT_GAIN { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, current_gain)==452, "Check PLAYED_SINGLE_SONG_CURRENT_GAIN offset"); } }
namespace { namespace check_SONG_FILE_PATH { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, file_path)==96, "Check SONG_FILE_PATH offset"); } }
namespace { namespace check_PLAYED_SINGLE_SONG_DATA { using lc_type=Soundtrack::PlayedSingleSong; static_assert(__builtin_offsetof(lc_type, data)==416, "Check PLAYED_SINGLE_SONG_DATA offset"); } }
namespace { namespace check_PLAYED_LAYERED_SONG_PCM_COUNT { using lc_type=Soundtrack::PlayedLayeredSong; static_assert(__builtin_offsetof(lc_type, pcm_count)==440, "Check PLAYED_LAYERED_SONG_PCM_COUNT offset"); } }
namespace { namespace check_PLAYED_LAYERED_SONG_PCM_POS { using lc_type=Soundtrack::PlayedLayeredSong; static_assert(__builtin_offsetof(lc_type, pcm_pos)==448, "Check PLAYED_LAYERED_SONG_PCM_POS offset"); } }
namespace { namespace check_PLAYED_LAYERED_SONG_SAMPLE_RATE { using lc_type=Soundtrack::PlayedLayeredSong; static_assert(__builtin_offsetof(lc_type, sample_rate)==456, "Check PLAYED_LAYERED_SONG_SAMPLE_RATE offset"); } }
namespace { namespace check_PLAYED_LAYERED_SONG_CHANNELS { using lc_type=Soundtrack::PlayedLayeredSong; static_assert(__builtin_offsetof(lc_type, channels)==460, "Check PLAYED_LAYERED_SONG_CHANNELS offset"); } }
namespace { namespace check_SONG_SONGREFS { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, songrefs)==376, "Check SONG_SONGREFS offset"); } }
namespace { namespace check_SONG_REF_NAME { using lc_type=MusicXMLParser::SongRef; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SONG_REF_NAME offset"); } }
namespace { namespace check_PLAYED_LAYERED_SONG_SUBSONGS { using lc_type=Soundtrack::PlayedLayeredSong; static_assert(__builtin_offsetof(lc_type, subsongs)==416, "Check PLAYED_LAYERED_SONG_SUBSONGS offset"); } }
namespace { namespace check_HIGH_RES_BUFFER_SEGMENT_BUF { using lc_type=HighResBufferSegment; static_assert(__builtin_offsetof(lc_type, buf)==28, "Check HIGH_RES_BUFFER_SEGMENT_BUF offset"); } }
namespace { namespace check_HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE { using lc_type=HighResBufferSegment; static_assert(__builtin_offsetof(lc_type, sample_rate)==0, "Check HIGH_RES_BUFFER_SEGMENT_SAMPLE_RATE offset"); } }
namespace { namespace check_HIGH_RES_BUFFER_SEGMENT_CHANNELS { using lc_type=HighResBufferSegment; static_assert(__builtin_offsetof(lc_type, channels)==8, "Check HIGH_RES_BUFFER_SEGMENT_CHANNELS offset"); } }
namespace { namespace check_TRANSITION_PLAYER_PLAYING { using lc_type=Soundtrack::TransitionPlayer; static_assert(__builtin_offsetof(lc_type, playing)==64, "Check TRANSITION_PLAYER_PLAYING offset"); } }
namespace { namespace check_TRANSITION_PLAYER_SONG_QUEUE { using lc_type=Soundtrack::TransitionPlayer; static_assert(__builtin_offsetof(lc_type, songQueue)==104, "Check TRANSITION_PLAYER_SONG_QUEUE offset"); } }
namespace { namespace check_TRANSITION_PLAYER_CURRENT_SONG { using lc_type=Soundtrack::TransitionPlayer; static_assert(__builtin_offsetof(lc_type, currentSong)==88, "Check TRANSITION_PLAYER_CURRENT_SONG offset"); } }
namespace { namespace check_TRANSITION_PLAYER_MIXER { using lc_type=Soundtrack::TransitionPlayer; static_assert(__builtin_offsetof(lc_type, mixer)==72, "Check TRANSITION_PLAYER_MIXER offset"); } }
namespace { namespace check_TRANSITION_PLAYER_STORED_PCM_POS { using lc_type=Soundtrack::TransitionPlayer; static_assert(__builtin_offsetof(lc_type, stored_pcm_pos)==16, "Check TRANSITION_PLAYER_STORED_PCM_POS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, long>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SONG_SEGMENTS { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, segments)==352, "Check SONG_SEGMENTS offset"); } }
namespace { namespace check_SOUNDTRACK_TRANSITION_PLAYER { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, transitionPlayer)==65728, "Check SOUNDTRACK_TRANSITION_PLAYER offset"); } }
namespace { namespace check_SOUNDTRACK_MUSIC { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, music)==64, "Check SOUNDTRACK_MUSIC offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, MusicXMLParser::Music>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_MUSIC_SONGS { using lc_type=MusicXMLParser::Music; static_assert(__builtin_offsetof(lc_type, songs)==0, "Check MUSIC_SONGS offset"); } }
namespace { namespace check_SOUNDTRACK_CURRENT_VOLUME_STEP { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, current_volume_step)==65912, "Check SOUNDTRACK_CURRENT_VOLUME_STEP offset"); } }
namespace { namespace check_SOUNDTRACK_VOLUME_START { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, volume_start)==65920, "Check SOUNDTRACK_VOLUME_START offset"); } }
namespace { namespace check_SOUNDTRACK_VOLUME_TARGET { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, volume_target)==65924, "Check SOUNDTRACK_VOLUME_TARGET offset"); } }
namespace { namespace check_SOUNDTRACK_VOLUME_CHANGE_PER_SECOND { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, volume_change_per_second)==65916, "Check SOUNDTRACK_VOLUME_CHANGE_PER_SECOND offset"); } }
namespace { namespace check_SOUNDTRACK_LIMITER { using lc_type=Soundtrack; static_assert(__builtin_offsetof(lc_type, limiter)==112, "Check SOUNDTRACK_LIMITER offset"); } }
namespace { namespace check_MUSIC_XML_PARSER_MUSIC { using lc_type=MusicXMLParser; static_assert(__builtin_offsetof(lc_type, music)==8, "Check MUSIC_XML_PARSER_MUSIC offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, MusicXMLParser::Music>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
static_assert(std::has_virtual_destructor<Soundtrack::PlayedSegment>::value, "Check Soundtrack::PlayedSegment destruction");
static_assert(
    sizeof(MusicXMLParser::Song)==400 &&
    __builtin_offsetof(MusicXMLParser::Song,segments)==352 &&
    std::is_trivially_destructible<decltype(MusicXMLParser::Song::segments)::value_type>::value &&
    sizeof(decltype(MusicXMLParser::Song::segments))==24 &&
    alignof(decltype(MusicXMLParser::Song::segments)::value_type)<=alignof(long double) &&
    __builtin_offsetof(MusicXMLParser::Song,songrefs)==376 &&
    std::is_trivially_destructible<decltype(MusicXMLParser::Song::songrefs)::value_type>::value &&
    sizeof(decltype(MusicXMLParser::Song::songrefs))==24 &&
    alignof(decltype(MusicXMLParser::Song::songrefs)::value_type)<=alignof(long double), "Check MusicXMLParser::Song destruction");
static_assert(sizeof(Soundtrack::PlayedSingleSong)==456 && alignof(Soundtrack::PlayedSingleSong)<=alignof(long double), "Check Soundtrack::PlayedSingleSong allocation");
static_assert(sizeof(Soundtrack::PlayedSegmentedSong)==840 && alignof(Soundtrack::PlayedSegmentedSong)<=alignof(long double), "Check Soundtrack::PlayedSegmentedSong allocation");
static_assert(std::has_virtual_destructor<Soundtrack::TransitionPlayer>::value, "Check Soundtrack::TransitionPlayer destruction");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"


#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(audio, base_loader_get_channels, baseLoader, &baseLoader::get_channels, LichField::wide);
LICH_SLOT(audio, base_loader_get_pcm_pos, baseLoader, &baseLoader::get_pcm_pos, LichField::wide);
LICH_SLOT(audio, base_loader_get_sample_count, baseLoader, &baseLoader::get_sample_count, LichField::wide);
LICH_SLOT(audio, base_loader_get_sample_rate, baseLoader, &baseLoader::get_sample_rate, LichField::word);
LICH_SLOT(audio, base_loader_is_at_end, baseLoader, &baseLoader::is_at_end, LichField::flag);
LICH_SLOT(audio, base_loader_rewind, baseLoader, &baseLoader::rewind, LichField::word);
LICH_SLOT(audio, base_loader_set_pcm_pos, baseLoader, &baseLoader::set_pcm_pos, LichField::none, LichField::wide);
LICH_SLOT(audio, base_loader_stream_buffer_int16, baseLoader, &baseLoader::stream_buffer_int16, LichField::word, LichField::address, LichField::word);
LICH_SLOT(audio, played_interface_channels, PlayedInterface, &PlayedInterface::Channels, LichField::word);
LICH_SLOT(audio, played_interface_get_pcm_count, PlayedInterface, &PlayedInterface::GetPCMCount, LichField::wide);
LICH_SLOT(audio, played_interface_get_pcm_pos, PlayedInterface, &PlayedInterface::GetPCMPos, LichField::wide);
LICH_SLOT(audio, played_interface_sample_rate, PlayedInterface, &PlayedInterface::SampleRate, LichField::word);
LICH_SLOT(audio, played_interface_set_pcm_pos, PlayedInterface, &PlayedInterface::SetPCMPos, LichField::none, LichField::wide);
LICH_SLOT(audio, played_interface_update, PlayedInterface, &PlayedInterface::update, LichField::none, LichField::address);
LICH_SLOT(audio, played_song_interface_get_gain, PlayedSongInterface, &PlayedSongInterface::GetGain, LichField::scalar);
LICH_SLOT(audio, played_song_interface_is_at_end, PlayedSongInterface, &PlayedSongInterface::IsAtEnd, LichField::flag);
LICH_SLOT(audio, played_song_interface_rewind, PlayedSongInterface, &PlayedSongInterface::Rewind, LichField::none);
LICH_SLOT(audio, played_song_interface_set_gain, PlayedSongInterface, &PlayedSongInterface::SetGain, LichField::none, LichField::scalar);
LICH_SLOT(resources, music_xml_parser_load, MusicXMLParser, &MusicXMLParser::Load, LichField::word, LichField::address);

static_assert(sizeof(Soundtrack::PlayedLayeredSong)==472 && alignof(Soundtrack::PlayedLayeredSong)<=alignof(long double));

static_assert(sizeof(HighResBufferSegment)==32800 && sizeof(Soundtrack::PlayedSegment)==328 &&
    sizeof(ReferenceCounter<PlayedSongInterface>)==16 &&
    offsetof(PlayedInterface,owner)==8 && offsetof(Soundtrack::PlayedSegment,data)==16 &&
    offsetof(Soundtrack::PlayedSegment,segment)==32 && offsetof(Soundtrack::PlayedSegment,started)==321);

static_assert(sizeof(Soundtrack)==65928 && sizeof(Soundtrack::TransitionPlayer)==184);
static_assert(sizeof(PlayedSongInterface)==416 && sizeof(LimiterAudioFilter)==65616);
static_assert(sizeof(TransitionMixer)==16 && sizeof(voidLoader)==8);
