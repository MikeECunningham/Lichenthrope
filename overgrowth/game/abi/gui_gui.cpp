// ABI storage, native library calls and class dispatch for GUI/gui.
// Game logic lives in ../src/gui/gui.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: gui.cpp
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
#include "gui.h"

#include <Internal/timer.h>
#include <Threading/sdl_wrapper.h>

extern Timer game_timer;


namespace { namespace check_GUI_DEBUG_TEXT { using lc_type=GUI; static_assert(__builtin_offsetof(lc_type, debug_text)==0, "Check GUI_DEBUG_TEXT offset"); } }
namespace { namespace check_DEBUG_TEXT_ENTRY_TEXT { using lc_type=GUI::DebugTextEntry; static_assert(__builtin_offsetof(lc_type, text)==0, "Check DEBUG_TEXT_ENTRY_TEXT offset"); } }
namespace { namespace check_DEBUG_TEXT_ENTRY_DELETE_TIME { using lc_type=GUI::DebugTextEntry; static_assert(__builtin_offsetof(lc_type, delete_time)==32, "Check DEBUG_TEXT_ENTRY_DELETE_TIME offset"); } }

#include "tree_node.h"
