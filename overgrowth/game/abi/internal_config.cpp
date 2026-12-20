// ABI storage, native library calls and class dispatch for Internal/config.
// Game logic lives in ../src/internal/config.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: config.cpp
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
#include "config.h"

#include <Internal/config.h>
#include <Internal/path_utility.h>
#include <Internal/filesystem.h>
#include <Internal/datemodified.h>

#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <vector>
#include <algorithm>
#include <iostream>

extern Config config;
extern Config default_config;
static_assert(sizeof(Config)==168 && alignof(Config)==8);

const vec3 kRedBloodColor(0.4f, 0.0f, 0.0f);
const vec3 kGreenBloodColor(0.0f, 0.4f, 0.0f);
const vec3 kCyanBloodColor(0.0f, 0.4f, 0.4f);
const vec3 kBlackBloodColor(0.1f, 0.1f, 0.1f);

extern bool g_no_reflection_capture;

namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_CONFIG_SHADOW_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, shadow_map_)==48, "Check CONFIG_SHADOW_MAP offset"); } }
namespace { namespace check_CONFIG_HAS_CHANGED_SINCE_SAVE { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, has_changed_since_save)==96, "Check CONFIG_HAS_CHANGED_SINCE_SAVE offset"); } }
namespace { namespace check_CONFIG_PRIMARY_PATH { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, primary_path_)==104, "Check CONFIG_PRIMARY_PATH offset"); } }
namespace { namespace check_CONFIG_COMMON_RESOLUTIONS { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, commonResolutions)==144, "Check CONFIG_COMMON_RESOLUTIONS offset"); } }
namespace { namespace check_CONFIG_DATE_MODIFIED { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, date_modified_)==136, "Check CONFIG_DATE_MODIFIED offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_CONFIG_VAL_ORDER { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, order)==32, "Check CONFIG_VAL_ORDER offset"); } }
namespace { namespace check_RESOLUTION_W { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, w)==0, "Check RESOLUTION_W offset"); } }
namespace { namespace check_RESOLUTION_H { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, h)==4, "Check RESOLUTION_H offset"); } }
namespace { namespace check_SDL_DISPLAY_MODE_W { using lc_type=SDL_DisplayMode; static_assert(__builtin_offsetof(lc_type, w)==4, "Check SDL_DISPLAY_MODE_W offset"); } }
namespace { namespace check_SDL_DISPLAY_MODE_H { using lc_type=SDL_DisplayMode; static_assert(__builtin_offsetof(lc_type, h)==8, "Check SDL_DISPLAY_MODE_H offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_STRING_VARIANT_DATA { using lc_type=StringVariant; static_assert(__builtin_offsetof(lc_type, data)==0, "Check STRING_VARIANT_DATA offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Resolution>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, ConfigVal>) == 48, "container ABI");
static_assert(sizeof(std::vector<Resolution>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"
static_assert(offsetof(Resolution,w)==0 && offsetof(Resolution,h)==4, "pixel area");

static_assert(sizeof(Resolution)==8 && std::is_trivially_copyable<Resolution>::value &&
    sizeof(Config)==168 && sizeof(StringVariant)==32 && sizeof(ConfigVal)==40 &&
    offsetof(ConfigVal,order)==32 && sizeof(std::_Rb_tree_node<Config::Map::value_type>)==104, "Settings record layout");
