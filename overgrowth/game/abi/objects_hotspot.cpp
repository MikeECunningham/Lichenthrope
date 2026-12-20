// ABI storage, native library calls and class dispatch for Objects/hotspot.
// Game logic lives in ../src/objects/hotspot.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: hotspot.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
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
#include <Online/online.h>
#include "hotspot.h"

#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/filesystem.h>
#include <Internal/memwrite.h>
#include <Internal/common.h>
#include <Internal/profiler.h>

#include <Scripting/angelscript/asfuncs.h>
#include <Scripting/angelscript/add_on/scripthandle/scripthandle.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Game/level.h>
#include <Game/savefile_script.h>

#include <Main/scenegraph.h>
#include <Objects/hotspot.h>
#include <Physics/bulletworld.h>
#include <Game/EntityDescription.h>
#include <Editors/map_editor.h>
#include <Logging/logdata.h>
#include <Asset/Asset/hotspotfile.h>

#include <imgui.h>

extern std::string script_dir_path;
extern std::string preview_script_name;
extern bool show_script;

extern bool g_debug_runtime_disable_hotspot_draw;
extern bool g_debug_runtime_disable_hotspot_pre_draw_frame;



// Just handle everything in hotspots

void CFireRibbonPreDraw(asIScriptObject* obj, float curr_game_time);

namespace { namespace check_HOTSPOT_ABSTRACT_COLLISION { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, abstract_collision)==656, "Check HOTSPOT_ABSTRACT_COLLISION offset"); } }
namespace { namespace check_HOTSPOT_AS_CONTEXT { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, as_context)==784, "Check HOTSPOT_AS_CONTEXT offset"); } }
namespace { namespace check_HOTSPOT_COLLISION_OBJECT { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, collision_object)==792, "Check HOTSPOT_COLLISION_OBJECT offset"); } }
namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_BULLET_WORLD_DYNAMICS_WORLD { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, dynamics_world_)==128, "Check BULLET_WORLD_DYNAMICS_WORLD offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_HOTSPOT_AS_FUNCS { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, as_funcs)==660, "Check HOTSPOT_AS_FUNCS offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_HOTSPOT_M_SCRIPT_FILE { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, m_script_file)==800, "Check HOTSPOT_M_SCRIPT_FILE offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_GUI { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check MAP_EDITOR_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_HOTSPOT_HUD_IMAGES { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, hud_images)==760, "Check HOTSPOT_HUD_IMAGES offset"); } }
namespace { namespace check_HOTSPOT_AS_COLLISIONS { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, as_collisions)==648, "Check HOTSPOT_AS_COLLISIONS offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_HOTSPOT_MESSAGE_QUEUE { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, message_queue)==848, "Check HOTSPOT_MESSAGE_QUEUE offset"); } }
namespace { namespace check_ONLINE_HOTSPOT_EVENT_DEPTH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hotspot_event_depth)==2152, "Check ONLINE_HOTSPOT_EVENT_DEPTH offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_HOTSPOT_BILLBOARD_TEXTURE_REF { using lc_type=Hotspot; static_assert(__builtin_offsetof(lc_type, billboard_texture_ref_)==832, "Check HOTSPOT_BILLBOARD_TEXTURE_REF offset"); } }
namespace { namespace check_OBJECT_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_to)==320, "Check OBJECT_CONNECTED_TO offset"); } }
namespace { namespace check_OBJECT_CONNECTED_FROM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_from)==296, "Check OBJECT_CONNECTED_FROM offset"); } }
namespace { namespace check_AS_ARG_TYPE { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ARG_TYPE offset"); } }
namespace { namespace check_AS_ARG_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AS_ARG_DATA offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_HOTSPOT_FILE_BILLBOARD_COLOR_MAP { using lc_type=HotspotFile; static_assert(__builtin_offsetof(lc_type, billboard_color_map)==56, "Check HOTSPOT_FILE_BILLBOARD_COLOR_MAP offset"); } }
namespace { namespace check_HOTSPOT_FILE_SCRIPT { using lc_type=HotspotFile; static_assert(__builtin_offsetof(lc_type, script)==88, "Check HOTSPOT_FILE_SCRIPT offset"); } }
namespace { namespace check_OBJECT_UNFINALIZED_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, unfinalized_connected_to)==272, "Check OBJECT_UNFINALIZED_CONNECTED_TO offset"); } }
namespace { namespace check_OBJECT_UNFINALIZED_CONNECTED_FROM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, unfinalized_connected_from)==248, "Check OBJECT_UNFINALIZED_CONNECTED_FROM offset"); } }
namespace { namespace check_AS_ARG_STR_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, strData)==16, "Check AS_ARG_STR_DATA offset"); } }
static_assert(sizeof(std::unique_ptr<ASCollisions>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(Hotspot) == 928 && _hotspot_object == 26, "Rust Hotspot");
