// ABI storage, native library calls and class dispatch for Game/reactionscript.
// Game logic lives in ../src/game/reactionscript.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: reactionscript.cpp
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
#include "reactionscript.h"

#include <Scripting/angelscript/ascontext.h>
#include <Main/engine.h>


namespace { namespace check_REACTION_SCRIPT_GETTER_PATH { using lc_type=ReactionScriptGetter; static_assert(__builtin_offsetof(lc_type, path)==24, "Check REACTION_SCRIPT_GETTER_PATH offset"); } }
namespace { namespace check_REACTION_SCRIPT_GETTER_MIRROR { using lc_type=ReactionScriptGetter; static_assert(__builtin_offsetof(lc_type, mirror)==16, "Check REACTION_SCRIPT_GETTER_MIRROR offset"); } }
namespace { namespace check_REACTION_SCRIPT_GETTER_ITEMS { using lc_type=ReactionScriptGetter; static_assert(__builtin_offsetof(lc_type, items)==56, "Check REACTION_SCRIPT_GETTER_ITEMS offset"); } }
namespace { namespace check_REACTION_SCRIPT_GETTER_REACTION_REF { using lc_type=ReactionScriptGetter; static_assert(__builtin_offsetof(lc_type, reaction_ref)==0, "Check REACTION_SCRIPT_GETTER_REACTION_REF offset"); } }

// Native value semantics used by view/vector.rs.
