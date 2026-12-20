// ABI storage, native library calls and class dispatch for Asset/Asset/levelset.
// Game logic lives in ../src/asset/asset/levelset.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: levelset.cpp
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
#include "levelset.h"

#include <XML/xml_helper.h>
#include <Logging/logdata.h>

#include <tinyxml.h>



namespace { namespace check_LEVEL_SET_SUB_ERROR { using lc_type=LevelSet; static_assert(__builtin_offsetof(lc_type, sub_error)==80, "Check LEVEL_SET_SUB_ERROR offset"); } }
namespace { namespace check_LEVEL_SET_LEVEL_PATHS { using lc_type=LevelSet; static_assert(__builtin_offsetof(lc_type, level_paths_)==56, "Check LEVEL_SET_LEVEL_PATHS offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }

static_assert(sizeof(LevelSet)==88 && alignof(LevelSet)==8,"asset object storage");
