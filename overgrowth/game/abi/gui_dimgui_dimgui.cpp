// ABI storage, native library calls and class dispatch for GUI/dimgui/dimgui.
// Game logic lives in ../src/gui/dimgui/dimgui.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: dimgui.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#include "dimgui.h"

#include <Internal/spawneritem.h>
#include <Internal/timer.h>
#include <Internal/config.h>
#include <Internal/dialogues.h>
#include <Internal/profiler.h>
#include <Internal/stopwatch.h>

#include <Objects/object.h>
#include <Objects/itemobject.h>
#include <Objects/prefab.h>
#include <Objects/envobject.h>
#include <Objects/movementobject.h>
#include <Objects/cameraobject.h>
#include <Objects/decalobject.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/placeholderobject.h>
#include <Objects/terrainobject.h>
#include <Objects/hotspot.h>

#include <Math/enginemath.h>
#include <Math/vec3.h>
#include <Math/vec3math.h>
#include <Math/vec4.h>
#include <Math/vec4math.h>

#include <Editors/map_editor.h>
#include <Editors/sky_editor.h>

#include <Utility/imgui_macros.h>

#include <Graphics/sky.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/model.h>
#include <Graphics/models.h>
#include <Graphics/simplify.hpp>
#include <Graphics/halfedge.h>

#include <GUI/gui.h>
#include <GUI/dimgui/dimgui_graph.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>
#include <GUI/dimgui/settings_screen.h>
#include <GUI/dimgui/modmenu.h>

#include <Steam/steamworks.h>
#include <Version/version.h>
#include <Scripting/angelscript/asdebugger.h>
#include <Online/online.h>
#include <Main/engine.h>
#include <UserInput/keyTranslator.h>
#include <Game/level.h>
#include <Asset/Asset/levelinfo.h>
#include <UserInput/keycommands.h>

// disable Windows.h defining min and max as macros. Windows.h is pulled in by imgui.cpp
#define NOMINMAX
// #define IMGUI_DISABLE_OBSOLETE_FUNCTIONS
#include <imgui_internal.h>
#include <imgui.h>
#include <imgui_color_picker.h>
#include <implot.h>

#include <SDL.h>

#include <array>
#include <climits>

#define IMGUI_RED ImVec4(0.9f, 0.1f, 0.1f, 1.0f)
#define IMGUI_ORANGE ImVec4(0.7f, 0.4f, 0.1f, 1.0f)
#define IMGUI_GREEN ImVec4(0.1f, 0.9f, 0.1f, 1.0f)
#define IMGUI_WHITE ImVec4(1.0f, 1.0f, 1.0f, 1.0f)

extern char imgui_ini_path[kPathSize];

typedef std::vector<SpawnerItem> SpawnerTab;
typedef std::map<std::string, SpawnerTab> SpawnerTabMap;
extern SpawnerTabMap spawner_tabs;

extern ImGuiTextFilter scenegraph_filter;
extern ImGuiTextFilter spawner_global_filter;
typedef std::map<std::string, ImGuiTextFilter> SpawnerTabFilterMap;
extern SpawnerTabFilterMap spawner_tab_filters;

static_assert(sizeof(AssetType)==4, "Check asset_detail_list_type storage");
static_assert(sizeof(std::string)==32, "Rust element width");
static_assert(sizeof(uint32_t)==4, "Rust element width");
static_assert(sizeof(uint16_t)==2, "Rust element width");
static_assert(sizeof(std::vector<bool>)==40, "Load warning bits");

extern bool show_test_window;
extern bool show_scenegraph;
extern bool select_scenegraph_search;
extern bool select_scenegraph_level_params;
extern bool search_children_scenegraph;
extern bool show_flat_scenegraph;
extern bool show_named_only_scenegraph;
extern bool show_selected;
extern bool select_object_script_params;
extern bool show_paintbrush;
extern bool show_color_picker;
extern bool show_mod_menu;
extern bool show_mod_menu_previous;
extern bool show_performance;
extern bool show_mp_debug;
extern bool show_mp_settings;
extern bool show_log;
extern bool show_warnings;
extern bool show_state;
extern bool show_events;
extern bool show_save;
extern bool show_sound;
extern bool show_mp_info;
extern bool show_input_debug;
extern bool show_chat;

extern bool show_build_watermark;
extern bool show_pose;
extern bool show_script;
extern bool show_select_script;

extern std::string preview_script_name;

extern float imgui_scale;


// ImGUIGraph<256> host_walltime_offset_shift;
// ImGUIGraph<128> interpolation_step;
// ImGUIGraph<128> rigged_interpolation_time;
// ImGUIGraph<1000> interpolation_speed;
// ImGUIGraph<1000> playerVelocity;
// ImGUIGraph<1000> delta_time;
// ImGUIGraph<256> pendingBonesHistory;
// ImGUIGraph<256> pendingPosHistory;
// ImGUIGraph<256> frametimeHistory;
// ImGUIGraph<256> deltabetweenframes;
// ImGUIGraph<256> root_bone_x;
// ImGUIGraph<256> root_bone_y;
// ImGUIGraph<256> root_bone_z;
// ImGUIGraph<256> last_frame_delta;

extern std::string script_dir_path;

