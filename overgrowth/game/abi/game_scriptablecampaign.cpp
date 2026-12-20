// ABI storage, native library calls and class dispatch for Game/scriptablecampaign.
// Game logic lives in ../src/game/scriptablecampaign.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: scriptablecampaign.cpp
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
#include "scriptablecampaign.h"

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/asfuncs.h>

#include <Game/levelset_script.h>
#include <Game/savefile.h>
#include <Game/savefile_script.h>
#include <Game/level.h>

#include <Internal/levelxml_script.h>
#include <Internal/filesystem.h>
#include <Internal/modloading.h>
#include <Internal/common.h>
#include <Internal/profiler.h>

#include <Graphics/text.h>
#include <Utility/assert.h>
#include <Main/engine.h>


namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID { using lc_type=ScriptableCampaign; static_assert(__builtin_offsetof(lc_type, campaign_id)==0, "Check SCRIPTABLE_CAMPAIGN_CAMPAIGN_ID offset"); } }
namespace { namespace check_SCRIPTABLE_CAMPAIGN_AS_CONTEXT { using lc_type=ScriptableCampaign; static_assert(__builtin_offsetof(lc_type, as_context)==32, "Check SCRIPTABLE_CAMPAIGN_AS_CONTEXT offset"); } }
namespace { namespace check_SCRIPTABLE_CAMPAIGN_AS_FUNCS { using lc_type=ScriptableCampaign; static_assert(__builtin_offsetof(lc_type, as_funcs)==40, "Check SCRIPTABLE_CAMPAIGN_AS_FUNCS offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
