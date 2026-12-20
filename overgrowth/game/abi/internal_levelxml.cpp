// ABI storage, native library calls and class dispatch for Internal/levelxml.
// Game logic lives in ../src/internal/levelxml.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: levelxml.cpp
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
#include <Internal/levelxml.h>
#include <Internal/comma_separated_list.h>
#include <Internal/filesystem.h>
#include <Internal/returnpathutil.h>

#include <Asset/Asset/material.h>
#include <Asset/Asset/spawnpointinfo.h>

#include <Logging/logdata.h>
#include <Game/detailobjectlayer.h>
#include <Utility/strings.h>
#include <AI/navmeshparameters.h>

#include <tinyxml.h>

void ExtractLevelName(const std::string& path, std::string& str);

void GetXMLVersionFromDoc(TiXmlDocument& doc, std::string& str);

void HandleDetailMaps(std::vector<DetailMapInfo>& dmiv, const TiXmlElement* field);

void HandleDetailObjects(std::vector<DetailObjectLayer>& dolv, const TiXmlElement* field);

void HandleTerrain(TerrainInfo& ti, const TiXmlElement* old);

void HandleSky(SkyInfo& si, const TiXmlElement* old);

bool GetBoolFieldAttribute(const TiXmlElement* field, const std::string& attr);

int GetIntFieldAttribute(const TiXmlElement* field, const std::string& attr);

void HandleOutOfDate(OutOfDateInfo& oodi, const TiXmlElement* field);

void HandleAmbientSounds(std::vector<std::string>& as, const TiXmlElement* old);

void ParseElementTextIntoVector(std::vector<std::string>& vec, const TiXmlElement* field);

void HandleSpawnPoints(SpawnPointInfo& spi, const TiXmlElement* el);

void HandleRecentItems(std::vector<SpawnerItem>& siv, const TiXmlElement* el);

void HandleLoadingScreen(LoadingScreen& siv, const TiXmlElement* el);