extern bool asdebugger_enabled;
extern bool asprofiler_enabled;
extern bool g_make_invisible_visible;
extern bool g_level_shadows;
extern bool g_simple_shadows;
extern bool show_asdebugger_contexts;
extern bool show_asprofiler;
extern bool break_on_script_change;

extern bool show_load_item_search;

extern Timer game_timer;
extern float GraphTime;


extern bool g_debug_runtime_disable_blood_surface_pre_draw;
extern bool g_debug_runtime_disable_debug_draw;
extern bool g_debug_runtime_disable_debug_ribbon_draw;
extern bool g_debug_runtime_disable_decal_object_draw;
extern bool g_debug_runtime_disable_decal_object_pre_draw_frame;
extern bool g_debug_runtime_disable_detail_object_surface_draw;
extern bool g_debug_runtime_disable_detail_object_surface_pre_draw;
extern bool g_debug_runtime_disable_dynamic_light_object_draw;
extern bool g_debug_runtime_disable_env_object_draw;
extern bool g_debug_runtime_disable_env_object_draw_depth_map;
extern bool g_debug_runtime_disable_env_object_draw_detail_object_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances_transparent;
extern bool g_debug_runtime_disable_env_object_pre_draw_camera;
extern bool g_debug_runtime_disable_flares_draw;
extern bool g_debug_runtime_disable_gpu_particle_field_draw;
extern bool g_debug_runtime_disable_group_pre_draw_camera;
extern bool g_debug_runtime_disable_group_pre_draw_frame;
extern bool g_debug_runtime_disable_hotspot_draw;
extern bool g_debug_runtime_disable_hotspot_pre_draw_frame;
extern bool g_debug_runtime_disable_item_object_draw;
extern bool g_debug_runtime_disable_item_object_draw_depth_map;
extern bool g_debug_runtime_disable_item_object_pre_draw_frame;
extern bool g_debug_runtime_disable_morph_target_pre_draw_camera;
extern bool g_debug_runtime_disable_movement_object_draw;
extern bool g_debug_runtime_disable_movement_object_draw_depth_map;
extern bool g_debug_runtime_disable_movement_object_pre_draw_camera;
extern bool g_debug_runtime_disable_movement_object_pre_draw_frame;
extern bool g_debug_runtime_disable_navmesh_connection_object_draw;
extern bool g_debug_runtime_disable_navmesh_hint_object_draw;
extern bool g_debug_runtime_disable_particle_draw;
extern bool g_debug_runtime_disable_particle_system_draw;
extern bool g_debug_runtime_disable_pathpoint_object_draw;
extern bool g_debug_runtime_disable_placeholder_object_draw;
extern bool g_debug_runtime_disable_reflection_capture_object_draw;
extern bool g_debug_runtime_disable_rigged_object_draw;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_camera;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_frame;
extern bool g_debug_runtime_disable_scene_graph_draw;
extern bool g_debug_runtime_disable_scene_graph_draw_depth_map;
extern bool g_debug_runtime_disable_scene_graph_prepare_lights_and_decals;
extern bool g_debug_runtime_disable_sky_draw;
extern bool g_debug_runtime_disable_terrain_object_draw_depth_map;
extern bool g_debug_runtime_disable_terrain_object_draw_terrain;
extern bool g_debug_runtime_disable_terrain_object_pre_draw_camera;

#ifdef _WIN32
#include <shellapi.h>
static void open_url(const char* url) {
#if ENABLE_STEAMWORKS
    if (Steamworks::Instance()->IsConnected()) {
        Steamworks::Instance()->OpenWebPage(url);
        return;
    }
#endif

    ShellExecute(GetActiveWindow(),
                 "open", url, NULL, NULL, SW_SHOWNORMAL);
}
#elif defined(PLATFORM_MACOSX)
#include <ApplicationServices/ApplicationServices.h>
static void open_url(const char* url) {
#if ENABLE_STEAMWORKS
    if (Steamworks::Instance()->IsConnected()) {
        Steamworks::Instance()->OpenWebPage(url);
        return;
    }
#endif
    CFURLRef url_ref = CFURLCreateWithBytes(NULL, (UInt8*)url, strlen(url), kCFStringEncodingASCII, NULL);
    LSOpenCFURLRef(url_ref, NULL);
    CFRelease(url_ref);
}
#else
#endif

// Return true if anything was changed

#include <Objects/itemobjectscriptreader.h>
#include <Objects/pathpointobject.h>
#include <Objects/navmeshconnectionobject.h>

void GetDisplayName(Object* obj, std::vector<char>& buffer);

static void DrawTreeScenegraphFor(SceneGraph* scenegraph, GUI* gui, Object* root);

bool DrawBrowsePath(const char* label, const char* current_path, const char* extensions, int extension_count, char* out_buffer, int out_buffer_size, const char* start_dir = NULL);

// Overgrowth Online: a build session's controls (the editor's Build session panel and the
// Multiplayer settings window). The host: building on or off, time, restart, the AI's paths, who
// builds, saving; a guest: what it may do and asking to save

namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_IM_VEC4_X { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC4_X offset"); } }
namespace { namespace check_IM_VEC4_Y { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC4_Y offset"); } }
namespace { namespace check_IM_VEC4_Z { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, z)==8, "Check IM_VEC4_Z offset"); } }
namespace { namespace check_IM_VEC4_W { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, w)==12, "Check IM_VEC4_W offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_SOUND_SOURCE_INFO_NAME { using lc_type=SoundSourceInfo; static_assert(__builtin_offsetof(lc_type, name)==12, "Check SOUND_SOURCE_INFO_NAME offset"); } }
namespace { namespace check_SOUND_SOURCE_INFO_POS { using lc_type=SoundSourceInfo; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SOUND_SOURCE_INFO_POS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned long, unsigned long>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_GUI_DEBUG_TEXT { using lc_type=GUI; static_assert(__builtin_offsetof(lc_type, debug_text)==0, "Check GUI_DEBUG_TEXT offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, GUI::DebugTextEntry>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_DEBUG_TEXT_ENTRY_DELETE_TIME { using lc_type=GUI::DebugTextEntry; static_assert(__builtin_offsetof(lc_type, delete_time)==32, "Check DEBUG_TEXT_ENTRY_DELETE_TIME offset"); } }
namespace { namespace check_DEBUG_TEXT_ENTRY_TEXT { using lc_type=GUI::DebugTextEntry; static_assert(__builtin_offsetof(lc_type, text)==0, "Check DEBUG_TEXT_ENTRY_TEXT offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_OBJ { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, obj)==8, "Check ITEM_OBJECT_SCRIPT_READER_OBJ offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_PREFAB_PREFAB_LOCKED { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_locked)==674, "Check PREFAB_PREFAB_LOCKED offset"); } }
namespace { namespace check_PREFAB_PREFAB_PATH { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_path)==676, "Check PREFAB_PREFAB_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_PATH_POINTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, path_points_)==13504, "Check SCENE_GRAPH_PATH_POINTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, connected_pathpoint_id)==1088, "Check MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ITEM_CONNECTIONS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, item_connections)==1176, "Check MOVEMENT_OBJECT_ITEM_CONNECTIONS offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_PATH_POINT_OBJECT_CONNECTION_IDS { using lc_type=PathPointObject; static_assert(__builtin_offsetof(lc_type, connection_ids)==648, "Check PATH_POINT_OBJECT_CONNECTION_IDS offset"); } }
namespace { namespace check_NAVMESH_CONNECTION_OBJECT_CONNECTIONS { using lc_type=NavmeshConnectionObject; static_assert(__builtin_offsetof(lc_type, connections)==648, "Check NAVMESH_CONNECTION_OBJECT_CONNECTIONS offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_NAVMESH_CONNECTIONS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, navmesh_connections_)==13480, "Check SCENE_GRAPH_NAVMESH_CONNECTIONS offset"); } }
namespace { namespace check_OBJECT_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_to)==320, "Check OBJECT_CONNECTED_TO offset"); } }
namespace { namespace check_ENV_OBJECT_NO_NAVMESH { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, no_navmesh)==800, "Check ENV_OBJECT_NO_NAVMESH offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, object_npc_script_path)==1232, "Check MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, object_pc_script_path)==1264, "Check MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH offset"); } }
namespace { namespace check_OBJECT_SELECTABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selectable_)==44, "Check OBJECT_SELECTABLE offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_SPAWNER_ITEM_DISPLAY_NAME { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, display_name)==32, "Check SPAWNER_ITEM_DISPLAY_NAME offset"); } }
namespace { namespace check_SPAWNER_ITEM_THUMBNAIL_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, thumbnail_path)==96, "Check SPAWNER_ITEM_THUMBNAIL_PATH offset"); } }
namespace { namespace check_ENGINE_CURRENT_SPAWNER_THUMBNAIL { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_spawner_thumbnail)==96, "Check ENGINE_CURRENT_SPAWNER_THUMBNAIL offset"); } }
namespace { namespace check_ENGINE_SPAWNER_THUMBNAIL { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, spawner_thumbnail)==128, "Check ENGINE_SPAWNER_THUMBNAIL offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_SPAWNER_ITEM_PATH { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, path)==64, "Check SPAWNER_ITEM_PATH offset"); } }
namespace { namespace check_MAP_EDITOR_ACTIVE_TOOL { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, active_tool_)==172, "Check MAP_EDITOR_ACTIVE_TOOL offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
namespace { namespace check_LEVEL_PATH { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, path)==355, "Check LEVEL_PATH offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_CHILD_DIRECT_PTR { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, direct_ptr)==0, "Check CHILD_DIRECT_PTR offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_VERT_SORTABLE_ID { using lc_type=VertSortable; static_assert(__builtin_offsetof(lc_type, id)==12, "Check VERT_SORTABLE_ID offset"); } }
namespace { namespace check_VERT_SORTABLE_VERT { using lc_type=VertSortable; static_assert(__builtin_offsetof(lc_type, vert)==0, "Check VERT_SORTABLE_VERT offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERTICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check SIMPLIFY_MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_EDGE_SORTABLE_ID { using lc_type=EdgeSortable; static_assert(__builtin_offsetof(lc_type, id)==8, "Check EDGE_SORTABLE_ID offset"); } }
namespace { namespace check_EDGE_SORTABLE_VERTS { using lc_type=EdgeSortable; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check EDGE_SORTABLE_VERTS offset"); } }
namespace { namespace check_HALF_EDGE_VERT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, vert)==0, "Check HALF_EDGE_VERT offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_USER_DATA { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, UserData)==8, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_USER_DATA offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, SelectionStart)==48, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, SelectionEnd)==52, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END offset"); } }
namespace { namespace check_MOD_INSTANCE_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, items)==9016, "Check MOD_INSTANCE_ITEMS offset"); } }
namespace { namespace check_ITEM_CATEGORY { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, category)==129, "Check ITEM_CATEGORY offset"); } }
namespace { namespace check_SPAWNER_ITEM_MOD_SOURCE_TITLE { using lc_type=SpawnerItem; static_assert(__builtin_offsetof(lc_type, mod_source_title)==0, "Check SPAWNER_ITEM_MOD_SOURCE_TITLE offset"); } }
namespace { namespace check_MOD_INSTANCE_NAME { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, name)==361, "Check MOD_INSTANCE_NAME offset"); } }
namespace { namespace check_ITEM_TITLE { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, title)==0, "Check ITEM_TITLE offset"); } }
namespace { namespace check_ITEM_PATH { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, path)==258, "Check ITEM_PATH offset"); } }
namespace { namespace check_ITEM_THUMBNAIL { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, thumbnail)==515, "Check ITEM_THUMBNAIL offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_IM_GUI_IO_INI_FILENAME { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, IniFilename)==24, "Check IM_GUI_IO_INI_FILENAME offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_OBJECT_EDITOR_VISIBLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_visible)==88, "Check OBJECT_EDITOR_VISIBLE offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_GRAPHICS_POST_EFFECTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_effects)==196, "Check GRAPHICS_POST_EFFECTS offset"); } }
namespace { namespace check_POST_EFFECTS_TEMP_SCREEN_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, temp_screen_tex)==0, "Check POST_EFFECTS_TEMP_SCREEN_TEX offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_ENGINE_ACTIVE_SCREEN_START { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, active_screen_start)==4584, "Check ENGINE_ACTIVE_SCREEN_START offset"); } }
namespace { namespace check_ENGINE_ACTIVE_SCREEN_END { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, active_screen_end)==4592, "Check ENGINE_ACTIVE_SCREEN_END offset"); } }
namespace { namespace check_IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE { using lc_type=ImGuiSizeCallbackData; static_assert(__builtin_offsetof(lc_type, CurrentSize)==16, "Check IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE offset"); } }
namespace { namespace check_IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE { using lc_type=ImGuiSizeCallbackData; static_assert(__builtin_offsetof(lc_type, DesiredSize)==24, "Check IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_ONLINE_EVERYONE_BUILDS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, everyone_builds)==5530, "Check ONLINE_EVERYONE_BUILDS offset"); } }
namespace { namespace check_ONLINE_BUILDERS_MAY_SAVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, builders_may_save)==5529, "Check ONLINE_BUILDERS_MAY_SAVE offset"); } }
namespace { namespace check_ONLINE_EDIT_CHAT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_chat)==5528, "Check ONLINE_EDIT_CHAT offset"); } }
namespace { namespace check_IM_GUI_IO_FONT_GLOBAL_SCALE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, FontGlobalScale)==176, "Check IM_GUI_IO_FONT_GLOBAL_SCALE offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_DRAW_CURSOR { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseDrawCursor)==200, "Check IM_GUI_IO_MOUSE_DRAW_CURSOR offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_is_showing)==83, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_is_finished)==85, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_last_result)==86, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT offset"); } }
namespace { namespace check_KEYBOARD_KEYS { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keys)==8, "Check KEYBOARD_KEYS offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const SDL_Scancode, KeyStatus>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_KEY_STATUS_DOWN { using lc_type=KeyStatus; static_assert(__builtin_offsetof(lc_type, down)==0, "Check KEY_STATUS_DOWN offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const SDL_Scancode, KeyStatus>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_INPUT_IGNORE_MOUSE_FRAME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, ignore_mouse_frame)==16, "Check INPUT_IGNORE_MOUSE_FRAME offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SKY_DOME_TEXTURE_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, dome_texture_name)==2912, "Check SKY_DOME_TEXTURE_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_IM_GUI_STYLE_ALPHA { using lc_type=ImGuiStyle; static_assert(__builtin_offsetof(lc_type, Alpha)==0, "Check IM_GUI_STYLE_ALPHA offset"); } }
namespace { namespace check_IM_GUI_TEXT_FILTER_INPUT_BUF { using lc_type=ImGuiTextFilter; static_assert(__builtin_offsetof(lc_type, InputBuf)==0, "Check IM_GUI_TEXT_FILTER_INPUT_BUF offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, std::vector<SpawnerItem>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, std::vector<SpawnerItem>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_LEVEL_NAV_MESH_PARAMETERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==52, "Check LEVEL_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_GENERATE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, generate)==0, "Check NAV_MESH_PARAMETERS_GENERATE offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_CELL_SIZE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_cellSize)==4, "Check NAV_MESH_PARAMETERS_M_CELL_SIZE offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_CELL_HEIGHT { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_cellHeight)==8, "Check NAV_MESH_PARAMETERS_M_CELL_HEIGHT offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_HEIGHT { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentHeight)==12, "Check NAV_MESH_PARAMETERS_M_AGENT_HEIGHT offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_RADIUS { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentRadius)==16, "Check NAV_MESH_PARAMETERS_M_AGENT_RADIUS offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentMaxClimb)==20, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, m_agentMaxSlope)==24, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE offset"); } }
namespace { namespace check_LEVEL_AS_CONTEXTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, as_contexts_)==24, "Check LEVEL_AS_CONTEXTS offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CONTEXT_NAME { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, context_name)==4192, "Check HOOKED_AS_CONTEXT_CONTEXT_NAME offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CTX { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, ctx)==4224, "Check HOOKED_AS_CONTEXT_CTX offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_AS_FUNCS { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, as_funcs)==0, "Check HOOKED_AS_CONTEXT_AS_FUNCS offset"); } }
namespace { namespace check_IM_GUI_IO_KEY_CTRL { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeyCtrl)==320, "Check IM_GUI_IO_KEY_CTRL offset"); } }
namespace { namespace check_LEVEL_LOADING_SCREEN { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, loading_screen_)==80, "Check LEVEL_LOADING_SCREEN offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_MAP_EDITOR_SKY_EDITOR { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, sky_editor_)==176, "Check MAP_EDITOR_SKY_EDITOR offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_COLOR_ANGLE { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_color_angle)==68, "Check SKY_EDITOR_M_SUN_COLOR_ANGLE offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_ANGULAR_RAD { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_angular_rad)==60, "Check SKY_EDITOR_M_SUN_ANGULAR_RAD offset"); } }
namespace { namespace check_SKY_SKY_ROTATION { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_rotation)==2976, "Check SKY_SKY_ROTATION offset"); } }
namespace { namespace check_GRAPHICS_HDR_WHITE_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_white_point)==988, "Check GRAPHICS_HDR_WHITE_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLACK_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_black_point)==992, "Check GRAPHICS_HDR_BLACK_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLOOM_MULT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_bloom_mult)==996, "Check GRAPHICS_HDR_BLOOM_MULT offset"); } }
namespace { namespace check_SCENE_GRAPH_FOG_AMOUNT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, fog_amount)==700, "Check SCENE_GRAPH_FOG_AMOUNT offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_SCENE_GRAPH_COLLIDE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, collide_objects_)==13144, "Check SCENE_GRAPH_COLLIDE_OBJECTS offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_custom)==1016, "Check ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_buffer_dirty)==1068, "Check ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_COLLISION_OBJECT { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionObject)==16, "Check RAY_RESULT_CALLBACK_M_COLLISION_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_object)==64, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_COLLISION_HIT_WHAT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_what)==8, "Check COLLISION_HIT_WHAT offset"); } }
namespace { namespace check_COLLISION_HIT_WHERE { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_where)==32, "Check COLLISION_HIT_WHERE offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_pos)==52, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_tri)==48, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI offset"); } }
namespace { namespace check_COLLISION_HIT_HOW { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_how)==16, "Check COLLISION_HIT_HOW offset"); } }
namespace { namespace check_HALF_EDGE_ID { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, id)==48, "Check HALF_EDGE_ID offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_OLD_VERT_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, old_vert_id)==96, "Check SIMPLIFY_MODEL_OLD_VERT_ID offset"); } }
namespace { namespace check_HALF_EDGE_NEXT { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, next)==32, "Check HALF_EDGE_NEXT offset"); } }
namespace { namespace check_HALF_EDGE_TWIN { using lc_type=HalfEdge; static_assert(__builtin_offsetof(lc_type, twin)==24, "Check HALF_EDGE_TWIN offset"); } }
namespace { namespace check_ENV_OBJECT_LEDGE_LINES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ledge_lines)==1040, "Check ENV_OBJECT_LEDGE_LINES offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_LEVEL_SHOWING_RESULTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, showing_results)==48, "Check LEVEL_SHOWING_RESULTS offset"); } }
namespace { namespace check_CHAT_MESSAGE_MESSAGE { using lc_type=ChatMessage; static_assert(__builtin_offsetof(lc_type, message)==8, "Check CHAT_MESSAGE_MESSAGE offset"); } }
namespace { namespace check_IM_GUI_IO_DELTA_TIME { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DeltaTime)==16, "Check IM_GUI_IO_DELTA_TIME offset"); } }
namespace { namespace check_ONLINE_COMPRESSION_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, compression_level)==0, "Check ONLINE_COMPRESSION_LEVEL offset"); } }
namespace { namespace check_PEER_CURRENT_PING_DELTA { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, current_ping_delta)==68, "Check PEER_CURRENT_PING_DELTA offset"); } }
namespace { namespace check_CONNECTION_STATUS_MS_PING { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, ms_ping)==0, "Check CONNECTION_STATUS_MS_PING offset"); } }
namespace { namespace check_CONNECTION_STATUS_IN_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, in_bytes_per_sec)==24, "Check CONNECTION_STATUS_IN_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_OUT_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, out_bytes_per_sec)==16, "Check CONNECTION_STATUS_OUT_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, connection_quality_remote)==8, "Check CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_PING { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, ping)==60, "Check PLAYER_STATE_PING offset"); } }
namespace { namespace check_PLAYER_STATE_CONTROLLER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, controller_id)==64, "Check PLAYER_STATE_CONTROLLER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_BUFFER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_buffer)==1592, "Check MOVEMENT_OBJECT_NET_BUFFER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_RIGGED_OBJECT_UPDATE_CAMERA_POS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, update_camera_pos)==2292, "Check RIGGED_OBJECT_UPDATE_CAMERA_POS offset"); } }
namespace { namespace check_ENGINE_STATE_PATH { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, path)==40, "Check ENGINE_STATE_PATH offset"); } }
namespace { namespace check_ENGINE_STATE_ID { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, id)==8, "Check ENGINE_STATE_ID offset"); } }
namespace { namespace check_ENGINE_STATE_HISTORY { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, state_history)==6656, "Check ENGINE_STATE_HISTORY offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_SAVED_LEVEL_CAMPAIGN_ID { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, campaign_id_)==0, "Check SAVED_LEVEL_CAMPAIGN_ID offset"); } }
namespace { namespace check_SAVED_LEVEL_SAVE_CATEGORY { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, save_category_)==32, "Check SAVED_LEVEL_SAVE_CATEGORY offset"); } }
namespace { namespace check_SAVED_LEVEL_SAVE_NAME { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, save_name_)==64, "Check SAVED_LEVEL_SAVE_NAME offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const std::string, std::vector<std::string>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, std::vector<std::string>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_IM_GUI_STYLE_COLORS { using lc_type=ImGuiStyle; static_assert(__builtin_offsetof(lc_type, Colors)==200, "Check IM_GUI_STYLE_COLORS offset"); } }
namespace { namespace check_SCENE_GRAPH_SANITY_LIST { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sanity_list)==32544, "Check SCENE_GRAPH_SANITY_LIST offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_AS_CONTEXT_CURRENT_SCRIPT { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, current_script)==12064, "Check AS_CONTEXT_CURRENT_SCRIPT offset"); } }
namespace { namespace check_SCRIPT_FILE_FILE_PATH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, file_path)==72, "Check SCRIPT_FILE_FILE_PATH offset"); } }
namespace { namespace check_SCRIPT_FILE_UNEXPANDED_CONTENTS { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, unexpanded_contents)==8, "Check SCRIPT_FILE_UNEXPANDED_CONTENTS offset"); } }
namespace { namespace check_AS_CONTEXT_DBG { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, dbg)==48, "Check AS_CONTEXT_DBG offset"); } }
namespace { namespace check_AS_CONTEXT_PROFILER { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, profiler)==4392, "Check AS_CONTEXT_PROFILER offset"); } }
namespace { namespace check_AS_PROFILER_ENABLED { using lc_type=ASProfiler; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check AS_PROFILER_ENABLED offset"); } }
namespace { namespace check_OBJECT_NAME { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, name)==8, "Check OBJECT_NAME offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ACTOR_FILE_REF { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, actor_file_ref)==1352, "Check MOVEMENT_OBJECT_ACTOR_FILE_REF offset"); } }
namespace { namespace check_ACTOR_FILE_CHARACTER { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, character)==88, "Check ACTOR_FILE_CHARACTER offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_SDL_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, sdl_joystick)==0, "Check JOYSTICK_STRUCT_SDL_JOYSTICK offset"); } }
namespace { namespace check_PAIR_FIRST_8 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_8 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_PAIR_FIRST_9 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_9 offset"); } }
namespace { namespace check_MOD_INSTANCE_POSES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, poses)==9088, "Check MOD_INSTANCE_POSES offset"); } }
namespace { namespace check_POSE_NAME { using lc_type=ModInstance::Pose; static_assert(__builtin_offsetof(lc_type, name)==0, "Check POSE_NAME offset"); } }
namespace { namespace check_POSE_PATH { using lc_type=ModInstance::Pose; static_assert(__builtin_offsetof(lc_type, path)==66, "Check POSE_PATH offset"); } }
namespace { namespace check_PATHS_NUM_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, num_paths)==525312, "Check PATHS_NUM_PATHS offset"); } }
namespace { namespace check_PATHS_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, paths)==0, "Check PATHS_PATHS offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_CAPTURE_MOUSE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantCaptureMouse)==916, "Check IM_GUI_IO_WANT_CAPTURE_MOUSE offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_CAPTURE_KEYBOARD { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantCaptureKeyboard)==917, "Check IM_GUI_IO_WANT_CAPTURE_KEYBOARD offset"); } }
static_assert(sizeof(show_chat) == 1, "Global layout of show_chat");
static_assert(sizeof(preview_script_name) == 32, "Global layout of preview_script_name");
static_assert(sizeof(show_script) == 1, "Global layout of show_script");
static_assert(sizeof(show_named_only_scenegraph) == 1, "Global layout of show_named_only_scenegraph");
static_assert(sizeof(scenegraph_filter) == 280, "Global layout of scenegraph_filter");
static_assert(sizeof(search_children_scenegraph) == 1, "Global layout of search_children_scenegraph");
static_assert(sizeof(spawner_tabs) == 48, "Global layout of spawner_tabs");
static_assert(sizeof(spawner_tab_filters) == 48, "Global layout of spawner_tab_filters");
static_assert(sizeof(imgui_ini_path) == 2048, "Global layout of imgui_ini_path");
static_assert(sizeof(imgui_scale) == 4, "Global layout of imgui_scale");
static_assert(sizeof(select_scenegraph_level_params) == 1, "Global layout of select_scenegraph_level_params");
static_assert(sizeof(g_draw_collision) == 1, "Global layout of g_draw_collision");
static_assert(sizeof(g_make_invisible_visible) == 1, "Global layout of g_make_invisible_visible");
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
static_assert(sizeof(spawner_global_filter) == 280, "Global layout of spawner_global_filter");
static_assert(sizeof(show_paintbrush) == 1, "Global layout of show_paintbrush");
static_assert(sizeof(show_mod_menu) == 1, "Global layout of show_mod_menu");
static_assert(sizeof(show_mp_debug) == 1, "Global layout of show_mp_debug");
static_assert(sizeof(show_mp_settings) == 1, "Global layout of show_mp_settings");
static_assert(sizeof(show_performance) == 1, "Global layout of show_performance");
static_assert(sizeof(show_log) == 1, "Global layout of show_log");
static_assert(sizeof(show_warnings) == 1, "Global layout of show_warnings");
static_assert(sizeof(show_save) == 1, "Global layout of show_save");
static_assert(sizeof(show_state) == 1, "Global layout of show_state");
static_assert(sizeof(show_sound) == 1, "Global layout of show_sound");
static_assert(sizeof(show_input_debug) == 1, "Global layout of show_input_debug");
static_assert(sizeof(show_select_script) == 1, "Global layout of show_select_script");
static_assert(sizeof(show_pose) == 1, "Global layout of show_pose");
static_assert(sizeof(show_test_window) == 1, "Global layout of show_test_window");
static_assert(sizeof(show_events) == 1, "Global layout of show_events");
static_assert(sizeof(asdebugger_enabled) == 1, "Global layout of asdebugger_enabled");
static_assert(sizeof(show_asdebugger_contexts) == 1, "Global layout of show_asdebugger_contexts");
static_assert(sizeof(asprofiler_enabled) == 1, "Global layout of asprofiler_enabled");
static_assert(sizeof(show_asprofiler) == 1, "Global layout of show_asprofiler");
static_assert(sizeof(show_load_item_search) == 1, "Global layout of show_load_item_search");
static_assert(sizeof(show_flat_scenegraph) == 1, "Global layout of show_flat_scenegraph");
static_assert(sizeof(select_object_script_params) == 1, "Global layout of select_object_script_params");
static_assert(sizeof(WOLFIRE_SIMPLIFY::SimplifyModel)==144, "Check simplify_model defaults");
static_assert(sizeof(show_mod_menu_previous) == 1, "Global layout of show_mod_menu_previous");
static_assert(sizeof(show_mp_info) == 1, "Global layout of show_mp_info");
static_assert(sizeof(show_build_watermark) == 1, "Global layout of show_build_watermark");
static_assert(sizeof(TimeInterpolator::offset_shift_coefficient_factor) == 4, "Global layout of TimeInterpolator::offset_shift_coefficient_factor");
static_assert(sizeof(TimeInterpolator::target_window_size) == 4, "Global layout of TimeInterpolator::target_window_size");
static_assert(sizeof(g_debug_runtime_disable_decal_object_draw) == 1, "Global layout of g_debug_runtime_disable_decal_object_draw");
static_assert(sizeof(g_debug_runtime_disable_decal_object_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_decal_object_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_dynamic_light_object_draw) == 1, "Global layout of g_debug_runtime_disable_dynamic_light_object_draw");
static_assert(sizeof(g_debug_runtime_disable_env_object_draw) == 1, "Global layout of g_debug_runtime_disable_env_object_draw");
static_assert(sizeof(g_debug_runtime_disable_env_object_draw_depth_map) == 1, "Global layout of g_debug_runtime_disable_env_object_draw_depth_map");
static_assert(sizeof(g_debug_runtime_disable_env_object_draw_detail_object_instances) == 1, "Global layout of g_debug_runtime_disable_env_object_draw_detail_object_instances");
static_assert(sizeof(g_debug_runtime_disable_env_object_draw_instances) == 1, "Global layout of g_debug_runtime_disable_env_object_draw_instances");
static_assert(sizeof(g_debug_runtime_disable_env_object_draw_instances_transparent) == 1, "Global layout of g_debug_runtime_disable_env_object_draw_instances_transparent");
static_assert(sizeof(g_debug_runtime_disable_env_object_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_env_object_pre_draw_camera");
static_assert(sizeof(g_debug_runtime_disable_group_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_group_pre_draw_camera");
static_assert(sizeof(g_debug_runtime_disable_group_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_group_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_hotspot_draw) == 1, "Global layout of g_debug_runtime_disable_hotspot_draw");
static_assert(sizeof(g_debug_runtime_disable_hotspot_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_hotspot_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_item_object_draw) == 1, "Global layout of g_debug_runtime_disable_item_object_draw");
static_assert(sizeof(g_debug_runtime_disable_item_object_draw_depth_map) == 1, "Global layout of g_debug_runtime_disable_item_object_draw_depth_map");
static_assert(sizeof(g_debug_runtime_disable_item_object_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_item_object_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_morph_target_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_morph_target_pre_draw_camera");
static_assert(sizeof(g_debug_runtime_disable_movement_object_draw) == 1, "Global layout of g_debug_runtime_disable_movement_object_draw");
static_assert(sizeof(g_debug_runtime_disable_movement_object_draw_depth_map) == 1, "Global layout of g_debug_runtime_disable_movement_object_draw_depth_map");
static_assert(sizeof(g_debug_runtime_disable_movement_object_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_movement_object_pre_draw_camera");
static_assert(sizeof(g_debug_runtime_disable_movement_object_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_movement_object_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_navmesh_connection_object_draw) == 1, "Global layout of g_debug_runtime_disable_navmesh_connection_object_draw");
static_assert(sizeof(g_debug_runtime_disable_navmesh_hint_object_draw) == 1, "Global layout of g_debug_runtime_disable_navmesh_hint_object_draw");
static_assert(sizeof(g_debug_runtime_disable_pathpoint_object_draw) == 1, "Global layout of g_debug_runtime_disable_pathpoint_object_draw");
static_assert(sizeof(g_debug_runtime_disable_placeholder_object_draw) == 1, "Global layout of g_debug_runtime_disable_placeholder_object_draw");
static_assert(sizeof(g_debug_runtime_disable_reflection_capture_object_draw) == 1, "Global layout of g_debug_runtime_disable_reflection_capture_object_draw");
static_assert(sizeof(g_debug_runtime_disable_rigged_object_draw) == 1, "Global layout of g_debug_runtime_disable_rigged_object_draw");
static_assert(sizeof(g_debug_runtime_disable_rigged_object_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_rigged_object_pre_draw_camera");
static_assert(sizeof(g_debug_runtime_disable_rigged_object_pre_draw_frame) == 1, "Global layout of g_debug_runtime_disable_rigged_object_pre_draw_frame");
static_assert(sizeof(g_debug_runtime_disable_scene_graph_draw) == 1, "Global layout of g_debug_runtime_disable_scene_graph_draw");
static_assert(sizeof(g_debug_runtime_disable_scene_graph_draw_depth_map) == 1, "Global layout of g_debug_runtime_disable_scene_graph_draw_depth_map");
static_assert(sizeof(g_debug_runtime_disable_scene_graph_prepare_lights_and_decals) == 1, "Global layout of g_debug_runtime_disable_scene_graph_prepare_lights_and_decals");
static_assert(sizeof(g_debug_runtime_disable_terrain_object_draw_depth_map) == 1, "Global layout of g_debug_runtime_disable_terrain_object_draw_depth_map");
static_assert(sizeof(g_debug_runtime_disable_terrain_object_draw_terrain) == 1, "Global layout of g_debug_runtime_disable_terrain_object_draw_terrain");
static_assert(sizeof(g_debug_runtime_disable_terrain_object_pre_draw_camera) == 1, "Global layout of g_debug_runtime_disable_terrain_object_pre_draw_camera");
static_assert(sizeof(vanilla_data_paths) == 525316, "Global layout of vanilla_data_paths");
static_assert(sizeof(mod_paths) == 525316, "Global layout of mod_paths");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<EdgeSortable>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<HalfEdge>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MovementObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<SoundSourceInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VertSortable>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<unsigned short>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<EdgeSortable>) == 24, "container ABI");
static_assert(sizeof(std::vector<HalfEdge>) == 24, "container ABI");
static_assert(sizeof(std::vector<MovementObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");
static_assert(sizeof(std::vector<VertSortable>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EdgeSortable)==12, "Rust element width");
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(MovementObject *) == 8, "Element size for MovementObject *");
static_assert(sizeof(VertSortable)==16, "Rust element width");
static_assert(sizeof(char) == 1, "Element size for char");
static_assert(sizeof(std::pair<std::string, int>)==40, "Rust element width");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");

#include "tree_node.h"
static_assert(sizeof(GUI::DebugTextEntry)==40,"Engine record layout");

static_assert(sizeof(ItemObjectScriptReader)==144, "Rust element width");

static_assert(sizeof(HalfEdge *)==8, "Rust element width");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, movement_object_get_display_name, MovementObject, &MovementObject::GetDisplayName, LichField::none, LichField::address, LichField::word);
LICH_SLOT(world, movement_object_get_palette, MovementObject, &MovementObject::GetPalette, LichField::address);

static_assert(sizeof(ImVec2) == 8 && std::is_trivially_copyable<ImVec2>::value, "Rust value assignment");
static_assert(sizeof(ImVec4) == 16 && std::is_trivially_copyable<ImVec4>::value, "Rust value assignment");
static_assert(sizeof(vec4) == 16 && sizeof(vec3) == 12, "Rust xyz assignment");

static_assert(__builtin_offsetof(CharSnapshot::Buffer, extrapolating_) == 437 && sizeof(((CharSnapshot::Buffer*)nullptr)->extrapolating_) == 1, "Check BUFFER_EXTRAPOLATING view");

static_assert(sizeof(fixed_string<256>) == 256, "Rust construction layout");
static_assert(sizeof(SpawnerItem)==128, "Reverse iterator stride");

static_assert(sizeof(MapEditor::color_history_)==20*16, "Palette length");

static_assert(sizeof(ImGuiTextFilter)==280 && offsetof(ImGuiTextFilter,Filters)==256);
