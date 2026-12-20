// ABI storage, native library calls and class dispatch for Scripting/angelscript/ascontext.
// Game logic lives in ../src/scripting/angelscript/ascontext.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ascontext.cpp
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
#include "ascontext.h"
#include <Testing/sampler.h>
#include <Threading/job_system.h>

#include <Scripting/angelscript/asfuncs.h>
#include <Scripting/angelscript/scriptstdstring_extend.h>
#include <Scripting/angelscript/add_on/scriptstdstring/scriptstdstring.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/angelscript/add_on/scriptdictionary/scriptdictionary.h>
#include <Scripting/angelscript/add_on/scripthelper/scripthelper.h>
#include <Scripting/angelscript/ascrashdump.h>
#include <Scripting/scriptfile.h>
#include <Scripting/scriptlogging.h>

#include <Internal/common.h>
#include <Internal/timer.h>
#include <Internal/profiler.h>

#include <Compat/fileio.h>
#include <Utility/assert.h>
#include <Logging/logdata.h>
#include <algorithm>

#include <angelscript.h>

#include <stack>
#include <sstream>
#include <cassert>

extern Timer game_timer;
extern Timer ui_timer;

#ifdef _DEBUG
const bool kDebugLineCallback = false;
#else
const bool kDebugLineCallback = false;
#endif


namespace {
// (Overgrowth Online: the contexts with script API listeners; a context leaves when destroyed)

}  // namespace


const int DEBUG_LINE_INFO_SIZE = 512;

namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_AS_CONTEXT_ANGELSCRIPT_ERROR_STRING { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, angelscript_error_string)==0, "Check AS_CONTEXT_ANGELSCRIPT_ERROR_STRING offset"); } }
namespace { namespace check_AS_CONTEXT_DBG { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, dbg)==48, "Check AS_CONTEXT_DBG offset"); } }
namespace { namespace check_AS_CONTEXT_PROFILER { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, profiler)==4392, "Check AS_CONTEXT_PROFILER offset"); } }
namespace { namespace check_AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, activate_keyboard_events)==8840, "Check AS_CONTEXT_ACTIVATE_KEYBOARD_EVENTS offset"); } }
namespace { namespace check_AS_CONTEXT_DOCUMENTATION { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, documentation)==8848, "Check AS_CONTEXT_DOCUMENTATION offset"); } }
namespace { namespace check_AS_CONTEXT_GUI { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, gui)==8880, "Check AS_CONTEXT_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_AS_CONTEXT_MP_CALL_BACKS { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, mpCallBacks)==8888, "Check AS_CONTEXT_MP_CALL_BACKS offset"); } }
namespace { namespace check_AS_CONTEXT_SCENEGRAPH { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, scenegraph)==8944, "Check AS_CONTEXT_SCENEGRAPH offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_AS_CONTEXT_CONTEXT_NAME { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, context_name)==8952, "Check AS_CONTEXT_CONTEXT_NAME offset"); } }
namespace { namespace check_AS_CONTEXT_EXPECTED_FUNCTIONS { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, expected_functions)==8984, "Check AS_CONTEXT_EXPECTED_FUNCTIONS offset"); } }
namespace { namespace check_AS_CONTEXT_CURRENT_SCRIPT { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, current_script)==12064, "Check AS_CONTEXT_CURRENT_SCRIPT offset"); } }
namespace { namespace check_AS_CONTEXT_ONLINE_LISTENERS { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, online_listeners_)==16176, "Check AS_CONTEXT_ONLINE_LISTENERS offset"); } }
namespace { namespace check_AS_CONTEXT_ENGINE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, engine)==40, "Check AS_CONTEXT_ENGINE offset"); } }
namespace { namespace check_AS_CONTEXT_CTX { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, ctx)==32, "Check AS_CONTEXT_CTX offset"); } }
namespace { namespace check_AS_ARG_TYPE { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ARG_TYPE offset"); } }
namespace { namespace check_AS_ARG_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AS_ARG_DATA offset"); } }
namespace { namespace check_LINE_FILE_LINE_NUMBER { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, line_number)==0, "Check LINE_FILE_LINE_NUMBER offset"); } }
namespace { namespace check_AS_ARG_STR_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, strData)==16, "Check AS_ARG_STR_DATA offset"); } }
namespace { namespace check_AS_ARG_JSON_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, jsonData)==48, "Check AS_ARG_JSON_DATA offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_AS_EXPECTED_FUNCTION_MANDATORY { using lc_type=ASExpectedFunction; static_assert(__builtin_offsetof(lc_type, mandatory)==40, "Check AS_EXPECTED_FUNCTION_MANDATORY offset"); } }
namespace { namespace check_AS_EXPECTED_FUNCTION_FUNC_PTR { using lc_type=ASExpectedFunction; static_assert(__builtin_offsetof(lc_type, func_ptr)==32, "Check AS_EXPECTED_FUNCTION_FUNC_PTR offset"); } }
namespace { namespace check_AS_EXPECTED_FUNCTION_DEFINITION { using lc_type=ASExpectedFunction; static_assert(__builtin_offsetof(lc_type, definition)==0, "Check AS_EXPECTED_FUNCTION_DEFINITION offset"); } }
namespace { namespace check_AS_EXPECTED_FUNCTION_UNLOADED { using lc_type=ASExpectedFunction; static_assert(__builtin_offsetof(lc_type, unloaded)==41, "Check AS_EXPECTED_FUNCTION_UNLOADED offset"); } }
namespace { namespace check_LINE_FILE_FILE { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, file)==4, "Check LINE_FILE_FILE offset"); } }
static_assert(
    sizeof(ASExpectedFunction)==48 &&
    __builtin_offsetof(ASExpectedFunction,definition)==0 &&
    std::is_same<decltype(ASExpectedFunction::definition),std::string>::value, "Check ASExpectedFunction destruction");
