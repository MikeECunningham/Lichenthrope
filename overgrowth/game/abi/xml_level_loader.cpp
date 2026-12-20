// ABI storage, native library calls and class dispatch for XML/level_loader.
// Game logic lives in ../src/xml/level_loader.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: level_loader.cpp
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

#include <Internal/profiler.h>
#include <Online/pvp_settings.h>
#include <Scripting/scriptparams.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>
#include <Internal/dialogues.h>
#include <Internal/error.h>
#include <Internal/datemodified.h>
#include <Internal/locale.h>
#include <Internal/memwrite.h>
#include <Internal/levelxml.h>
#include <Internal/config.h>

#include <Objects/terrainobject.h>
#include <Objects/cameraobject.h>
#include <Objects/editorcameraobject.h>
#include <Objects/envobject.h>
#include <Objects/movementobject.h>
#include <Objects/group.h>
#include <Objects/hotspot.h>
#include <Objects/decalobject.h>
#include <Objects/hotspot.h>

#include <XML/xml_helper.h>
#include <XML/level_loader.h>
#include <XML/lobby_layouts.h>

#include <Graphics/models.h>
#include <Graphics/camera.h>
#include <Graphics/sky.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/font_renderer.h>
#include <Graphics/particles.h>
#include <Graphics/text.h>

#include <Asset/Asset/ambientsounds.h>
#include <Asset/Asset/skeletonasset.h>
#include <Asset/Asset/syncedanimation.h>
#include <Asset/Asset/voicefile.h>

#include <Sound/sound.h>
#include <Sound/threaded_sound_wrapper.h>

#include <Main/scenegraph.h>
#include <Math/vec4.h>
#include <Editors/map_editor.h>
#include <Game/level.h>
#include <Logging/logdata.h>
#include <GUI/widgetframework.h>
#include <Online/online.h>

#include <tinyxml.h>

extern std::string script_dir_path;
extern bool g_level_shadows;

void LoadTerrain(SceneGraph& s, const TerrainInfo& ti);

void AddCamera(SceneGraph& s);

struct IDAndType {
    int id;
    EntityType type;
    EntityDescription* desc;
    uint32_t counter;  // we use this counter to guarantee the same order on all systems when two objects are otherwise identical.
};

// Finds entity IDs that are used more than once, and replaces repeats with -1 so they will be automatically reassigned

extern TextAtlasRenderer g_text_atlas_renderer;
extern TextAtlas g_text_atlas[kNumTextAtlas];
extern ASTextContext g_as_text_context;
extern const char* font_path;

void AnalyzeForLineBreaks(char* str, int len);

namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_CAMERA_OBJECT_CONTROLLED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, controlled)==648, "Check CAMERA_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_CAMERA_OBJECT_HAS_POSITION_INITIALIZED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, has_position_initialized)==713, "Check CAMERA_OBJECT_HAS_POSITION_INITIALIZED offset"); } }
namespace { namespace check_ID_AND_TYPE_ID { using lc_type=IDAndType; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ID_AND_TYPE_ID offset"); } }
namespace { namespace check_ID_AND_TYPE_TYPE { using lc_type=IDAndType; static_assert(__builtin_offsetof(lc_type, type)==4, "Check ID_AND_TYPE_TYPE offset"); } }
namespace { namespace check_ID_AND_TYPE_COUNTER { using lc_type=IDAndType; static_assert(__builtin_offsetof(lc_type, counter)==16, "Check ID_AND_TYPE_COUNTER offset"); } }
namespace { namespace check_ID_AND_TYPE_DESC { using lc_type=IDAndType; static_assert(__builtin_offsetof(lc_type, desc)==8, "Check ID_AND_TYPE_DESC offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_TEXT_METRICS_BOUNDS { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, bounds)==8, "Check TEXT_METRICS_BOUNDS offset"); } }
namespace { namespace check_LEVEL_INFO_SHADOWS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, shadows_)==776, "Check LEVEL_INFO_SHADOWS offset"); } }
namespace { namespace check_LEVEL_INFO_SPM { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, spm_)==680, "Check LEVEL_INFO_SPM offset"); } }
namespace { namespace check_ENGINE_LOAD_SCREEN_TIP { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, load_screen_tip)==4600, "Check ENGINE_LOAD_SCREEN_TIP offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_)==128, "Check LEVEL_INFO_SCRIPT offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT_PATHS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_paths_)==728, "Check LEVEL_INFO_SCRIPT_PATHS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_has_been_previously_saved_)==4820, "Check SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_LEVEL_NAME { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, level_name_)==32, "Check LEVEL_INFO_LEVEL_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_VISIBLE_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_visible_name_)==4856, "Check SCENE_GRAPH_LEVEL_VISIBLE_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_NAME { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_name_)==224, "Check LEVEL_INFO_VISIBLE_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_visible_description_)==4888, "Check SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_DESCRIPTION { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_description_)==256, "Check LEVEL_INFO_VISIBLE_DESCRIPTION offset"); } }
namespace { namespace check_GRAPHICS_POST_SHADER_NAME { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_shader_name)==1464, "Check GRAPHICS_POST_SHADER_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_SHADER { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, shader_)==96, "Check LEVEL_INFO_SHADER offset"); } }
namespace { namespace check_LEVEL_INFO_TERRAIN_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, terrain_info_)==376, "Check LEVEL_INFO_TERRAIN_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_LEVEL_INFO_DESC_LIST { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, desc_list_)==656, "Check LEVEL_INFO_DESC_LIST offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_LEVEL_INFO_SKY_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, sky_info_)==600, "Check LEVEL_INFO_SKY_INFO offset"); } }
namespace { namespace check_CAMERA_M_CAMERA_OBJECT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, m_camera_object)==1240, "Check CAMERA_M_CAMERA_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_LEVEL_INFO_OUT_OF_DATE_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, out_of_date_info_)==592, "Check LEVEL_INFO_OUT_OF_DATE_INFO offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_NAV_MESH { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh)==2, "Check OUT_OF_DATE_INFO_NAV_MESH offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date_chunk)==1724, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK offset"); } }
namespace { namespace check_LEVEL_INFO_NAV_MESH_PARAMETERS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==312, "Check LEVEL_INFO_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_GENERATE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, generate)==0, "Check NAV_MESH_PARAMETERS_GENERATE offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_LEVEL_INFO_AMBIENT_SOUNDS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, ambient_sounds_)==288, "Check LEVEL_INFO_AMBIENT_SOUNDS offset"); } }
namespace { namespace check_TERRAIN_INFO_HEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, heightmap)==8, "Check TERRAIN_INFO_HEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_SHADER_EXTRA { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, shader_extra)==136, "Check TERRAIN_INFO_SHADER_EXTRA offset"); } }
namespace { namespace check_TERRAIN_INFO_WEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, weightmap)==72, "Check TERRAIN_INFO_WEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_MODEL_OVERRIDE { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, model_override)==104, "Check TERRAIN_INFO_MODEL_OVERRIDE offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_MAP_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_map_info)==168, "Check TERRAIN_INFO_DETAIL_MAP_INFO offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_COLORPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, colorpath)==0, "Check DETAIL_MAP_INFO_COLORPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_NORMALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, normalpath)==32, "Check DETAIL_MAP_INFO_NORMALPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_MATERIALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, materialpath)==64, "Check DETAIL_MAP_INFO_MATERIALPATH offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_OBJECT_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_object_info)==192, "Check TERRAIN_INFO_DETAIL_OBJECT_INFO offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OBJ_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, obj_path)==0, "Check DETAIL_OBJECT_LAYER_OBJ_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_WEIGHT_PATH { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, weight_path)==32, "Check DETAIL_OBJECT_LAYER_WEIGHT_PATH offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_NORMAL_CONFORM { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, normal_conform)==68, "Check DETAIL_OBJECT_LAYER_NORMAL_CONFORM offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_DENSITY { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, density)==64, "Check DETAIL_OBJECT_LAYER_DENSITY offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_embed)==72, "Check DETAIL_OBJECT_LAYER_MIN_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_EMBED { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_embed)==76, "Check DETAIL_OBJECT_LAYER_MAX_EMBED offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MIN_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, min_scale)==80, "Check DETAIL_OBJECT_LAYER_MIN_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_MAX_SCALE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, max_scale)==84, "Check DETAIL_OBJECT_LAYER_MAX_SCALE offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_VIEW_DIST { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, view_dist)==88, "Check DETAIL_OBJECT_LAYER_VIEW_DIST offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_JITTER_DEGREES { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, jitter_degrees)==92, "Check DETAIL_OBJECT_LAYER_JITTER_DEGREES offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_OVERBRIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, overbright)==96, "Check DETAIL_OBJECT_LAYER_OVERBRIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_TINT_WEIGHT { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, tint_weight)==100, "Check DETAIL_OBJECT_LAYER_TINT_WEIGHT offset"); } }
namespace { namespace check_DETAIL_OBJECT_LAYER_COLLISION_TYPE { using lc_type=DetailObjectLayer; static_assert(__builtin_offsetof(lc_type, collision_type)==104, "Check DETAIL_OBJECT_LAYER_COLLISION_TYPE offset"); } }
namespace { namespace check_PATH_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, source)==4100, "Check PATH_SOURCE offset"); } }
namespace { namespace check_LEVEL_LOADING_SCREEN { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, loading_screen_)==80, "Check LEVEL_LOADING_SCREEN offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }
namespace { namespace check_LEVEL_NAV_MESH_PARAMETERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==52, "Check LEVEL_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_AMBIENT_TRIANGLE_PATH { using lc_type=AmbientTriangle; static_assert(__builtin_offsetof(lc_type, path)==0, "Check AMBIENT_TRIANGLE_PATH offset"); } }
namespace { namespace check_SPAWNER_ITEM_DISPLAY_NAME { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, display_name)==32, "Check SPAWNER_ITEM_DISPLAY_NAME offset"); } }
namespace { namespace check_SPAWNER_ITEM_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, path)==64, "Check SPAWNER_ITEM_PATH offset"); } }
namespace { namespace check_SPAWNER_ITEM_THUMBNAIL_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, thumbnail_path)==96, "Check SPAWNER_ITEM_THUMBNAIL_PATH offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IDAndType>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<std::string>) == 24, "container ABI");
static_assert(sizeof(std::vector<IDAndType>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(AmbientTriangle)==104, "Rust element width");
static_assert(sizeof(IDAndType)==24, "Rust element width");
static_assert(sizeof(std::pair<std::string, std::string>)==64, "Rust element width");

static_assert(sizeof(std::string)==32, "Rust element width");

static_assert(sizeof(TextMetrics) == 28 && std::is_trivially_copyable<TextMetrics>::value, "Rust value assignment");
