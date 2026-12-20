// ABI storage, native library calls and class dispatch for Scripting/scriptparams.
// Game logic lives in ../src/scripting/scriptparams.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: scriptparams.cpp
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
#include "scriptparams.h"

#include <Scripting/angelscript/ascontext.h>
#include <Internal/memwrite.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Main/engine.h>
#include <Online/online.h>

#include <tinyxml.h>

#include <sstream>

static_assert(sizeof(ScriptParams) == 56);
static_assert(sizeof(ScriptParam) == 88 && sizeof(ScriptParamParts::Editor) == 40);
static_assert(sizeof(std::pair<const std::string, ScriptParam>) == 120);

namespace {

}  // namespace

namespace {

}

namespace { namespace check_SCRIPT_PARAMS_PARAMETER_MAP { using lc_type=ScriptParams; static_assert(__builtin_offsetof(lc_type, parameter_map_)==8, "Check SCRIPT_PARAMS_PARAMETER_MAP offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SCRIPT_PARAMS_OBJ_ID { using lc_type=ScriptParams; static_assert(__builtin_offsetof(lc_type, obj_id)==0, "Check SCRIPT_PARAMS_OBJ_ID offset"); } }
namespace { namespace check_SCRIPT_PARAM_STR_VAL { using lc_type=ScriptParam; static_assert(__builtin_offsetof(lc_type, str_val_)==48, "Check SCRIPT_PARAM_STR_VAL offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SCRIPT_PARAM_TYPE { using lc_type=ScriptParam; static_assert(__builtin_offsetof(lc_type, type_)==40, "Check SCRIPT_PARAM_TYPE offset"); } }
namespace { namespace check_SCRIPT_PARAM_EDITOR { using lc_type=ScriptParam; static_assert(__builtin_offsetof(lc_type, editor_)==0, "Check SCRIPT_PARAM_EDITOR offset"); } }
namespace { namespace check_EDITOR_TYPE { using lc_type=ScriptParamParts::Editor; static_assert(__builtin_offsetof(lc_type, type_)==0, "Check EDITOR_TYPE offset"); } }
namespace { namespace check_EDITOR_DETAILS { using lc_type=ScriptParamParts::Editor; static_assert(__builtin_offsetof(lc_type, details_)==8, "Check EDITOR_DETAILS offset"); } }

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<ScriptParamMap>::Node)==152, "editor parameter map layout");
static_assert(__builtin_offsetof(ScriptParam, i_val_) == 80 && __builtin_offsetof(ScriptParam, f_val_) == 80);
static_assert(ScriptParamEditorType::UNDEFINED == 0 && ScriptParam::OTHER == 4);
