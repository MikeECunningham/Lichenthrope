// ABI storage, native library calls and class dispatch for GUI/scriptable_ui.
// Game logic lives in ../src/gui/scriptable_ui.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: scriptable_ui.cpp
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
#include "scriptable_ui.h"

#include <GUI/IMUI/imui.h>
#include <GUI/IMUI/imui_script.h>
#include <GUI/player_menu_context.h>

#include <Scripting/angelscript/asfuncs.h>

#include <Graphics/hudimage.h>
#include <Graphics/text.h>

#include <Game/levelset_script.h>
#include <Game/savefile.h>
#include <Game/savefile_script.h>

#include <Internal/levelxml_script.h>
#include <Internal/filesystem.h>
#include <Internal/common.h>
#include <Internal/profiler.h>
#include <Internal/locale.h>

#include <Utility/assert.h>
#include <Main/engine.h>

#include <cassert>

namespace {
}  // Anonymous namespace


namespace { namespace check_SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, mod_activation_change_)==25, "Check SCRIPTABLE_UI_MOD_ACTIVATION_CHANGE offset"); } }
namespace { namespace check_SCRIPTABLE_UI_AS_CONTEXT { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, as_context)==88, "Check SCRIPTABLE_UI_AS_CONTEXT offset"); } }
namespace { namespace check_SCRIPTABLE_UI_HUD_IMAGES { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, hud_images)==8, "Check SCRIPTABLE_UI_HUD_IMAGES offset"); } }
namespace { namespace check_AS_CONTEXT_DBG { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, dbg)==48, "Check AS_CONTEXT_DBG offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_SCRIPTABLE_UI_AS_FUNCS { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, as_funcs)==48, "Check SCRIPTABLE_UI_AS_FUNCS offset"); } }
namespace { namespace check_SCRIPTABLE_UI_CURRENT_WINDOW_DIMS { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, currentWindowDims)==40, "Check SCRIPTABLE_UI_CURRENT_WINDOW_DIMS offset"); } }
namespace { namespace check_SCRIPTABLE_UI_INITIALIZED { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, initialized_)==26, "Check SCRIPTABLE_UI_INITIALIZED offset"); } }
namespace { namespace check_AS_ARG_TYPE { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ARG_TYPE offset"); } }
namespace { namespace check_AS_ARG_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AS_ARG_DATA offset"); } }
namespace { namespace check_SCRIPTABLE_UI_NOTIFICATION_CALLBACK { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, notification_callback_)==32, "Check SCRIPTABLE_UI_NOTIFICATION_CALLBACK offset"); } }
namespace { namespace check_SCRIPTABLE_UI_CALLBACK_INSTANCE { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, callback_instance_)==16, "Check SCRIPTABLE_UI_CALLBACK_INSTANCE offset"); } }
namespace { namespace check_SCRIPTABLE_UI_TO_DELETE { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, to_delete_)==24, "Check SCRIPTABLE_UI_TO_DELETE offset"); } }
static_assert(sizeof(HUDImages)==24 && alignof(HUDImages)<=alignof(long double), "Check HUDImages allocation");

static_assert(sizeof(ScriptableUI)==96 && sizeof(HUDImages)==24);
