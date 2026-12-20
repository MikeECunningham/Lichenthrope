// ABI storage, native library calls and class dispatch for Sound/sound.
// Game logic lives in ../src/sound/sound.rs.
#include "support.h"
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

#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <Internal/datemodified.h>
#include <Internal/timer.h>
#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/common.h>

#include <Sound/sound.h>
#include <Asset/Asset/soundgroup.h>
#include <Physics/bulletworld.h>
#include <GUI/gui.h>
#include <Logging/logdata.h>
#include <Threading/sdl_wrapper.h>

#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
#endif

#include <sstream>

const bool kSoundOcclusionEnabled = false;  // Disabled for now because of a problem with ambient triangles getting occluded (e.g. crowd on stucco arena)


//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

#define REF_DISTANCE 1.0f
// #define REF_DISTANCE 8.0f

/*
std::string Sound::GetGroupPath(const std::string &path){
    SoundGroupRef sgr = SoundGroups::Instance()->ReturnRef(path);
    return sgr->GetSoundPath();
}
*/

/*
 * For this function to work correctly in the future it'll have to use the bullet_world reference indirectly
 * (as the sound system is run in a separate thread).
 *
void Sound::UpdateSoundOcclusion(void (OcclusionCheck*) (int sound_uid, vec3 from, vec3 to)) {
    if(kSoundOcclusionEnabled){
        const vec3 &listener_pos = m_audio.listener_pos;

        std::vector<AudioEmitter*> sounds = m_audio.GetActiveSounds();

        for(unsigned i=0; i<sounds.size(); ++i){
            if(!(sounds[i]->flags() & SoundFlags::kNoOcclusion)){
                const vec3& sound_pos = sounds[i]->GetOcclusionPosition();
                bool occluded = bullet_world->CheckRayCollision(listener_pos, sound_pos);
                if(occluded){
                    sounds[i]->SetVolumeMult(_occluded_sound_mult);
                } else {
                    sounds[i]->SetVolumeMult(1.0f);
                }
            }
        }
    }
}
*/

