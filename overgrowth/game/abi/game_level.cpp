// ABI storage, native library calls and class dispatch for Game/level.
// Game logic lives in ../src/game/level.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: level.cpp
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
#include <Online/match_score.h>
#include "level.h"

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/asfuncs.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/scriptfile.h>
#include <Scripting/angelscript/ascollisions.h>

#include <Game/characterscript.h>
#include <Game/savefile.h>
#include <Game/savefile_script.h>

#include <Objects/hotspot.h>
#include <Objects/movementobject.h>
#include <Objects/placeholderobject.h>

#include <Main/scenegraph.h>
#include <Graphics/sky.h>
#include <Main/engine.h>

#include <Internal/comma_separated_list.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>
#include <Internal/levelxml.h>
#include <Internal/profiler.h>
#include <Internal/modloading.h>
#include <Internal/locale.h>

#include <Graphics/pxdebugdraw.h>
#include <GUI/IMUI/imui_script.h>
#include <Logging/logdata.h>
#include <Online/online.h>
#include <Online/friendly_progression.h>
#include <Testing/test_bridge.h>

// Values only. The Survival script keeps ownership of every Raider handle.
namespace {
struct WaveRequest { int seed,battery,wave,members,credits,options,total; };
struct WaveRaider { int kind,item,upgrades,squad; };
static_assert(sizeof(WaveRequest)==28 && sizeof(WaveRaider)==16, "Check survival.rs");
extern "C" {
void lich_plan_wave(const WaveRequest*,void*,void (*)(void*, const WaveRaider*, size_t));
}
}
extern std::string script_dir_path;




namespace {
// Per-context user data. Slot zero is reserved for ASContext itself.
constexpr asPWORD kHookFloatParameters = 1;
}

// Adapted from Source/Game/level.cpp. Copyright 2022 Wolfire Games LLC.
// Changes by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
#include <Objects/itemobject.h>

static_assert(_movement_object == 21 && _hotspot_object == 26 && _item_object == 32,
              "Update EntityType values in level.rs");
static_assert(sizeof(AngelScriptUpdate)==32, "Rust packet scratch buffer");

// Overgrowth Online: "oo_sky <dome texture>" (or "oo_sky own": the level's
// own) from the mod's weather, on this machine only, as the sky editor changes
// it; answered "oo_sky_set <dome>", so the mod knows this build swaps skies
// (the stock game ignores the message)

int GetNumParamElements(const ScriptParams& sp, const char* name);

void GetParamElement(const ScriptParams& sp, const char* name, int which, std::string& str);

// Set's the script for this level (no path)

// Return the id of an unused text element, or -1 if can't find one

// Free a text element so someone else can use it, and dispose of its resources

// Get a pointer to a given text element canvas texture

namespace {
}  // namespace

namespace {

}  // namespace