static_assert(
    sizeof(ASExpectedFunction)==48 &&
    __builtin_offsetof(ASExpectedFunction,definition)==0 &&
    sizeof(decltype(ASExpectedFunction::definition))==32, "Check as_expected_function defaults");
static_assert(DEBUG_LINE_INFO_SIZE == 512, "Global layout of debug_line_info");
// callable.rs contract
static_assert(sizeof(asSFuncPtr)==40 && alignof(asSFuncPtr)==8 &&
              offsetof(asSFuncPtr,ptr)==0 && offsetof(asSFuncPtr,flag)==32 &&
              sizeof(asFUNCTION_t)==8 && sizeof(asMETHOD_t)==16 &&
              std::is_trivially_copyable<asSFuncPtr>::value,
              "AngelScript callback layout changed");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ASContext *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::unordered_map<std::string, int>) == 56, "container ABI");
static_assert(sizeof(std::unordered_map<unsigned int, int>) == 56, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ASContext *) == 8, "Element size for ASContext *");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<std::string, int>>::Node)==56 && sizeof(lc::HashLayout<std::unordered_map<std::string, int>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<std::string, int>>::Value,second)==32, "Rust Hash entry");
static_assert(sizeof(lc::HashLayout<std::unordered_map<unsigned int, int>>::Node)==16 && sizeof(lc::HashLayout<std::unordered_map<unsigned int, int>>::Value)==8 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned int, int>>::Value,second)==4, "Rust Hash node");

#include "script_member.h"

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(tools, c_debugger_set_engine, CDebugger, &CDebugger::SetEngine, LichField::none, LichField::address);

// Native call frames are filled in scripting/angelscript/arguments.rs.
static_assert(sizeof(ASArg) == 72 && alignof(ASArg) == 8 && sizeof(Json::Value) == 24 &&
              sizeof(SimpleJSONWrapper) == 24 && Json::objectValue == 7 &&
              offsetof(ASArg, type) == 0 && offsetof(ASArg, data) == 8 &&
              offsetof(ASArg, strData) == 16 && offsetof(ASArg, jsonData) == 48,
              "ASArg layout");
static_assert(sizeof(ASArglist) == 144 && __builtin_offsetof(ASArglist, args) == 0 &&
              __builtin_offsetof(ASArglist, local_char_copies) == 24 &&
              __builtin_offsetof(ASArglist, local_int_copies) == 48 &&
              __builtin_offsetof(ASArglist, local_unsigned_copies) == 72 &&
              __builtin_offsetof(ASArglist, local_float_copies) == 96 &&
              __builtin_offsetof(ASArglist, local_double_copies) == 120 &&
              _as_int == 1 && _as_unsigned == 2 && _as_float == 3 && _as_address == 5 &&
              _as_object == 6 && _as_bool == 7 && _as_string == 8,
              "ASArglist layout");
static_assert(sizeof(fixed_array<ASExpectedFunction,64>) == 8 + 64 * 48 &&
              alignof(ASExpectedFunction) == 8 && sizeof(size_t) == 8,
              "Script context expected functions");

static_assert(sizeof(std::vector<ASContext*>)==24 &&
    alignof(std::vector<ASContext*>)<=8, "Script context list");
using ScriptFileLine = std::pair<Path,int>;
static_assert(sizeof(Path)==4108 && std::is_trivially_copyable<Path>::value &&
    sizeof(ScriptFileLine)==4112 && offsetof(ScriptFileLine, first)==0 &&
    offsetof(ScriptFileLine, second)==4108, "Script source location");

static_assert(sizeof(ASContext)==16232 && sizeof(ASModule)==4352);
static_assert(sizeof(ASDebugger)==4344 && sizeof(ASProfiler)==96);
