// ABI storage, native library calls and class dispatch for Internal/locale.
// Game logic lives in ../src/internal/locale.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: locale.cpp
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
#include "locale.h"

#include <Utility/strings.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <map>
#include <string>

typedef std::map<std::string, std::string> LocaleMap;
static_assert(sizeof(LocaleMap)==48, "Localized map");

struct LevelLocalizationData {
    std::string name;
    std::string loading_tip;
};
typedef std::map<std::string, LevelLocalizationData> MapDataMap;  // Maps level path -> per-level data
typedef std::map<std::string, MapDataMap> LocalizedLevelMap;      // Maps locale shortcode -> map of level data
static_assert(sizeof(LocalizedLevelMap)==48, "Localized map");


namespace { namespace check_LEVEL_LOCALIZATION_DATA_NAME { using lc_type=LevelLocalizationData; static_assert(__builtin_offsetof(lc_type, name)==0, "Check LEVEL_LOCALIZATION_DATA_NAME offset"); } }
namespace { namespace check_LEVEL_LOCALIZATION_DATA_LOADING_TIP { using lc_type=LevelLocalizationData; static_assert(__builtin_offsetof(lc_type, loading_tip)==32, "Check LEVEL_LOCALIZATION_DATA_LOADING_TIP offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::map<std::string, LevelLocalizationData>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, LevelLocalizationData>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }

#include "tree_node.h"

using LocalizedEntry0 = MapDataMap::value_type;
static_assert(sizeof(std::_Rb_tree_node<LocalizedEntry0>)==128 && offsetof(LocalizedEntry0,second)==32, "Localized node layout");

using LocalizedEntry1 = LocalizedLevelMap::value_type;
static_assert(sizeof(std::_Rb_tree_node<LocalizedEntry1>)==112 && offsetof(LocalizedEntry1,second)==32, "Localized node layout");
