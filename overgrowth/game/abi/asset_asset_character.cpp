// ABI storage, native library calls and class dispatch for Asset/Asset/character.
// Game logic lives in ../src/asset/asset/character.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: character.cpp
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
#include "character.h"

#include <Asset/Asset/objectfile.h>
#include <Asset/Asset/attacks.h>
#include <Asset/Asset/animation.h>
#include <Asset/Asset/voicefile.h>
#include <Asset/Asset/material.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>
#include <Internal/error.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <vector>
#include <sstream>
#include <string>
#include <map>
#include <set>

using std::endl;
using std::map;
using std::ostringstream;
using std::set;
using std::string;
using std::vector;



enum class CharacterField : int {
    Model,
    Skeleton,
    Fur,
    Morph,
    Channel,
    Animation,
    Attack,
    Tag,
    Voice,
    Team,
    Clothing,
    Sound,
    Shape,
    Anchor,
    Viseme,
};
// Wolfire Games LLC, 2022. Apache-2.0.
struct LichField {
    CharacterField kind;
    const char* key;
    const char* value;
    int index;
    float start[3], end[3];
};
static_assert(sizeof(LichField)==56, "assets.rs character layout");
extern "C" void lich_character(const TiXmlElement*, Character*,
                               void(*)(Character*, const LichField*), float*);

namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_CHARACTER_OBJ_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, obj_path)==152, "Check CHARACTER_OBJ_PATH offset"); } }
namespace { namespace check_CHARACTER_SKELETON_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, skeleton_path)==184, "Check CHARACTER_SKELETON_PATH offset"); } }
namespace { namespace check_CHARACTER_ANIM_PATHS { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, anim_paths)==296, "Check CHARACTER_ANIM_PATHS offset"); } }
namespace { namespace check_CHARACTER_ATTACK_PATHS { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, attack_paths)==344, "Check CHARACTER_ATTACK_PATHS offset"); } }
namespace { namespace check_CHARACTER_FUR_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, fur_path)==392, "Check CHARACTER_FUR_PATH offset"); } }
namespace { namespace check_CHARACTER_MORPH_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, morph_path)==424, "Check CHARACTER_MORPH_PATH offset"); } }
namespace { namespace check_CHARACTER_MORPH_INFO { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, morph_info)==248, "Check CHARACTER_MORPH_INFO offset"); } }
namespace { namespace check_CHARACTER_TEAM { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, team)==456, "Check CHARACTER_TEAM offset"); } }
namespace { namespace check_LICH_FIELD_VALUE { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, value)==16, "Check LICH_FIELD_VALUE offset"); } }
namespace { namespace check_LICH_FIELD_KIND { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, kind)==0, "Check LICH_FIELD_KIND offset"); } }
namespace { namespace check_CHARACTER_CHANNELS { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, channels)==568, "Check CHARACTER_CHANNELS offset"); } }
namespace { namespace check_LICH_FIELD_INDEX { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, index)==24, "Check LICH_FIELD_INDEX offset"); } }
namespace { namespace check_LICH_FIELD_KEY { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, key)==8, "Check LICH_FIELD_KEY offset"); } }
namespace { namespace check_CHARACTER_TAGS { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, tags)==104, "Check CHARACTER_TAGS offset"); } }
namespace { namespace check_CHARACTER_VOICE_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, voice_path)==536, "Check CHARACTER_VOICE_PATH offset"); } }
namespace { namespace check_CHARACTER_CLOTHING_PATH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, clothing_path)==216, "Check CHARACTER_CLOTHING_PATH offset"); } }
namespace { namespace check_CHARACTER_SOUND_MOD { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, sound_mod)==504, "Check CHARACTER_SOUND_MOD offset"); } }
namespace { namespace check_MORPH_INFO_LABEL { using lc_type=MorphInfo; static_assert(__builtin_offsetof(lc_type, label)==0, "Check MORPH_INFO_LABEL offset"); } }
namespace { namespace check_MORPH_INFO_NUM_STEPS { using lc_type=MorphInfo; static_assert(__builtin_offsetof(lc_type, num_steps)==32, "Check MORPH_INFO_NUM_STEPS offset"); } }
namespace { namespace check_CHARACTER_MORPH_META { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, morph_meta)==272, "Check CHARACTER_MORPH_META offset"); } }
namespace { namespace check_MORPH_META_INFO_LABEL { using lc_type=MorphMetaInfo; static_assert(__builtin_offsetof(lc_type, label)==0, "Check MORPH_META_INFO_LABEL offset"); } }
namespace { namespace check_MORPH_META_INFO_START { using lc_type=MorphMetaInfo; static_assert(__builtin_offsetof(lc_type, start)==32, "Check MORPH_META_INFO_START offset"); } }
namespace { namespace check_LICH_FIELD_START { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, start)==28, "Check LICH_FIELD_START offset"); } }
namespace { namespace check_MORPH_META_INFO_END { using lc_type=MorphMetaInfo; static_assert(__builtin_offsetof(lc_type, end)==44, "Check MORPH_META_INFO_END offset"); } }
namespace { namespace check_LICH_FIELD_END { using lc_type=LichField; static_assert(__builtin_offsetof(lc_type, end)==40, "Check LICH_FIELD_END offset"); } }
namespace { namespace check_CHARACTER_VIS2MORPH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, vis2morph)==56, "Check CHARACTER_VIS2MORPH offset"); } }
namespace { namespace check_CHARACTER_MODEL_SCALE { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, model_scale)==704, "Check CHARACTER_MODEL_SCALE offset"); } }
namespace { namespace check_CHARACTER_DEFAULT_SCALE { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, default_scale)==700, "Check CHARACTER_DEFAULT_SCALE offset"); } }
namespace { namespace check_CHARACTER_VOICE_PITCH { using lc_type=Character; static_assert(__builtin_offsetof(lc_type, voice_pitch)==696, "Check CHARACTER_VOICE_PITCH offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
static_assert(
    sizeof(MorphInfo)==40 &&
    __builtin_offsetof(MorphInfo,label)==0 &&
    std::is_same<decltype(MorphInfo::label),std::string>::value, "Check MorphInfo destruction");
static_assert(
    sizeof(MorphMetaInfo)==56 &&
    __builtin_offsetof(MorphMetaInfo,label)==0 &&
    std::is_same<decltype(MorphMetaInfo::label),std::string>::value, "Check MorphMetaInfo destruction");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(MorphInfo)==40, "Rust element width");
static_assert(sizeof(MorphMetaInfo)==56, "Rust element width");

static_assert(sizeof(Character)==712 && alignof(Character)==8,"asset object storage");
