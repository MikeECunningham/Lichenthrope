// ABI storage, native library calls and class dispatch for Asset/Asset/reactions.
// Game logic lives in ../src/asset/asset/reactions.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: reactions.cpp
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
#include "reactions.h"

#include <Asset/Asset/animation.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>
#include <Internal/error.h>

#include <tinyxml.h>



extern "C" int lich_reaction(const TiXmlElement*, Reaction*, void(*)(Reaction*, const char*));
extern "C" size_t lich_reaction_choice(float, size_t);

namespace { namespace check_REACTION_SUB_ERROR { using lc_type=Reaction; static_assert(__builtin_offsetof(lc_type, sub_error)==84, "Check REACTION_SUB_ERROR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_REACTION_ANIM_PATHS { using lc_type=Reaction; static_assert(__builtin_offsetof(lc_type, anim_paths)==56, "Check REACTION_ANIM_PATHS offset"); } }
namespace { namespace check_REACTION_MIRRORED { using lc_type=Reaction; static_assert(__builtin_offsetof(lc_type, mirrored)==80, "Check REACTION_MIRRORED offset"); } }

static_assert(sizeof(Reaction)==88 && alignof(Reaction)==8,"asset object storage");
