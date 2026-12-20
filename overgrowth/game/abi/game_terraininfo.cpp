// ABI storage, native library calls and class dispatch for Game/terraininfo.
// Game logic lives in ../src/game/terraininfo.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: terraininfo.cpp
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
#include "terraininfo.h"

#include <Internal/comma_separated_list.h>
#include <Internal/filesystem.h>
#include <Internal/returnpathutil.h>
#include <Internal/levelxml.h>

#include <Asset/Asset/material.h>
#include <Logging/logdata.h>
#include <Game/detailobjectlayer.h>

#include <tinyxml.h>


namespace { namespace check_TERRAIN_INFO_MINIMAL { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, minimal)==0, "Check TERRAIN_INFO_MINIMAL offset"); } }
namespace { namespace check_TERRAIN_INFO_HEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, heightmap)==8, "Check TERRAIN_INFO_HEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_WEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, weightmap)==72, "Check TERRAIN_INFO_WEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_MODEL_OVERRIDE { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, model_override)==104, "Check TERRAIN_INFO_MODEL_OVERRIDE offset"); } }
namespace { namespace check_TERRAIN_INFO_SHADER_EXTRA { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, shader_extra)==136, "Check TERRAIN_INFO_SHADER_EXTRA offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_MAP_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_map_info)==168, "Check TERRAIN_INFO_DETAIL_MAP_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_OBJECT_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_object_info)==192, "Check TERRAIN_INFO_DETAIL_OBJECT_INFO offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OBJ_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, obj_path)==0, "Check DETAIL_OBJECT_LAYER_OBJ_PATH offset"); } }

// Native value semantics used by view/vector.rs.
