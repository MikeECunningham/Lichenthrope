// ABI storage, native library calls and class dispatch for Sound/threaded_sound_wrapper.
// Game logic lives in ../src/sound/threaded_sound_wrapper.rs.
#include "support.h"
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
#include "threaded_sound_wrapper.h"

#include <Threading/thread_name.h>
#include <Threading/sdl_wrapper.h>

#include <Utility/assert.h>
#include <Utility/strings.h>

#include <Memory/allocation.h>
#include <Sound/sound.h>
#include <Logging/logdata.h>
#include <Internal/profiler.h>


// void ThreadedSoundDataBridge::SetHandleData( wrapper_sound_handle wsh, const SoundInstanceDataCopy &sidc ) {
//     mutex.lock();
//     data_copy_map[wsh] = sidc;
//     mutex.unlock();
// }


/*** Sound interface message implementation ***/

// Because this function is called every frame, it's a perfect candidate for
// dealing with return messages from the sound system into the main program thread.

namespace { namespace check_THREADED_SOUND_MESSAGE_DATALEN { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, datalen)==80, "Check THREADED_SOUND_MESSAGE_DATALEN offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_LOCAL_DATA { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, local_data)==4, "Check THREADED_SOUND_MESSAGE_LOCAL_DATA offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_DATA { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, data)==72, "Check THREADED_SOUND_MESSAGE_DATA offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_STRING_DATA { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, string_data)==104, "Check THREADED_SOUND_MESSAGE_STRING_DATA offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_TYPE { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, type)==0, "Check THREADED_SOUND_MESSAGE_TYPE offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_HAS_HANDLE { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, has_handle)==88, "Check THREADED_SOUND_MESSAGE_HAS_HANDLE offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_WSH { using lc_type=ThreadedSoundMessage; static_assert(__builtin_offsetof(lc_type, wsh)==96, "Check THREADED_SOUND_MESSAGE_WSH offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_MUTEX { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, mutex)==0, "Check THREADED_SOUND_DATA_BRIDGE_MUTEX offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_HANDLE_COUNTER { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, handle_counter)==40, "Check THREADED_SOUND_DATA_BRIDGE_HANDLE_COUNTER offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, handle_map)==48, "Check THREADED_SOUND_DATA_BRIDGE_HANDLE_MAP offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, data_copy_map)==96, "Check THREADED_SOUND_DATA_BRIDGE_DATA_COPY_MAP offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_SOUND_DATA { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, sound_data)==144, "Check THREADED_SOUND_DATA_BRIDGE_SOUND_DATA offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, available_devices)==424, "Check THREADED_SOUND_DATA_BRIDGE_AVAILABLE_DEVICES offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, preferred_device)==448, "Check THREADED_SOUND_DATA_BRIDGE_PREFERRED_DEVICE offset"); } }
namespace { namespace check_THREADED_SOUND_DATA_BRIDGE_USED_DEVICE { using lc_type=ThreadedSoundDataBridge; static_assert(__builtin_offsetof(lc_type, used_device)==480, "Check THREADED_SOUND_DATA_BRIDGE_USED_DEVICE offset"); } }
namespace { namespace check_SOUND_INSTANCE_DATA_COPY_NAME { using lc_type=SoundInstanceDataCopy; static_assert(__builtin_offsetof(lc_type, name)==8, "Check SOUND_INSTANCE_DATA_COPY_NAME offset"); } }
namespace { namespace check_SOUND_INSTANCE_DATA_COPY_TYPE { using lc_type=SoundInstanceDataCopy; static_assert(__builtin_offsetof(lc_type, type)==40, "Check SOUND_INSTANCE_DATA_COPY_TYPE offset"); } }
namespace { namespace check_SOUND_INSTANCE_DATA_COPY_ID { using lc_type=SoundInstanceDataCopy; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SOUND_INSTANCE_DATA_COPY_ID offset"); } }
namespace { namespace check_SOUND_INSTANCE_DATA_COPY_POSITION { using lc_type=SoundInstanceDataCopy; static_assert(__builtin_offsetof(lc_type, position)==48, "Check SOUND_INSTANCE_DATA_COPY_POSITION offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_QUEUE_MUTEX { using lc_type=ThreadedSoundMessageQueue; static_assert(__builtin_offsetof(lc_type, mutex)==80, "Check THREADED_SOUND_MESSAGE_QUEUE_MUTEX offset"); } }
namespace { namespace check_THREADED_SOUND_MESSAGE_QUEUE_MESSAGES { using lc_type=ThreadedSoundMessageQueue; static_assert(__builtin_offsetof(lc_type, messages)==0, "Check THREADED_SOUND_MESSAGE_QUEUE_MESSAGES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned long, unsigned long>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned long, unsigned long>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SOUND_DATA_COPY_CURRENT_SEGMENT { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, current_segment)==0, "Check SOUND_DATA_COPY_CURRENT_SEGMENT offset"); } }
namespace { namespace check_SOUND_DATA_COPY_CURRENT_SONG_NAME { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, current_song_name)==32, "Check SOUND_DATA_COPY_CURRENT_SONG_NAME offset"); } }
namespace { namespace check_SOUND_DATA_COPY_CURRENT_SONG_TYPE { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, current_song_type)==64, "Check SOUND_DATA_COPY_CURRENT_SONG_TYPE offset"); } }
namespace { namespace check_SOUND_DATA_COPY_CURRENT_LAYER_NAMES { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, current_layer_names)==232, "Check SOUND_DATA_COPY_CURRENT_LAYER_NAMES offset"); } }
namespace { namespace check_SOUND_DATA_COPY_CURRENT_LAYER_GAINS { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, current_layer_gains)==184, "Check SOUND_DATA_COPY_CURRENT_LAYER_GAINS offset"); } }
namespace { namespace check_SOUND_DATA_COPY_NEXT_SONG_NAME { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, next_song_name)==96, "Check SOUND_DATA_COPY_NEXT_SONG_NAME offset"); } }
namespace { namespace check_SOUND_DATA_COPY_NEXT_SONG_TYPE { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, next_song_type)==128, "Check SOUND_DATA_COPY_NEXT_SONG_TYPE offset"); } }
namespace { namespace check_SOUND_DATA_COPY_AMBIENT_TRIANGLES { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, ambient_triangles)==160, "Check SOUND_DATA_COPY_AMBIENT_TRIANGLES offset"); } }
namespace { namespace check_SOUND_SOURCE_INFO_NAME { using lc_type=SoundSourceInfo; static_assert(__builtin_offsetof(lc_type, name)==12, "Check SOUND_SOURCE_INFO_NAME offset"); } }
namespace { namespace check_AUDIO_EMITTER_DISPLAY_NAME { using lc_type=AudioEmitter; static_assert(__builtin_offsetof(lc_type, display_name)==24, "Check AUDIO_EMITTER_DISPLAY_NAME offset"); } }
namespace { namespace check_SOUND_SOURCE_INFO_POS { using lc_type=SoundSourceInfo; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SOUND_SOURCE_INFO_POS offset"); } }
namespace { namespace check_SOUND_DATA_COPY_SOUND_SOURCE { using lc_type=SoundDataCopy; static_assert(__builtin_offsetof(lc_type, sound_source)==256, "Check SOUND_DATA_COPY_SOUND_SOURCE offset"); } }
namespace { namespace check_THREADED_SOUND_THREAD { using lc_type=ThreadedSound; static_assert(__builtin_offsetof(lc_type, thread)==0, "Check THREADED_SOUND_THREAD offset"); } }
namespace { namespace check_THREADED_SOUND_INITIALIZED { using lc_type=ThreadedSound; static_assert(__builtin_offsetof(lc_type, initialized)==8, "Check THREADED_SOUND_INITIALIZED offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, play_past_tick)==200, "Check SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK offset"); } }
static_assert(
    sizeof(SoundDataCopy)==280 &&
    __builtin_offsetof(SoundDataCopy,current_segment)==0 &&
    sizeof(decltype(SoundDataCopy::current_segment))==32 &&
    __builtin_offsetof(SoundDataCopy,current_song_name)==32 &&
    sizeof(decltype(SoundDataCopy::current_song_name))==32 &&
    __builtin_offsetof(SoundDataCopy,current_song_type)==64 &&
    sizeof(decltype(SoundDataCopy::current_song_type))==32 &&
    __builtin_offsetof(SoundDataCopy,next_song_name)==96 &&
    sizeof(decltype(SoundDataCopy::next_song_name))==32 &&
    __builtin_offsetof(SoundDataCopy,next_song_type)==128 &&
    sizeof(decltype(SoundDataCopy::next_song_type))==32 &&
    __builtin_offsetof(SoundDataCopy,current_layer_gains)==184 &&
    sizeof(decltype(SoundDataCopy::current_layer_gains))==48, "Check sound_data_copy defaults");
static_assert(sizeof(ThreadedSoundMessage)==112, "Check ThreadedSoundMessage destruction");
static_assert(sizeof(Sound)==66368 && alignof(Sound)<=alignof(long double), "Check Sound allocation");
static_assert(sizeof(SoundSourceInfo)==140, "Check sound_source_info defaults");
static_assert(sizeof(std::thread)==8, "Check thread defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<AudioEmitter *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<unsigned long, SoundInstanceDataCopy>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned long, unsigned long>) == 48, "container ABI");
static_assert(sizeof(std::vector<AmbientTriangle>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<unsigned long, unsigned long>>::Node)==48 && sizeof(lc::TreeLayout<std::map<unsigned long, unsigned long>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned long, unsigned long>>::Value,second)==8, "Rust Tree node");


static_assert(sizeof(Path) == 4108 && std::is_trivially_destructible<Path>::value, "Rust allocation layout");

static_assert(sizeof(SoundInstanceDataCopy) == 60, "Rust construction layout");

static_assert(sizeof(ThreadedSoundDataBridge)==512 && sizeof(ThreadedSoundMessageQueue)==120 &&
    sizeof(SoundInstanceDataCopy)==60 && sizeof(SoundSourceInfo)==140 && sizeof(AmbientTriangle)==104 &&
    offsetof(ThreadedSoundMessageQueue,mutex)==80 && offsetof(ThreadedSoundDataBridge,sound_data)==144);

static_assert(sizeof(ThreadedSound)==16 && sizeof(SoundDataCopy)==280);
static_assert(sizeof(Path)==4108 && std::is_trivially_copyable<Path>::value);
