// ABI storage, native library calls and class dispatch for Scripting/angelscript/ascrashdump.
// Game logic lives in ../src/scripting/angelscript/ascrashdump.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: ascrashdump.cpp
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
#include "ascrashdump.h"

#include <Scripting/angelscript/ascontext.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Internal/filesystem.h>

struct AngelScriptContext {
    AngelScriptContext();
    bool allocated;
    char name[64];
    ASContext* context;
};


static const int CONTEXT_COUNT = 16;
static_assert(CONTEXT_COUNT==16 && sizeof(AngelScriptContext)==80 && alignof(AngelScriptContext)==8, "Crash context table");


namespace { namespace check_ANGEL_SCRIPT_CONTEXT_ALLOCATED { using lc_type=AngelScriptContext; static_assert(__builtin_offsetof(lc_type, allocated)==0, "Check ANGEL_SCRIPT_CONTEXT_ALLOCATED offset"); } }
namespace { namespace check_ANGEL_SCRIPT_CONTEXT_NAME { using lc_type=AngelScriptContext; static_assert(__builtin_offsetof(lc_type, name)==1, "Check ANGEL_SCRIPT_CONTEXT_NAME offset"); } }
namespace { namespace check_ANGEL_SCRIPT_CONTEXT_CONTEXT { using lc_type=AngelScriptContext; static_assert(__builtin_offsetof(lc_type, context)==72, "Check ANGEL_SCRIPT_CONTEXT_CONTEXT offset"); } }
