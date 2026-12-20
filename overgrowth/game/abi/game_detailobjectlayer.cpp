// ABI storage, native library calls and class dispatch for Game/detailobjectlayer.
// Game logic lives in ../src/game/detailobjectlayer.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: detailobjectlayer.cpp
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
#include "detailobjectlayer.h"

#include <Asset/Asset/character.h>
#include <Internal/filesystem.h>

#include <tinyxml.h>

#include <string>


namespace { namespace check_DETAIL_OBJECT_LAYER_OBJ_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, obj_path)==0, "Check DETAIL_OBJECT_LAYER_OBJ_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_WEIGHT_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, weight_path)==32, "Check DETAIL_OBJECT_LAYER_WEIGHT_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_DENSITY { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, density)==64, "Check DETAIL_OBJECT_LAYER_DENSITY offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_NORMAL_CONFORM { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, normal_conform)==68, "Check DETAIL_OBJECT_LAYER_NORMAL_CONFORM offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_embed)==72, "Check DETAIL_OBJECT_LAYER_MIN_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_embed)==76, "Check DETAIL_OBJECT_LAYER_MAX_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_scale)==80, "Check DETAIL_OBJECT_LAYER_MIN_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_scale)==84, "Check DETAIL_OBJECT_LAYER_MAX_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_VIEW_DIST { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, view_dist)==88, "Check DETAIL_OBJECT_LAYER_VIEW_DIST offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OVERBRIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, overbright)==96, "Check DETAIL_OBJECT_LAYER_OVERBRIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_JITTER_DEGREES { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, jitter_degrees)==92, "Check DETAIL_OBJECT_LAYER_JITTER_DEGREES offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_TINT_WEIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, tint_weight)==100, "Check DETAIL_OBJECT_LAYER_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_COLLISION_TYPE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, collision_type)==104, "Check DETAIL_OBJECT_LAYER_COLLISION_TYPE offset"); } }
static_assert(
    sizeof(DetailObjectLayer)==112 &&
    __builtin_offsetof(DetailObjectLayer,obj_path)==0 &&
    std::is_same<decltype(DetailObjectLayer::obj_path),std::string>::value &&
    __builtin_offsetof(DetailObjectLayer,weight_path)==32 &&
    std::is_same<decltype(DetailObjectLayer::weight_path),std::string>::value, "Check DetailObjectLayer destruction");
