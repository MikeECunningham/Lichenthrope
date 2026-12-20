// ABI storage, native library calls and class dispatch for Asset/Asset/soundgroup.
// Game logic lives in ../src/asset/asset/soundgroup.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: soundgroup.cpp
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
#include "soundgroup.h"

#include <XML/xml_helper.h>
#include <Internal/scoped_buffer.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>
#include <sstream>




namespace { namespace check_SOUND_GROUP_SUB_ERROR { using lc_type=SoundGroup; static_assert(__builtin_offsetof(lc_type, sub_error)==104, "Check SOUND_GROUP_SUB_ERROR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_SOUND_GROUP_SOUND_GROUP_INFO { using lc_type=SoundGroup; static_assert(__builtin_offsetof(lc_type, sound_group_info)==56, "Check SOUND_GROUP_SOUND_GROUP_INFO offset"); } }
namespace { namespace check_SOUND_GROUP_HISTORY_SIZE { using lc_type=SoundGroup; static_assert(__builtin_offsetof(lc_type, history_size)==100, "Check SOUND_GROUP_HISTORY_SIZE offset"); } }
namespace { namespace check_SOUND_GROUP_HISTORY { using lc_type=SoundGroup; static_assert(__builtin_offsetof(lc_type, history)==72, "Check SOUND_GROUP_HISTORY offset"); } }
namespace { namespace check_SOUND_GROUP_HISTORY_INDEX { using lc_type=SoundGroup; static_assert(__builtin_offsetof(lc_type, history_index)==96, "Check SOUND_GROUP_HISTORY_INDEX offset"); } }

static_assert(__builtin_offsetof(SoundGroupInfo, num_variants) == 56 && sizeof(((SoundGroupInfo*)nullptr)->num_variants) == 4, "Check SOUND_GROUP_INFO_NUM_VARIANTS view");
static_assert(__builtin_offsetof(SoundGroupInfo, delay) == 60 && sizeof(((SoundGroupInfo*)nullptr)->delay) == 4, "Check SOUND_GROUP_INFO_DELAY view");
static_assert(__builtin_offsetof(SoundGroupInfo, volume) == 64 && sizeof(((SoundGroupInfo*)nullptr)->volume) == 4, "Check SOUND_GROUP_INFO_VOLUME view");
static_assert(__builtin_offsetof(SoundGroupInfo, max_distance) == 68 && sizeof(((SoundGroupInfo*)nullptr)->max_distance) == 4, "Check SOUND_GROUP_INFO_MAX_DISTANCE view");

static_assert(sizeof(SoundGroup)==112 && alignof(SoundGroup)==8,"asset object storage");
