// ABI storage, native library calls and class dispatch for Main/main.
// Game logic lives in ../src/main/main.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: main.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#ifndef __PS4__
#include <Testing/test_bridge.h>
#include <Testing/sampler.h>
#include <Internal/config.h>
#include <Internal/crashreport.h>
#include <Internal/error.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/dialogues.h>

#include <Logging/logdata.h>

#include <Main/engine.h>
#include <Online/online.h>
#include <Main/altmain.h>

#include <Threading/rand.h>
#include <Threading/thread_sanity.h>
#include <Threading/job_system.h>
#include <Physics/bullet_jobs.h>

#include <Graphics/graphics.h>
#include <Memory/allocation.h>
#include <Version/version.h>
#include <Compat/platformsetup.h>
#include <Timing/timingevent.h>

#include <SDL.h>
#include <RecastAlloc.h>
#include <DetourAlloc.h>

#if ENABLE_FPU_SIGNALS == 1
#include <fenv.h>
#endif
#ifdef UNIT_TESTS
#include <UnitTests/testmain.h>
#endif
#include <sstream>

extern Config config;
extern bool mem_track_enable;
extern bool g_draw_vr;
extern ProfilerContext* g_profiler_ctx;

extern Allocation alloc;


extern "C" uint32_t lich_clock_seed(uint32_t);

#endif

namespace { namespace check_ENGINE_QUITTING { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, quitting_)==46, "Check ENGINE_QUITTING offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
static_assert(std::has_virtual_destructor<Engine>::value, "Check engine delete");
static_assert(sizeof(g_profiler_ctx) == 8, "Global layout of g_profiler_ctx");
static_assert(sizeof(g_launch_lobby) == 32, "Global layout of g_launch_lobby");
