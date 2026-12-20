// ABI storage, native library calls and class dispatch for Asset/Asset/actorfile.
// Game logic lives in ../src/asset/asset/actorfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: actorfile.cpp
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

#include "actorfile.h"

#include <Asset/Asset/character.h>
#include <Asset/Asset/material.h>
#include <Asset/assetloaderrors.h>

#include <XML/xml_helper.h>
#include <Internal/filesystem.h>
#include <Graphics/shaders.h>
#include <Scripting/scriptfile.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <cmath>
#include <map>
#include <string>

using std::string;

extern string script_dir_path;



namespace { namespace check_ACTOR_FILE_LOAD_ERROR { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, load_error)==120, "Check ACTOR_FILE_LOAD_ERROR offset"); } }
namespace { namespace check_ACTOR_FILE_CHARACTER { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, character)==88, "Check ACTOR_FILE_CHARACTER offset"); } }
namespace { namespace check_ACTOR_FILE_SCRIPT { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, script)==56, "Check ACTOR_FILE_SCRIPT offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
static_assert(sizeof(script_dir_path) == 32, "Global layout of script_dir_path");

static_assert(sizeof(ActorFile)==128 && alignof(ActorFile)==8,"asset object storage");