namespace { namespace check_SOUND_M_LAST_GAME_TIME_SCALE { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_last_game_time_scale)==0, "Check SOUND_M_LAST_GAME_TIME_SCALE offset"); } }
namespace { namespace check_SOUND_M_LAST_GAME_TIMESTEP { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_last_game_timestep)==4, "Check SOUND_M_LAST_GAME_TIMESTEP offset"); } }
namespace { namespace check_SOUND_M_ACCUM_GAME_TIMESTEP { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_accum_game_timestep)==8, "Check SOUND_M_ACCUM_GAME_TIMESTEP offset"); } }
namespace { namespace check_SOUND_M_AUDIO { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_audio)==16, "Check SOUND_M_AUDIO offset"); } }
namespace { namespace check_SOUND_M_SOUNDTRACK { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_soundtrack)==384, "Check SOUND_M_SOUNDTRACK offset"); } }
namespace { namespace check_SOUND_M_AIR_WHOOSH_SOUND { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, m_air_whoosh_sound)==66312, "Check SOUND_M_AIR_WHOOSH_SOUND offset"); } }
namespace { namespace check_SOUND_WHOOSH_ACTIVE_COUNTDOWN { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, whoosh_active_countdown)==66320, "Check SOUND_WHOOSH_ACTIVE_COUNTDOWN offset"); } }
namespace { namespace check_SOUND_AMBIENT_TRIANGLES { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, ambient_triangles)==66328, "Check SOUND_AMBIENT_TRIANGLES offset"); } }
namespace { namespace check_SOUND_PLAY_GROUP_RAND_STATE { using lc_type=Sound; static_assert(__builtin_offsetof(lc_type, play_group_rand_state)==66352, "Check SOUND_PLAY_GROUP_RAND_STATE offset"); } }
namespace { namespace check_AMBIENT_TRIANGLE_VOL { using lc_type=AmbientTriangle; static_assert(__builtin_offsetof(lc_type, vol)==92, "Check AMBIENT_TRIANGLE_VOL offset"); } }
namespace { namespace check_AMBIENT_TRIANGLE_HANDLES { using lc_type=AmbientTriangle; static_assert(__builtin_offsetof(lc_type, handles)==32, "Check AMBIENT_TRIANGLE_HANDLES offset"); } }
namespace { namespace check_AMBIENT_TRIANGLE_REL_DIR { using lc_type=AmbientTriangle; static_assert(__builtin_offsetof(lc_type, rel_dir)==56, "Check AMBIENT_TRIANGLE_REL_DIR offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_VOLUME { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, volume)==28, "Check SOUND_PLAY_INFO_VOLUME offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, specific_path)==80, "Check SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_POSITION { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_GROUP_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_VOLUME { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, volume)==192, "Check SOUND_GROUP_PLAY_INFO_VOLUME offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, gain)==24, "Check SOUND_GROUP_PLAY_INFO_GAIN offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PITCH_SHIFT { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, pitch_shift)==36, "Check SOUND_GROUP_PLAY_INFO_PITCH_SHIFT offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PITCH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, pitch)==24, "Check SOUND_PLAY_INFO_PITCH offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_CREATED_BY_ID { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, created_by_id)==144, "Check SOUND_GROUP_PLAY_INFO_CREATED_BY_ID offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_CREATED_BY_ID { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, created_by_id)==80, "Check SOUND_PLAY_INFO_CREATED_BY_ID offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_FILTER_INFO { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, filter_info)==88, "Check SOUND_PLAY_INFO_FILTER_INFO offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_FILTER_INFO { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, filter_info)==152, "Check SOUND_GROUP_PLAY_INFO_FILTER_INFO offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_MAX_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, max_gain)==28, "Check SOUND_GROUP_PLAY_INFO_MAX_GAIN offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_MAX_GAIN { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, max_gain)==36, "Check SOUND_PLAY_INFO_MAX_GAIN offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PRIORITY { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==149, "Check SOUND_GROUP_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PRIORITY { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==46, "Check SOUND_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_FLAGS { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==148, "Check SOUND_GROUP_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_FLAGS { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==45, "Check SOUND_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_MAX_DISTANCE { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, max_distance)==196, "Check SOUND_GROUP_PLAY_INFO_MAX_DISTANCE offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_MAX_DISTANCE { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, max_distance)==40, "Check SOUND_PLAY_INFO_MAX_DISTANCE offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, play_past_tick)==200, "Check SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PLAY_PAST_TICK { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, play_past_tick)==128, "Check SOUND_PLAY_INFO_PLAY_PAST_TICK offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_LOOPING { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, looping)==44, "Check SOUND_PLAY_INFO_LOOPING offset"); } }
namespace { namespace check_AMBIENT_TRIANGLE_PATH { using lc_type=AmbientTriangle; static_assert(__builtin_offsetof(lc_type, path)==0, "Check AMBIENT_TRIANGLE_PATH offset"); } }
static_assert(sizeof(ambientSound)==88 && alignof(ambientSound)<=alignof(long double), "Check ambientSound allocation");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<AmbientTriangle>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(AmbientTriangle)==104, "Rust element width");
static_assert(sizeof(std::unique_ptr<ambientSound>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(audio, ambient_sound_set_volume, ambientSound, &ambientSound::SetVolume, LichField::none, LichField::scalar);
LICH_SLOT(audio, soundtrack_set_volume, Soundtrack, &Soundtrack::SetVolume, LichField::none, LichField::scalar);

// Additional string ownership checks, used by sound/descriptors.rs.
static_assert(sizeof(FilterInfo)==40 && offsetof(FilterInfo, path)==0 &&
              offsetof(FilterInfo, wet)==32 && offsetof(FilterInfo, type)==36, "filter layout");
static_assert(__builtin_offsetof(SoundGroupPlayInfo, path)==40 &&
              __builtin_offsetof(SoundGroupPlayInfo, specific_path)==80 &&
              __builtin_offsetof(SoundGroupPlayInfo, sound_base_path)==112 &&
              __builtin_offsetof(SoundGroupPlayInfo, filter_info)==152, "group paths");
