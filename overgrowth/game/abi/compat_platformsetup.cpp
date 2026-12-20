// ABI storage, native library calls and class dispatch for Compat/platformsetup.
// Game logic lives in ../src/compat/platformsetup.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: platformsetup.cpp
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
#include "platformsetup.h"

#include <Internal/filesystem.h>
#include <Internal/common.h>
#include <Internal/error.h>

#include <Compat/filepath.h>
#include <Logging/logdata.h>

#ifdef _WIN32
#define NOMINMAX
#include <Windows.h>
#include <csignal>
static BOOL WINAPI ConsoleHandlerRoutine(DWORD dwCtrlType) {
    switch (dwCtrlType) {
        case CTRL_CLOSE_EVENT:
        case CTRL_LOGOFF_EVENT:
        case CTRL_SHUTDOWN_EVENT:
            raise(SIGTERM);
            break;
    }
    return FALSE;
}
#endif

#if PLATFORM_UNIX
#include <cstring>
#include <libgen.h>
#endif

// Set up working directory, file paths, Windows console
extern std::string g_game_data_dir;


static_assert(sizeof(g_game_data_dir) == 32, "Global layout of g_game_data_dir");
static_assert(sizeof(write_path) == 2048, "Global layout of write_path");
