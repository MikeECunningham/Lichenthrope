// ABI storage, native library calls and class dispatch for GUI/widgetframework.
// Game logic lives in ../src/gui/widgetframework.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: widgetframework.cpp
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
#include "widgetframework.h"

#include <Logging/logdata.h>

#ifdef WIN32
#define snprintf sprintf_s
#endif

extern NativeLoadingText native_loading_text;


;

namespace { namespace check_NATIVE_LOADING_TEXT_BUF_MUTEX { using lc_type=NativeLoadingText; static_assert(__builtin_offsetof(lc_type, buf_mutex)==0, "Check NATIVE_LOADING_TEXT_BUF_MUTEX offset"); } }
namespace { namespace check_NATIVE_LOADING_TEXT_BUF { using lc_type=NativeLoadingText; static_assert(__builtin_offsetof(lc_type, buf)==40, "Check NATIVE_LOADING_TEXT_BUF offset"); } }
static_assert(sizeof(native_loading_text) == 5160, "Global layout of native_loading_text");