namespace { namespace check_DETAIL_MAP_INFO_COLORPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, colorpath)==0, "Check DETAIL_MAP_INFO_COLORPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_NORMALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, normalpath)==32, "Check DETAIL_MAP_INFO_NORMALPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_MATERIALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, materialpath)==64, "Check DETAIL_MAP_INFO_MATERIALPATH offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_MAP_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_map_info)==168, "Check TERRAIN_INFO_DETAIL_MAP_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_OBJECT_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_object_info)==192, "Check TERRAIN_INFO_DETAIL_OBJECT_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_HEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, heightmap)==8, "Check TERRAIN_INFO_HEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_MODEL_OVERRIDE { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, model_override)==104, "Check TERRAIN_INFO_MODEL_OVERRIDE offset"); } }
namespace { namespace check_TERRAIN_INFO_SHADER_EXTRA { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, shader_extra)==136, "Check TERRAIN_INFO_SHADER_EXTRA offset"); } }
namespace { namespace check_TERRAIN_INFO_WEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, weightmap)==72, "Check TERRAIN_INFO_WEIGHTMAP offset"); } }
namespace { namespace check_SKY_INFO_DOME_TEXTURE_PATH { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, dome_texture_path)==0, "Check SKY_INFO_DOME_TEXTURE_PATH offset"); } }
namespace { namespace check_SKY_INFO_RAY_TO_SUN { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, ray_to_sun)==40, "Check SKY_INFO_RAY_TO_SUN offset"); } }
namespace { namespace check_SKY_INFO_SUN_ANGULAR_RAD { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, sun_angular_rad)==32, "Check SKY_INFO_SUN_ANGULAR_RAD offset"); } }
namespace { namespace check_SKY_INFO_SUN_COLOR_ANGLE { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, sun_color_angle)==36, "Check SKY_INFO_SUN_COLOR_ANGLE offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_SHADOW { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, shadow)==0, "Check OUT_OF_DATE_INFO_SHADOW offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_AO { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, ao)==1, "Check OUT_OF_DATE_INFO_AO offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_NAV_MESH { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh)==2, "Check OUT_OF_DATE_INFO_NAV_MESH offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_NAV_MESH_PARAM_HASH { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh_param_hash)==4, "Check OUT_OF_DATE_INFO_NAV_MESH_PARAM_HASH offset"); } }
namespace { namespace check_SPAWN_POINT_INFO_TRANSLATION { using lc_type=SpawnPointInfo; static_assert(__builtin_offsetof(lc_type, translation)==56, "Check SPAWN_POINT_INFO_TRANSLATION offset"); } }
namespace { namespace check_SPAWN_POINT_INFO_SCALE { using lc_type=SpawnPointInfo; static_assert(__builtin_offsetof(lc_type, scale)==68, "Check SPAWN_POINT_INFO_SCALE offset"); } }
namespace { namespace check_SPAWN_POINT_INFO_ROTATION { using lc_type=SpawnPointInfo; static_assert(__builtin_offsetof(lc_type, rotation)==80, "Check SPAWN_POINT_INFO_ROTATION offset"); } }
namespace { namespace check_SPAWNER_ITEM_DISPLAY_NAME { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, display_name)==32, "Check SPAWNER_ITEM_DISPLAY_NAME offset"); } }
namespace { namespace check_SPAWNER_ITEM_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, path)==64, "Check SPAWNER_ITEM_PATH offset"); } }
namespace { namespace check_SPAWNER_ITEM_THUMBNAIL_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, thumbnail_path)==96, "Check SPAWNER_ITEM_THUMBNAIL_PATH offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }
namespace { namespace check_LEVEL_INFO_XML_VERSION { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, xml_version_)==0, "Check LEVEL_INFO_XML_VERSION offset"); } }
namespace { namespace check_LEVEL_INFO_LEVEL_NAME { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, level_name_)==32, "Check LEVEL_INFO_LEVEL_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_PATH { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, path_)==64, "Check LEVEL_INFO_PATH offset"); } }
namespace { namespace check_LEVEL_INFO_AMBIENT_SOUNDS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, ambient_sounds_)==288, "Check LEVEL_INFO_AMBIENT_SOUNDS offset"); } }
namespace { namespace check_LEVEL_INFO_DESC_LIST { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, desc_list_)==656, "Check LEVEL_INFO_DESC_LIST offset"); } }
namespace { namespace check_LEVEL_INFO_SPM { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, spm_)==680, "Check LEVEL_INFO_SPM offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_DESCRIPTION { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_description_)==256, "Check LEVEL_INFO_VISIBLE_DESCRIPTION offset"); } }
namespace { namespace check_LEVEL_INFO_LOADING_SCREEN { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, loading_screen_)==344, "Check LEVEL_INFO_LOADING_SCREEN offset"); } }
namespace { namespace check_LEVEL_INFO_NAV_MESH_PARAMETERS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==312, "Check LEVEL_INFO_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_NAME { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_name_)==224, "Check LEVEL_INFO_VISIBLE_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_NPC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, npc_script_)==192, "Check LEVEL_INFO_NPC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_OUT_OF_DATE_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, out_of_date_info_)==592, "Check LEVEL_INFO_OUT_OF_DATE_INFO offset"); } }
namespace { namespace check_LEVEL_INFO_PC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, pc_script_)==160, "Check LEVEL_INFO_PC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_RECENTLY_CREATED_ITEMS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, recently_created_items_)==752, "Check LEVEL_INFO_RECENTLY_CREATED_ITEMS offset"); } }
namespace { namespace check_LEVEL_INFO_SHADER { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, shader_)==96, "Check LEVEL_INFO_SHADER offset"); } }
namespace { namespace check_LEVEL_INFO_SHADOWS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, shadows_)==776, "Check LEVEL_INFO_SHADOWS offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_)==128, "Check LEVEL_INFO_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_SKY_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, sky_info_)==600, "Check LEVEL_INFO_SKY_INFO offset"); } }
namespace { namespace check_LEVEL_INFO_TERRAIN_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, terrain_info_)==376, "Check LEVEL_INFO_TERRAIN_INFO offset"); } }
static_assert(
    sizeof(DetailObjectLayer)==112 &&
    __builtin_offsetof(DetailObjectLayer,obj_path)==0 &&
    std::is_same<decltype(DetailObjectLayer::obj_path),std::string>::value &&
    __builtin_offsetof(DetailObjectLayer,weight_path)==32 &&
    std::is_same<decltype(DetailObjectLayer::weight_path),std::string>::value, "Check DetailObjectLayer destruction");
static_assert(
    sizeof(CSLIterator)==40 &&
    __builtin_offsetof(CSLIterator,str_)==0 &&
    std::is_same<decltype(CSLIterator::str_),std::string>::value, "Check CSLIterator destruction");
static_assert(
    sizeof(SpawnerItem)==128 &&
    __builtin_offsetof(SpawnerItem,mod_source_title)==0 &&
    std::is_same<decltype(SpawnerItem::mod_source_title),std::string>::value &&
    __builtin_offsetof(SpawnerItem,display_name)==32 &&
    std::is_same<decltype(SpawnerItem::display_name),std::string>::value &&
    __builtin_offsetof(SpawnerItem,path)==64 &&
    std::is_same<decltype(SpawnerItem::path),std::string>::value &&
    __builtin_offsetof(SpawnerItem,thumbnail_path)==96 &&
    std::is_same<decltype(SpawnerItem::thumbnail_path),std::string>::value, "Check SpawnerItem destruction");

// Native value semantics used by view/vector.rs.