namespace { namespace check_WAVE_REQUEST_SEED { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, seed)==0, "Check WAVE_REQUEST_SEED offset"); } }
namespace { namespace check_WAVE_REQUEST_BATTERY { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, battery)==4, "Check WAVE_REQUEST_BATTERY offset"); } }
namespace { namespace check_WAVE_REQUEST_WAVE { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, wave)==8, "Check WAVE_REQUEST_WAVE offset"); } }
namespace { namespace check_WAVE_REQUEST_MEMBERS { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, members)==12, "Check WAVE_REQUEST_MEMBERS offset"); } }
namespace { namespace check_WAVE_REQUEST_CREDITS { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, credits)==16, "Check WAVE_REQUEST_CREDITS offset"); } }
namespace { namespace check_WAVE_REQUEST_OPTIONS { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, options)==20, "Check WAVE_REQUEST_OPTIONS offset"); } }
namespace { namespace check_WAVE_REQUEST_TOTAL { using lc_type=WaveRequest; static_assert(__builtin_offsetof(lc_type, total)==24, "Check WAVE_REQUEST_TOTAL offset"); } }
namespace { namespace check_WAVE_RAIDER_KIND { using lc_type=WaveRaider; static_assert(__builtin_offsetof(lc_type, kind)==0, "Check WAVE_RAIDER_KIND offset"); } }
namespace { namespace check_WAVE_RAIDER_ITEM { using lc_type=WaveRaider; static_assert(__builtin_offsetof(lc_type, item)==4, "Check WAVE_RAIDER_ITEM offset"); } }
namespace { namespace check_WAVE_RAIDER_UPGRADES { using lc_type=WaveRaider; static_assert(__builtin_offsetof(lc_type, upgrades)==8, "Check WAVE_RAIDER_UPGRADES offset"); } }
namespace { namespace check_LEVEL_META_DATA_DIRTY { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, metaDataDirty)==192, "Check LEVEL_META_DATA_DIRTY offset"); } }
namespace { namespace check_LEVEL_SHOWING_RESULTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, showing_results)==48, "Check LEVEL_SHOWING_RESULTS offset"); } }
namespace { namespace check_LEVEL_AS_CONTEXTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, as_contexts_)==24, "Check LEVEL_AS_CONTEXTS offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CTX { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, ctx)==4224, "Check HOOKED_AS_CONTEXT_CTX offset"); } }
namespace { namespace check_AS_CONTEXT_CTX { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, ctx)==32, "Check AS_CONTEXT_CTX offset"); } }
namespace { namespace check_LEVEL_OLD_COL_MAP { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, old_col_map_)==1448, "Check LEVEL_OLD_COL_MAP offset"); } }
namespace { namespace check_LEVEL_TEXT_ELEMENTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, text_elements)==400, "Check LEVEL_TEXT_ELEMENTS offset"); } }
namespace { namespace check_TEXT_ELEMENT_IN_USE { using lc_type=TextElement; static_assert(__builtin_offsetof(lc_type, in_use)==0, "Check TEXT_ELEMENT_IN_USE offset"); } }
namespace { namespace check_TEXT_ELEMENT_TEXT_CANVAS_TEXTURE { using lc_type=TextElement; static_assert(__builtin_offsetof(lc_type, text_canvas_texture)==8, "Check TEXT_ELEMENT_TEXT_CANVAS_TEXTURE offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_AS_FUNCS { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, as_funcs)==0, "Check HOOKED_AS_CONTEXT_AS_FUNCS offset"); } }
namespace { namespace check_LEVEL_SCENEGRAPH { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, scenegraph)==8, "Check LEVEL_SCENEGRAPH offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_PATH { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, path)==84, "Check HOOKED_AS_CONTEXT_PATH offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CONTEXT_NAME { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, context_name)==4192, "Check HOOKED_AS_CONTEXT_CONTEXT_NAME offset"); } }
namespace { namespace check_LEVEL_LEVEL_SPECIFIC_SCRIPT { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, level_specific_script_)==256, "Check LEVEL_LEVEL_SPECIFIC_SCRIPT offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_LEVEL_PC_SCRIPT { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, pc_script_)==288, "Check LEVEL_PC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_NPC_SCRIPT { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, npc_script_)==320, "Check LEVEL_NPC_SCRIPT offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_LEVEL_AS_COLLISIONS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, as_collisions)==1616, "Check LEVEL_AS_COLLISIONS offset"); } }
namespace { namespace check_LEVEL_HUD_IMAGES { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, hud_images)==1496, "Check LEVEL_HUD_IMAGES offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_LEVEL_CHARACTER_SCRIPT_GETTER { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, character_script_getter_)==1360, "Check LEVEL_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<void *const, std::set<void *>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<void *const, std::set<void *>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_ANGEL_SCRIPT_UPDATE_STATE { using lc_type=AngelScriptUpdate; static_assert(__builtin_offsetof(lc_type, state)==0, "Check ANGEL_SCRIPT_UPDATE_STATE offset"); } }
namespace { namespace check_ANGEL_SCRIPT_UPDATE_DATA { using lc_type=AngelScriptUpdate; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ANGEL_SCRIPT_UPDATE_DATA offset"); } }
namespace { namespace check_ONLINE_HOTSPOT_EVENT_DEPTH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hotspot_event_depth)==2152, "Check ONLINE_HOTSPOT_EVENT_DEPTH offset"); } }
namespace { namespace check_AS_ARG_TYPE { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ARG_TYPE offset"); } }
namespace { namespace check_AS_ARG_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AS_ARG_DATA offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_LEVEL_OWN_SKY_DOME { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, own_sky_dome_)==112, "Check LEVEL_OWN_SKY_DOME offset"); } }
namespace { namespace check_SKY_DOME_TEXTURE_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, dome_texture_name)==2912, "Check SKY_DOME_TEXTURE_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, delivering_network_level_message)==5793, "Check ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE offset"); } }
namespace { namespace check_LEVEL_LEVEL_EVENT_RECEIVERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, level_event_receivers)==376, "Check LEVEL_LEVEL_EVENT_RECEIVERS offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_LEVEL_SP { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, sp_)==200, "Check LEVEL_SP offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_FLOAT_PARAM_ADAPTERS { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, float_param_adapters)==4232, "Check HOOKED_AS_CONTEXT_FLOAT_PARAM_ADAPTERS offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const std::string, ASContext *>>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, ASContext *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_)==128, "Check LEVEL_INFO_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_PC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, pc_script_)==160, "Check LEVEL_INFO_PC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_NPC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, npc_script_)==192, "Check LEVEL_INFO_NPC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_LEVEL_SCRIPT_PATHS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, level_script_paths)==1520, "Check LEVEL_LEVEL_SCRIPT_PATHS offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT_PATHS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_paths_)==728, "Check LEVEL_INFO_SCRIPT_PATHS offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_LEVEL_RECENTLY_CREATED_ITEMS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, recently_created_items_)==352, "Check LEVEL_RECENTLY_CREATED_ITEMS offset"); } }
namespace { namespace check_LEVEL_INFO_RECENTLY_CREATED_ITEMS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, recently_created_items_)==752, "Check LEVEL_INFO_RECENTLY_CREATED_ITEMS offset"); } }
namespace { namespace check_LEVEL_NAV_MESH_PARAMETERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==52, "Check LEVEL_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_LEVEL_INFO_NAV_MESH_PARAMETERS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==312, "Check LEVEL_INFO_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_LEVEL_LOADING_SCREEN { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, loading_screen_)==80, "Check LEVEL_LOADING_SCREEN offset"); } }
namespace { namespace check_LEVEL_INFO_LOADING_SCREEN { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, loading_screen_)==344, "Check LEVEL_INFO_LOADING_SCREEN offset"); } }
namespace { namespace check_LEVEL_CHECKING_SCRIPT_FOCUS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, checking_script_focus_)==16, "Check LEVEL_CHECKING_SCRIPT_FOCUS offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_SAVED_CHUNK_OBJ_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, obj_id)==12, "Check SAVED_CHUNK_OBJ_ID offset"); } }
namespace { namespace check_SAVED_CHUNK_TYPE { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, type)==8, "Check SAVED_CHUNK_TYPE offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_UNSAVED_CHANGES { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, unsaved_changes)==680, "Check PLACEHOLDER_OBJECT_UNSAVED_CHANGES offset"); } }
static_assert(sizeof(ASCollisions)==64 && alignof(ASCollisions)<=alignof(long double), "Check ASCollisions allocation");
static_assert(sizeof(ASContext)==16232 && alignof(ASContext)<=alignof(long double), "Check ASContext allocation");
static_assert(
    sizeof(AngelScriptUpdate)==32 &&
    __builtin_offsetof(AngelScriptUpdate,data)==8 &&
    std::is_trivially_destructible<decltype(AngelScriptUpdate::data)::value_type>::value &&
    sizeof(decltype(AngelScriptUpdate::data))==24 &&
    alignof(decltype(AngelScriptUpdate::data)::value_type)<=alignof(long double), "Check AngelScriptUpdate destruction");
static_assert(sizeof(Level::DEFAULT_PLAYER_SCRIPT) == 8, "Global layout of Level::DEFAULT_PLAYER_SCRIPT");
static_assert(sizeof(Level::DEFAULT_ENEMY_SCRIPT) == 8, "Global layout of Level::DEFAULT_ENEMY_SCRIPT");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<std::pair<Hotspot *, MovementObject *>>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Level::HookedASContext)==4280, "Rust element width");
static_assert(sizeof(std::pair<Hotspot *, MovementObject *>)==16, "Rust element width");
using LcPair0 = std::pair<Hotspot *, MovementObject *>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==8, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::set<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<int, std::set<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::set<int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, ASContext *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, ASContext *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, ASContext *>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<void *>>::Node)==40 && sizeof(lc::TreeLayout<std::set<void *>>::Value)==8, "Rust Tree node");
static_assert(sizeof(std::unique_ptr<ASCollisions>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(NavMeshParameters) == 28 && std::is_trivially_copyable<NavMeshParameters>::value, "Rust value assignment");

static_assert(__builtin_offsetof(Hotspot, m_script_file) == 800, "Check HOTSPOT_M_SCRIPT_FILE view");

static_assert(sizeof(LoadingScreen)==32, "Assignment for LoadingScreen");
