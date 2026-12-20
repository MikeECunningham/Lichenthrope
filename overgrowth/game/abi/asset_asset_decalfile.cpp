// ABI storage, native library calls and class dispatch for Asset/Asset/decalfile.
// Game logic lives in ../src/asset/asset/decalfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: decalfile.cpp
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
#include "decalfile.h"

#include <Asset/Asset/character.h>
#include <Asset/Asset/material.h>

#include <XML/xml_helper.h>
#include <Internal/filesystem.h>
#include <Graphics/shaders.h>
#include <Scripting/scriptfile.h>
#include <Logging/logdata.h>

#include <tinyxml.h>

#include <cmath>
#include <map>
#include <string>



namespace { namespace check_DECAL_FILE_SUB_ERROR { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, sub_error)==156, "Check DECAL_FILE_SUB_ERROR offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_DECAL_FILE_COLOR_MAP { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, color_map)==56, "Check DECAL_FILE_COLOR_MAP offset"); } }
namespace { namespace check_DECAL_FILE_NORMAL_MAP { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, normal_map)==88, "Check DECAL_FILE_NORMAL_MAP offset"); } }
namespace { namespace check_DECAL_FILE_SHADER_NAME { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, shader_name)==120, "Check DECAL_FILE_SHADER_NAME offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_SHADERS_SHADER_DIR_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shader_dir_path)==56, "Check SHADERS_SHADER_DIR_PATH offset"); } }

static_assert(sizeof(DecalFile)==160 && alignof(DecalFile)==8,"asset object storage");
