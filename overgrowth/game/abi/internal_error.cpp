// ABI storage, native library calls and class dispatch for Internal/error.
// Game logic lives in ../src/internal/error.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: error.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This is a simple wrapper for displaying error messages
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
#include "error.h"

#include <Internal/config.h>
#include <Internal/common.h>
#include <Internal/modloading.h>

#include <UserInput/input.h>
#include <Logging/logdata.h>
#include <Graphics/graphics.h>
#include <Threading/thread_sanity.h>
#include <Compat/os_dialogs.h>
#include <Compat/platform.h>

#include <map>
#include <string>
#include <thread>
#include <chrono>
#include <mutex>

extern Config config;



struct ErrorDisplay {
    int id;
    std::string title;
    std::string pretext;
    std::string contents;
    ErrorType type;
};

extern std::mutex error_queue_mutex;

extern std::vector<ErrorDisplay> error_queue;
extern std::map<int, ErrorResponse> error_return;

extern std::mutex display_last_queued_error_mutex;

ErrorResponse WaitResponseForDisplayError(int error_id);

extern std::mutex display_error_mutex;
extern std::map<std::string, int> error_message_history;


namespace { namespace check_ERROR_DISPLAY_ID { using lc_type=ErrorDisplay; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ERROR_DISPLAY_ID offset"); } }
namespace { namespace check_ERROR_DISPLAY_TYPE { using lc_type=ErrorDisplay; static_assert(__builtin_offsetof(lc_type, type)==104, "Check ERROR_DISPLAY_TYPE offset"); } }
namespace { namespace check_ERROR_DISPLAY_PRETEXT { using lc_type=ErrorDisplay; static_assert(__builtin_offsetof(lc_type, pretext)==40, "Check ERROR_DISPLAY_PRETEXT offset"); } }
namespace { namespace check_ERROR_DISPLAY_CONTENTS { using lc_type=ErrorDisplay; static_assert(__builtin_offsetof(lc_type, contents)==72, "Check ERROR_DISPLAY_CONTENTS offset"); } }
namespace { namespace check_ERROR_DISPLAY_TITLE { using lc_type=ErrorDisplay; static_assert(__builtin_offsetof(lc_type, title)==8, "Check ERROR_DISPLAY_TITLE offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
static_assert(sizeof(display_last_queued_error_mutex) == 40, "Global layout of display_last_queued_error_mutex");
static_assert(
    sizeof(ErrorDisplay)==112 &&
    __builtin_offsetof(ErrorDisplay,title)==8 &&
    std::is_same<decltype(ErrorDisplay::title),std::string>::value &&
    __builtin_offsetof(ErrorDisplay,pretext)==40 &&
    std::is_same<decltype(ErrorDisplay::pretext),std::string>::value &&
    __builtin_offsetof(ErrorDisplay,contents)==72 &&
    std::is_same<decltype(ErrorDisplay::contents),std::string>::value, "Check ErrorDisplay destruction");
static_assert(
    sizeof(ErrorDisplay)==112 &&
    __builtin_offsetof(ErrorDisplay,title)==8 &&
    sizeof(decltype(ErrorDisplay::title))==32 &&
    __builtin_offsetof(ErrorDisplay,pretext)==40 &&
    sizeof(decltype(ErrorDisplay::pretext))==32 &&
    __builtin_offsetof(ErrorDisplay,contents)==72 &&
    sizeof(decltype(ErrorDisplay::contents))==32, "Check error_display defaults");
static_assert(sizeof(error_queue_mutex) == 40, "Global layout of error_queue_mutex");
static_assert(sizeof(error_queue) == 24, "Global layout of error_queue");
static_assert(sizeof(error_return) == 48, "Global layout of error_return");
static_assert(sizeof(display_error_mutex) == 40, "Global layout of display_error_mutex");
static_assert(sizeof(error_message_history) == 48, "Global layout of error_message_history");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ErrorDisplay)==112, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, ErrorResponse>>::Node)==40 && sizeof(lc::TreeLayout<std::map<int, ErrorResponse>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<int, ErrorResponse>>::Value,second)==4, "Rust Tree node");

static_assert(sizeof(ErrorDisplay)==112, "Assignment for ErrorDisplay");
