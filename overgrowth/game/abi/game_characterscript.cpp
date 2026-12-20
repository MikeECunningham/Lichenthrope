// ABI storage, native library calls and class dispatch for Game/characterscript.
// Game logic lives in ../src/game/characterscript.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: characterscript.cpp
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
#include "characterscript.h"

#include <Scripting/angelscript/ascontext.h>
#include <Objects/itemobject.h>
#include <Main/engine.h>


namespace { namespace check_CHARACTER_SCRIPT_GETTER_CHARACTER_REF { using lc_type=CharacterScriptGetter; static_assert(__builtin_offsetof(lc_type, character_ref)==0, "Check CHARACTER_SCRIPT_GETTER_CHARACTER_REF offset"); } }
namespace { namespace check_CHARACTER_SCRIPT_GETTER_ITEMS { using lc_type=CharacterScriptGetter; static_assert(__builtin_offsetof(lc_type, items)==16, "Check CHARACTER_SCRIPT_GETTER_ITEMS offset"); } }
namespace { namespace check_CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES { using lc_type=CharacterScriptGetter; static_assert(__builtin_offsetof(lc_type, char_anim_overrides_)==40, "Check CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }

// Native value semantics used by view/vector.rs.
