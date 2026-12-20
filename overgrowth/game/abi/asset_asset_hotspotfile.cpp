// ABI storage, native library calls and class dispatch for Asset/Asset/hotspotfile.
// Game logic lives in ../src/asset/asset/hotspotfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: hotspotfile.cpp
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
#include "hotspotfile.h"

#include <Asset/Asset/character.h>
#include <Asset/Asset/material.h>

#include <XML/xml_helper.h>
#include <Internal/filesystem.h>
#include <Graphics/shaders.h>
#include <Scripting/scriptfile.h>
#include <Logging/logdata.h>

#include <tinyxml.h>

#include <map>
#include <string>
#include <cmath>



namespace { namespace check_HOTSPOT_FILE_SUB_ERROR { using lc_type=HotspotFile; static_assert(__builtin_offsetof(lc_type, sub_error)==120, "Check HOTSPOT_FILE_SUB_ERROR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_HOTSPOT_FILE_BILLBOARD_COLOR_MAP { using lc_type=HotspotFile; static_assert(__builtin_offsetof(lc_type, billboard_color_map)==56, "Check HOTSPOT_FILE_BILLBOARD_COLOR_MAP offset"); } }
namespace { namespace check_HOTSPOT_FILE_SCRIPT { using lc_type=HotspotFile; static_assert(__builtin_offsetof(lc_type, script)==88, "Check HOTSPOT_FILE_SCRIPT offset"); } }

static_assert(sizeof(HotspotFile)==128 && alignof(HotspotFile)==8,"asset object storage");
