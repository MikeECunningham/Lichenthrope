// ABI storage, native library calls and class dispatch for Scripting/angelscript/asdebugger.
// Game logic lives in ../src/scripting/angelscript/asdebugger.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: asdebugger.cpp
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
#include "asdebugger.h"

#include <GUI/dimgui/dimgui.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <Main/engine.h>
#include <Graphics/graphics.h>
#include <UserInput/input.h>

#include <angelscript.h>

#include <set>


static_assert(sizeof(ImGuiTextFilter)==280 && offsetof(ImGuiTextFilter, Filters)==256, "Filter ranges");

namespace { namespace check_AS_DEBUGGER_AUTO_SCROLL { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, auto_scroll)==160, "Check AS_DEBUGGER_AUTO_SCROLL offset"); } }
namespace { namespace check_AS_DEBUGGER_BREAK_NEXT { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, break_next)==161, "Check AS_DEBUGGER_BREAK_NEXT offset"); } }
namespace { namespace check_AS_DEBUGGER_PAUSED { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, paused)==162, "Check AS_DEBUGGER_PAUSED offset"); } }
namespace { namespace check_AS_DEBUGGER_SHOW_LOCAL_VARIABLES { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, show_local_variables)==164, "Check AS_DEBUGGER_SHOW_LOCAL_VARIABLES offset"); } }
namespace { namespace check_AS_DEBUGGER_SHOW_GLOBAL_VARIABLES { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, show_global_variables)==165, "Check AS_DEBUGGER_SHOW_GLOBAL_VARIABLES offset"); } }
namespace { namespace check_AS_DEBUGGER_SHOW_STACK_TRACE { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, show_stack_trace)==166, "Check AS_DEBUGGER_SHOW_STACK_TRACE offset"); } }
namespace { namespace check_AS_DEBUGGER_CURRENT_LINE { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, current_line)==4280, "Check AS_DEBUGGER_CURRENT_LINE offset"); } }
namespace { namespace check_AS_DEBUGGER_CURRENT_STACK_LEVEL { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, current_stack_level)==4284, "Check AS_DEBUGGER_CURRENT_STACK_LEVEL offset"); } }
namespace { namespace check_AS_DEBUGGER_CTX { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, ctx)==4288, "Check AS_DEBUGGER_CTX offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_AS_CONTEXT_DBG { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, dbg)==48, "Check AS_CONTEXT_DBG offset"); } }
namespace { namespace check_AS_DEBUGGER_MODULE { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, module)==152, "Check AS_DEBUGGER_MODULE offset"); } }
namespace { namespace check_VARIABLE_PTR { using lc_type=ASDebugger::Variable; static_assert(__builtin_offsetof(lc_type, ptr)==16, "Check VARIABLE_PTR offset"); } }
namespace { namespace check_VARIABLE_TYPE_ID { using lc_type=ASDebugger::Variable; static_assert(__builtin_offsetof(lc_type, type_id)==8, "Check VARIABLE_TYPE_ID offset"); } }
namespace { namespace check_VARIABLE_NAME { using lc_type=ASDebugger::Variable; static_assert(__builtin_offsetof(lc_type, name)==0, "Check VARIABLE_NAME offset"); } }
namespace { namespace check_AS_DEBUGGER_LOCAL_VARIABLES { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, local_variables)==4296, "Check AS_DEBUGGER_LOCAL_VARIABLES offset"); } }
namespace { namespace check_AS_DEBUGGER_GLOBAL_VARIABLES { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, global_variables)==4320, "Check AS_DEBUGGER_GLOBAL_VARIABLES offset"); } }
namespace { namespace check_AS_DEBUGGER_BREAKPOINTS { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, breakpoints)==104, "Check AS_DEBUGGER_BREAKPOINTS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_AS_DEBUGGER_CURRENT_FILE { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, current_file)==172, "Check AS_DEBUGGER_CURRENT_FILE offset"); } }
namespace { namespace check_LINE_FILE_FILE { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, file)==4, "Check LINE_FILE_FILE offset"); } }
namespace { namespace check_LINE_FILE_LINE_NUMBER { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, line_number)==0, "Check LINE_FILE_LINE_NUMBER offset"); } }
namespace { namespace check_AS_DEBUGGER_CONTINUE_BREAK { using lc_type=ASDebugger; static_assert(__builtin_offsetof(lc_type, continue_break)==163, "Check AS_DEBUGGER_CONTINUE_BREAK offset"); } }
namespace { namespace check_INPUT_CURSOR { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, cursor)==24, "Check INPUT_CURSOR offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIMS_STACK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dims_stack)==1008, "Check GRAPHICS_VIEWPORT_DIMS_STACK offset"); } }
namespace { namespace check_GRAPHICS_RENDER_TARGET_STACK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_target_stack)==1520, "Check GRAPHICS_RENDER_TARGET_STACK offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_SDL_EVENT_TYPE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SDL_EVENT_TYPE offset"); } }
namespace { namespace check_SDL_EVENT_WINDOW { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, window)==0, "Check SDL_EVENT_WINDOW offset"); } }
namespace { namespace check_SDL_WINDOW_EVENT_EVENT { using lc_type=SDL_WindowEvent; static_assert(__builtin_offsetof(lc_type, event)==12, "Check SDL_WINDOW_EVENT_EVENT offset"); } }
namespace { namespace check_IM_GUI_TEXT_FILTER_INPUT_BUF { using lc_type=ImGuiTextFilter; static_assert(__builtin_offsetof(lc_type, InputBuf)==0, "Check IM_GUI_TEXT_FILTER_INPUT_BUF offset"); } }
namespace { namespace check_PATH_RESOLVED { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, resolved)==2052, "Check PATH_RESOLVED offset"); } }
namespace { namespace check_SCRIPT_FILE_FILE_PATH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, file_path)==72, "Check SCRIPT_FILE_FILE_PATH offset"); } }
namespace { namespace check_SCRIPT_FILE_UNEXPANDED_CONTENTS { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, unexpanded_contents)==8, "Check SCRIPT_FILE_UNEXPANDED_CONTENTS offset"); } }
static_assert(sizeof(ASDebugger::global_breakpoints) == 24, "Global layout of ASDebugger::global_breakpoints");
static_assert(sizeof(ASDebugger::active_contexts) == 24, "Global layout of ASDebugger::active_contexts");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ASDebugger::Variable>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::set<void *>) == 48, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ASContext *) == 8, "Element size for ASContext *");
static_assert(sizeof(ASDebugger::Variable)==24, "Rust element width");
static_assert(sizeof(std::pair<std::string, int>)==40, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<void *>>::Node)==40 && sizeof(lc::TreeLayout<std::set<void *>>::Value)==8, "Rust Tree node");

static_assert(__builtin_offsetof(ASDebugger, current_line) == 4280 && sizeof(((ASDebugger*)nullptr)->current_line) == 4, "Check AS_DEBUGGER_CURRENT_LINE view");
