// ABI storage, native library calls and class dispatch for Game/paths.
// Game logic lives in ../src/game/paths.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: paths.cpp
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
#include "paths.h"

#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <Graphics/pxdebugdraw.h>
#include <Scripting/angelscript/ascontext.h>

#include <sstream>

namespace { namespace check_AI_PATHS_POINTS { using lc_type=AIPaths; static_assert(__builtin_offsetof(lc_type, points)==0, "Check AI_PATHS_POINTS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, vec3>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_AI_PATHS_CONNECTIONS { using lc_type=AIPaths; static_assert(__builtin_offsetof(lc_type, connections)==48, "Check AI_PATHS_CONNECTIONS offset"); } }
namespace { namespace check_PATH_CONNECTION_POINT_IDS { using lc_type=PathConnection; static_assert(__builtin_offsetof(lc_type, point_ids)==0, "Check PATH_CONNECTION_POINT_IDS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, vec3>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(PathConnection)==8, "Rust element width");

#include "tree_node.h"

static_assert(sizeof(PathConnection) == 8 && offsetof(PathConnection, point_ids) == 0, "Rust construction layout");

static_assert(sizeof(AIPaths)==72);
static_assert(sizeof(std::_Rb_tree_node<std::map<int,vec3>::value_type>)==48);
