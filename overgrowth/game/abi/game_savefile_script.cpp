// ABI storage, native library calls and class dispatch for Game/savefile_script.
// Game logic lives in ../src/game/savefile_script.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: savefile_script.cpp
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
#include "savefile_script.h"

#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/angelscript/ascontext.h>

#include <Game/savefile.h>
#include <Online/online.h>

#include <angelscript.h>

// Stock campaigns also keep a separate, script-visible campaign history.
// Honour scripts share a memory-only copy across level changes in the run.
static_assert(sizeof(SaveFile)==64 && sizeof(SavedLevel)==256, "Honour save layout");

namespace { namespace check_AS_CONTEXT_CTX { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, ctx)==32, "Check AS_CONTEXT_CTX offset"); } }
