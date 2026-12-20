// ABI storage, native library calls and class dispatch for Scripting/angelscript/asprofiler.
// Game logic lives in ../src/scripting/angelscript/asprofiler.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: asprofiler.cpp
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
#include "asprofiler.h"

#include <Compat/time.h>
#include <Scripting/angelscript/ascontext.h>
#include <Logging/logdata.h>

#include <algorithm>





static_assert(sizeof(char[256])==256, "Check profiler_buffer storage");


namespace { namespace check_AS_PROFILER_ENABLED { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check AS_PROFILER_ENABLED offset"); } }
namespace { namespace check_AS_PROFILER_SCRIPT_FUNCTION_TIMES { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, script_function_times)==8, "Check AS_PROFILER_SCRIPT_FUNCTION_TIMES offset"); } }
namespace { namespace check_AS_PROFILER_ID_COUNTER { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, id_counter)==40, "Check AS_PROFILER_ID_COUNTER offset"); } }
namespace { namespace check_AS_PROFILER_WINDOW_COUNTER { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, window_counter)==44, "Check AS_PROFILER_WINDOW_COUNTER offset"); } }
namespace { namespace check_AS_PROFILER_LAST_ACTIVE_ZONE { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, last_active_zone)==56, "Check AS_PROFILER_LAST_ACTIVE_ZONE offset"); } }
namespace { namespace check_AS_PROFILER_ACTIVE_ZONE { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, active_zone)==64, "Check AS_PROFILER_ACTIVE_ZONE offset"); } }
namespace { namespace check_AS_PROFILER_ZONE_TIMES { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, zone_times)==72, "Check AS_PROFILER_ZONE_TIMES offset"); } }
namespace { namespace check_ZONE_TIME_NAME { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, name)==0, "Check ZONE_TIME_NAME offset"); } }
namespace { namespace check_ZONE_TIME_TIMES { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, times)==32, "Check ZONE_TIME_TIMES offset"); } }
namespace { namespace check_AS_PROFILER_CONTEXT { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, context)==48, "Check AS_PROFILER_CONTEXT offset"); } }
namespace { namespace check_AS_CONTEXT_CURRENT_SCRIPT { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, current_script)==12064, "Check AS_CONTEXT_CURRENT_SCRIPT offset"); } }
namespace { namespace check_ZONE_TIME_PARENT { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, parent)==64, "Check ZONE_TIME_PARENT offset"); } }
namespace { namespace check_ZONE_TIME_ID { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, id)==96, "Check ZONE_TIME_ID offset"); } }
namespace { namespace check_ZONE_TIME_CHILDREN { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, children)==72, "Check ZONE_TIME_CHILDREN offset"); } }
namespace { namespace check_ZONE_TIME_TEMP_TIME { using lc_type=ASProfiler::ZoneTime; static_assert(__builtin_offsetof(lc_type, temp_time)==56, "Check ZONE_TIME_TEMP_TIME offset"); } }
namespace { namespace check_AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, last_script_function_zone)==32, "Check AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE offset"); } }
static_assert(sizeof(ASProfiler::active_contexts) == 24, "Global layout of ASProfiler::active_contexts");
static_assert(
    sizeof(ASProfiler::ZoneTime)==104 &&
    __builtin_offsetof(ASProfiler::ZoneTime,name)==0 &&
    std::is_same<decltype(ASProfiler::ZoneTime::name),std::string>::value &&
    __builtin_offsetof(ASProfiler::ZoneTime,times)==32 &&
    std::is_trivially_destructible<decltype(ASProfiler::ZoneTime::times)::value_type>::value &&
    sizeof(decltype(ASProfiler::ZoneTime::times))==24 &&
    alignof(decltype(ASProfiler::ZoneTime::times)::value_type)<=alignof(long double) &&
    __builtin_offsetof(ASProfiler::ZoneTime,children)==72 &&
    std::is_trivially_destructible<decltype(ASProfiler::ZoneTime::children)::value_type>::value &&
    sizeof(decltype(ASProfiler::ZoneTime::children))==24 &&
    alignof(decltype(ASProfiler::ZoneTime::children)::value_type)<=alignof(long double), "Check ASProfiler::ZoneTime destruction");
static_assert(
    sizeof(ASProfiler::ZoneTime)==104 &&
    __builtin_offsetof(ASProfiler::ZoneTime,name)==0 &&
    sizeof(decltype(ASProfiler::ZoneTime::name))==32, "Check zone_time defaults");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<ASProfiler::ZoneTime *>) == 24, "container ABI");
static_assert(sizeof(std::vector<ASProfiler::ZoneTime>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ASContext *) == 8, "Element size for ASContext *");
static_assert(sizeof(ASProfiler::ZoneTime)==104, "Rust element width");
static_assert(sizeof(ASProfiler::ZoneTime *) == 8, "Element size for ASProfiler::ZoneTime *");
static_assert(sizeof(unsigned long) == 8, "Element size for unsigned long");
