// ABI storage, native library calls and class dispatch for Asset/Asset/objectfile.
// Game logic lives in ../src/asset/asset/objectfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: objectfile.cpp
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
#include "objectfile.h"

#include <Asset/Asset/character.h>
#include <Asset/Asset/material.h>

#include <XML/xml_helper.h>
#include <Internal/filesystem.h>
#include <Graphics/shaders.h>
#include <Scripting/scriptfile.h>
#include <Logging/logdata.h>
#include <Game/detailobjectlayer.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <cmath>
#include <map>
#include <string>



namespace { namespace check_OBJECT_FILE_SUB_ERROR { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, sub_error)==816, "Check OBJECT_FILE_SUB_ERROR offset"); } }
namespace { namespace check_OBJECT_FILE_MODSOURCE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, modsource_)==760, "Check OBJECT_FILE_MODSOURCE offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map)==88, "Check OBJECT_FILE_COLOR_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map)==120, "Check OBJECT_FILE_NORMAL_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_OBJECT_FILE_MATERIAL_PATH { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, material_path)==312, "Check OBJECT_FILE_MATERIAL_PATH offset"); } }
namespace { namespace check_OBJECT_FILE_WEIGHT_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, weight_map)==344, "Check OBJECT_FILE_WEIGHT_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_GROUND_OFFSET { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, ground_offset)==744, "Check OBJECT_FILE_GROUND_OFFSET offset"); } }
namespace { namespace check_OBJECT_FILE_PALETTE_MAP_PATH { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, palette_map_path)==376, "Check OBJECT_FILE_PALETTE_MAP_PATH offset"); } }
namespace { namespace check_OBJECT_FILE_PALETTE_LABEL { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, palette_label)==408, "Check OBJECT_FILE_PALETTE_LABEL offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_COLOR_MAPS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_color_maps)==568, "Check OBJECT_FILE_M_DETAIL_COLOR_MAPS offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_NORMAL_MAPS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_normal_maps)==592, "Check OBJECT_FILE_M_DETAIL_NORMAL_MAPS offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_MAP_SCALE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_map_scale)==640, "Check OBJECT_FILE_M_DETAIL_MAP_SCALE offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_MATERIALS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_materials)==616, "Check OBJECT_FILE_M_DETAIL_MATERIALS offset"); } }
namespace { namespace check_OBJECT_FILE_M_DETAIL_OBJECT_LAYERS { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, m_detail_object_layers)==664, "Check OBJECT_FILE_M_DETAIL_OBJECT_LAYERS offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSPARENT { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, transparent)==736, "Check OBJECT_FILE_TRANSPARENT offset"); } }
namespace { namespace check_OBJECT_FILE_BUSH_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, bush_collision)==742, "Check OBJECT_FILE_BUSH_COLLISION offset"); } }
namespace { namespace check_OBJECT_FILE_NO_COLLISION { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, no_collision)==740, "Check OBJECT_FILE_NO_COLLISION offset"); } }
namespace { namespace check_OBJECT_FILE_TERRAIN_FIXED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, terrain_fixed)==738, "Check OBJECT_FILE_TERRAIN_FIXED offset"); } }
namespace { namespace check_OBJECT_FILE_DOUBLE_SIDED { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, double_sided)==737, "Check OBJECT_FILE_DOUBLE_SIDED offset"); } }
namespace { namespace check_OBJECT_FILE_CLAMP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, clamp_texture)==741, "Check OBJECT_FILE_CLAMP_TEXTURE offset"); } }
namespace { namespace check_OBJECT_FILE_DYNAMIC { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, dynamic)==739, "Check OBJECT_FILE_DYNAMIC offset"); } }
namespace { namespace check_OBJECT_FILE_LABEL { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, label)==280, "Check OBJECT_FILE_LABEL offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_TINT { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_tint)==748, "Check OBJECT_FILE_COLOR_TINT offset"); } }
namespace { namespace check_OBJECT_FILE_AVG_COLOR { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, avg_color)==688, "Check OBJECT_FILE_AVG_COLOR offset"); } }
namespace { namespace check_OBJECT_FILE_AVG_COLOR_SRGB { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, avg_color_srgb)==712, "Check OBJECT_FILE_AVG_COLOR_SRGB offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSLUCENCY_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, translucency_map)==152, "Check OBJECT_FILE_TRANSLUCENCY_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_WIND_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, wind_map)==216, "Check OBJECT_FILE_WIND_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_SHARPNESS_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, sharpness_map)==248, "Check OBJECT_FILE_SHARPNESS_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map_texture)==768, "Check OBJECT_FILE_COLOR_MAP_TEXTURE offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map_texture)==784, "Check OBJECT_FILE_NORMAL_MAP_TEXTURE offset"); } }
namespace { namespace check_OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, translucency_map_texture)==800, "Check OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_SHADERS_SHADER_DIR_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shader_dir_path)==56, "Check SHADERS_SHADER_DIR_PATH offset"); } }
static_assert(
    sizeof(DetailObjectLayer)==112 &&
    __builtin_offsetof(DetailObjectLayer,obj_path)==0 &&
    std::is_same<decltype(DetailObjectLayer::obj_path),std::string>::value &&
    __builtin_offsetof(DetailObjectLayer,weight_path)==32 &&
    std::is_same<decltype(DetailObjectLayer::weight_path),std::string>::value, "Check DetailObjectLayer destruction");

// Native value semantics used by view/vector.rs.

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

static_assert(sizeof(ObjectFile)==824 && alignof(ObjectFile)==8,"asset object storage");
