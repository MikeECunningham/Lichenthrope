// ABI storage, native library calls and class dispatch for Editors/map_editor.
// Game logic lives in ../src/editors/map_editor.rs.
#include <cstdarg>
#include <type_traits>
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: map_editor.cpp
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
#include "map_editor.h"

#include <Editors/sky_editor.h>
#include <Editors/actors_editor.h>

#include <Graphics/shaders.h>
#include <Graphics/sky.h>
#include <Graphics/camera.h>
#include <Graphics/csg.h>
#include <Graphics/graphics.h>
#include <Graphics/Cursor.h>
#include <Graphics/skeleton.h>
#include <Graphics/models.h>
#include <Graphics/pxdebugdraw.h>

#include <Objects/group.h>
#include <Objects/terrainobject.h>
#include <Objects/riggedobject.h>
#include <Objects/pathpointobject.h>
#include <Objects/hotspot.h>
#include <Objects/itemobject.h>
#include <Objects/envobject.h>
#include <Objects/decalobject.h>
#include <Objects/lightvolume.h>
#include <Objects/placeholderobject.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/prefab.h>
#include <Objects/terrainobject.h>
#include <Objects/cameraobject.h>
#include <Objects/movementobject.h>
#include <Objects/envobject.h>
#include <Objects/lightprobeobject.h>
#include <Objects/reflectioncaptureobject.h>

#include <Internal/dialogues.h>
#include <Internal/datemodified.h>
#include <Internal/memwrite.h>

#include <Internal/levelxml.h>
#include <Internal/comma_separated_list.h>
#include <Internal/common.h>
#include <Internal/config.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>

extern "C" {
#include <Internal/snprintf.h>
}

#include <Physics/bulletcollision.h>
#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <UserInput/input.h>
#include <UserInput/keycommands.h>

#include <GUI/gui.h>
#include <GUI/dimgui/dimgui.h>

#include <Online/online.h>
#include <Online/online_datastructures.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <XML/level_loader.h>
#include <Game/level.h>
#include <Main/scenegraph.h>
#include <Math/enginemath.h>
#include <Utility/assert.h>
#include <Asset/Asset/levelinfo.h>
#include <Logging/logdata.h>

#include <tinyxml.h>
#include <SDL.h>

#include <cmath>

extern bool shadow_cache_dirty;
extern bool g_no_reflection_capture;
extern bool draw_group_and_prefab_boxes;
extern bool always_draw_hotspot_connections;

extern const char* new_empty_level_path;

using namespace PHOENIX_KEY_CONSTANTS;

extern bool kLightProbe2pass;

  // From how far away can you select something?
static const int kNumUpdatesBeforeSave = 5;
static const int kNumUpdatesBeforeColorSave = 5;

class CollisionCompare {
   public:
    CollisionCompare(const vec3& point);
    bool operator()(const Collision& a, const Collision& b);

   private:
    vec3 point_;
};

// Given a set of selected objects, what kind of connections are possible


void RibbonFlash(GUI* gui, std::string which);

struct WeapConnectionResult {
    AttachmentSlot slot;
    MovementObject* mo;
};

void DrawWeaponConnectionUI(const SceneGraph* scenegraph, IMUIContext& imui_context, const ItemRef& item_ref, WeapConnectionResult* result);

struct CollisionSortable {
    int id;
    float dist;
};

bool CollisionSortableCompare(const CollisionSortable& a, const CollisionSortable& b);

void CalculateGroupString(Object* obj, std::string& str);

bool IDCompare(const Object* a, const Object* b);

// Overgrowth Online: in a session, undo and redo are this machine's own edits, through the edit
// sync (the history's undo would put back everyone's)

namespace {
typedef std::map<int, SavedChunk*> Time_ChunkMap;
typedef std::map<int, Time_ChunkMap> ID_Time_ChunkMap;
typedef std::map<ChunkType::ChunkType, ID_Time_ChunkMap> Type_ID_Time_ChunkMap;

/* Disabled because unused.
*
void GetObjectsInState(const Type_ID_Time_ChunkMap &save_states, int state, std::vector<SavedChunk*> &vec){
    for(Type_ID_Time_ChunkMap::const_iterator iter = save_states.begin();
        iter != save_states.end(); ++iter)
    {
        const ID_Time_ChunkMap &id_time = iter->second;
        for(ID_Time_ChunkMap::const_iterator iter = id_time.begin();
            iter != id_time.end(); ++iter)
        {
            const Time_ChunkMap &time_chunk = iter->second;
            Time_ChunkMap::const_iterator iter2 = time_chunk.find(state);
            if(iter2 != time_chunk.end()){
                vec.push_back(iter2->second);
            }
        }
    }
}
*/
}  // namespace

// Check if we've performed an action that warrants a new save (meaning action that effects the undo stack).

// Returns false if no basis selected

namespace { namespace check_LINE_SEGMENT_START { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, start)==0, "Check LINE_SEGMENT_START offset"); } }
namespace { namespace check_LINE_SEGMENT_END { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, end)==12, "Check LINE_SEGMENT_END offset"); } }
namespace { namespace check_COLLISION_COMPARE_POINT { using lc_type=CollisionCompare; static_assert(__builtin_offsetof(lc_type, point_)==0, "Check COLLISION_COMPARE_POINT offset"); } }
namespace { namespace check_COLLISION_HIT_WHERE { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_where)==32, "Check COLLISION_HIT_WHERE offset"); } }
namespace { namespace check_COLLISION_HIT_WHAT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_what)==8, "Check COLLISION_HIT_WHAT offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_ENGINE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, gui)==320, "Check ENGINE_GUI offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_ONLINE_EDIT_SYNC { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_sync)==5008, "Check ONLINE_EDIT_SYNC offset"); } }
namespace { namespace check_EDIT_SYNC_APPLYING { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, applying)==0, "Check EDIT_SYNC_APPLYING offset"); } }
namespace { namespace check_ENV_OBJECT_OFR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr)==664, "Check ENV_OBJECT_OFR offset"); } }
namespace { namespace check_OBJECT_FILE_DYNAMIC { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, dynamic)==739, "Check OBJECT_FILE_DYNAMIC offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_CHILD_DIRECT_PTR { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, direct_ptr)==0, "Check CHILD_DIRECT_PTR offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECT_IDS_TO_DELETE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, object_ids_to_delete)==13552, "Check SCENE_GRAPH_OBJECT_IDS_TO_DELETE offset"); } }
namespace { namespace check_MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gameplay_objects_enabled_)==328, "Check MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED offset"); } }
namespace { namespace check_MAP_EDITOR_SCENEGRAPH { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, scenegraph_)==22952, "Check MAP_EDITOR_SCENEGRAPH offset"); } }
namespace { namespace check_INPUT_IGNORE_MOUSE_FRAME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, ignore_mouse_frame)==16, "Check INPUT_IGNORE_MOUSE_FRAME offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_LIGHT_PROBE_ID { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LIGHT_PROBE_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_POS { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check LIGHT_PROBE_POS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, tet_mesh_viz_enabled)==288, "Check LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_SHOW_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, show_probes)==289, "Check LIGHT_PROBE_COLLECTION_SHOW_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, show_probes_through_walls)==290, "Check LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_MAP_EDITOR_CONTROL_OBJ { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, control_obj)==16, "Check MAP_EDITOR_CONTROL_OBJ offset"); } }
namespace { namespace check_MAP_EDITOR_CONTROL_EDITOR_INFO { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, control_editor_info)==24, "Check MAP_EDITOR_CONTROL_EDITOR_INFO offset"); } }
namespace { namespace check_MAP_EDITOR_ACTIVE_TOOL { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, active_tool_)==172, "Check MAP_EDITOR_ACTIVE_TOOL offset"); } }
namespace { namespace check_MAP_EDITOR_SKY_EDITOR { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, sky_editor_)==176, "Check MAP_EDITOR_SKY_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_TYPE_ENABLE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, type_enable_)==184, "Check MAP_EDITOR_TYPE_ENABLE offset"); } }
namespace { namespace check_MAP_EDITOR_TYPE_VISIBLE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, type_visible_)==248, "Check MAP_EDITOR_TYPE_VISIBLE offset"); } }
namespace { namespace check_MAP_EDITOR_COLOR_HISTORY_CANDIDATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, color_history_candidate_)==312, "Check MAP_EDITOR_COLOR_HISTORY_CANDIDATE offset"); } }
namespace { namespace check_MAP_EDITOR_STATE_HISTORY { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_history_)==336, "Check MAP_EDITOR_STATE_HISTORY offset"); } }
namespace { namespace check_MAP_EDITOR_ADD_DESC_LIST { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, add_desc_list_)==376, "Check MAP_EDITOR_ADD_DESC_LIST offset"); } }
namespace { namespace check_MAP_EDITOR_ADD_DESC_LIST_SOURCE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, add_desc_list_source_)==400, "Check MAP_EDITOR_ADD_DESC_LIST_SOURCE offset"); } }
namespace { namespace check_MAP_EDITOR_CREATE_AS_PREFAB { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, create_as_prefab_)==4508, "Check MAP_EDITOR_CREATE_AS_PREFAB offset"); } }
namespace { namespace check_MAP_EDITOR_CURR_TOOL_TRANSFORM { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, curr_tool_transform)==4512, "Check MAP_EDITOR_CURR_TOOL_TRANSFORM offset"); } }
namespace { namespace check_MAP_EDITOR_COLOR_HISTORY_COUNTDOWN { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, color_history_countdown_)==4552, "Check MAP_EDITOR_COLOR_HISTORY_COUNTDOWN offset"); } }
namespace { namespace check_MAP_EDITOR_COLOR_HISTORY { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, color_history_)==4556, "Check MAP_EDITOR_COLOR_HISTORY offset"); } }
namespace { namespace check_MAP_EDITOR_IMUI_CONTEXT { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, imui_context)==4880, "Check MAP_EDITOR_IMUI_CONTEXT offset"); } }
namespace { namespace check_MAP_EDITOR_SAVE_COUNTDOWN { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, save_countdown_)==22944, "Check MAP_EDITOR_SAVE_COUNTDOWN offset"); } }
namespace { namespace check_MAP_EDITOR_COPY_DESC_LIST { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, copy_desc_list_)==22960, "Check MAP_EDITOR_COPY_DESC_LIST offset"); } }
namespace { namespace check_MAP_EDITOR_BOX_SELECTOR { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, box_selector_)==22984, "Check MAP_EDITOR_BOX_SELECTOR offset"); } }
namespace { namespace check_MAP_EDITOR_SELECTED { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, selected)==23112, "Check MAP_EDITOR_SELECTED offset"); } }
namespace { namespace check_MAP_EDITOR_BOX_OBJECTS { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, box_objects)==23136, "Check MAP_EDITOR_BOX_OBJECTS offset"); } }
namespace { namespace check_MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, last_saved_chunk_global_id)==23160, "Check MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID offset"); } }
namespace { namespace check_MAP_EDITOR_TERRAIN_PREVIEW_MODE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, terrain_preview_mode)==23164, "Check MAP_EDITOR_TERRAIN_PREVIEW_MODE offset"); } }
namespace { namespace check_MAP_EDITOR_REAL_TERRAIN_INFO { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, real_terrain_info)==23168, "Check MAP_EDITOR_REAL_TERRAIN_INFO offset"); } }
namespace { namespace check_MAP_EDITOR_TERRAIN_PREVIEW { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, terrain_preview)==23384, "Check MAP_EDITOR_TERRAIN_PREVIEW offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_SKY_EDITOR_FLARE { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, flare)==8, "Check SKY_EDITOR_FLARE offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_FACE_SELECTED { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, face_selected_)==84, "Check CONTROL_EDITOR_INFO_FACE_SELECTED offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_FACE_DISPLAY { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, face_display_)==88, "Check CONTROL_EDITOR_INFO_FACE_DISPLAY offset"); } }
namespace { namespace check_FACE_DISPLAY_FACING { using lc_type=FaceDisplay; static_assert(__builtin_offsetof(lc_type, facing)==0, "Check FACE_DISPLAY_FACING offset"); } }
namespace { namespace check_FACE_DISPLAY_PLANE { using lc_type=FaceDisplay; static_assert(__builtin_offsetof(lc_type, plane)==1, "Check FACE_DISPLAY_PLANE offset"); } }
namespace { namespace check_OBJECT_EDITOR_VISIBLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_visible)==88, "Check OBJECT_EDITOR_VISIBLE offset"); } }
namespace { namespace check_WEAP_CONNECTION_RESULT_MO { using lc_type=WeapConnectionResult; static_assert(__builtin_offsetof(lc_type, mo)==40, "Check WEAP_CONNECTION_RESULT_MO offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_POS { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check ATTACHMENT_SLOT_POS offset"); } }
namespace { namespace check_WEAP_CONNECTION_RESULT_SLOT { using lc_type=WeapConnectionResult; static_assert(__builtin_offsetof(lc_type, slot)==0, "Check WEAP_CONNECTION_RESULT_SLOT offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_BOX_CENTER { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, center)==0, "Check BOX_CENTER offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_OBJECT_BOX_COLOR { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_color)==48, "Check OBJECT_BOX_COLOR offset"); } }
namespace { namespace check_OBJECT_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_to)==320, "Check OBJECT_CONNECTED_TO offset"); } }
namespace { namespace check_SKY_EDITOR_M_LIGHTING_CHANGED { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_lighting_changed)==168, "Check SKY_EDITOR_M_LIGHTING_CHANGED offset"); } }
namespace { namespace check_BOX_SELECTOR_ACTING { using lc_type=BoxSelector; static_assert(__builtin_offsetof(lc_type, acting)==0, "Check BOX_SELECTOR_ACTING offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_ATTACHMENT_REF { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, attachment_ref)==16, "Check ATTACHMENT_SLOT_ATTACHMENT_REF offset"); } }
namespace { namespace check_OBJECT_CONNECTED_FROM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_from)==296, "Check OBJECT_CONNECTED_FROM offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_TERRAIN_INFO_MINIMAL { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, minimal)==0, "Check TERRAIN_INFO_MINIMAL offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_WEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, weightmap)==72, "Check TERRAIN_INFO_WEIGHTMAP offset"); } }
namespace { namespace check_TERRAIN_INFO_DETAIL_MAP_INFO { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, detail_map_info)==168, "Check TERRAIN_INFO_DETAIL_MAP_INFO offset"); } }
namespace { namespace check_COLLISION_HIT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit)==0, "Check COLLISION_HIT offset"); } }
namespace { namespace check_COLLISION_HIT_NORMAL { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_normal)==20, "Check COLLISION_HIT_NORMAL offset"); } }
namespace { namespace check_COLLISION_HIT_HOW { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_how)==16, "Check COLLISION_HIT_HOW offset"); } }
namespace { namespace check_ENGINE_MENU_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, menu_paused)==81, "Check ENGINE_MENU_PAUSED offset"); } }
namespace { namespace check_MAP_EDITOR_OMNI_TOOL_TOOL { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, omni_tool_tool_)==23108, "Check MAP_EDITOR_OMNI_TOOL_TOOL offset"); } }
namespace { namespace check_SKY_EDITOR_SUN_DIR { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, sun_dir_)==16, "Check SKY_EDITOR_SUN_DIR offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_TRANSLATING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_translating)==72, "Check SKY_EDITOR_M_SUN_TRANSLATING offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_SCALING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_scaling)==73, "Check SKY_EDITOR_M_SUN_SCALING offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_ROTATING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_rotating)==74, "Check SKY_EDITOR_M_SUN_ROTATING offset"); } }
namespace { namespace check_SKY_EDITOR_M_TOOL { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_tool)==4, "Check SKY_EDITOR_M_TOOL offset"); } }
namespace { namespace check_STATE_HISTORY_CURRENT_STATE { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, current_state)==24, "Check STATE_HISTORY_CURRENT_STATE offset"); } }
namespace { namespace check_STATE_HISTORY_NUM_STATES { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, num_states)==32, "Check STATE_HISTORY_NUM_STATES offset"); } }
namespace { namespace check_STATE_HISTORY_CHUNKS { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, chunks)==0, "Check STATE_HISTORY_CHUNKS offset"); } }
namespace { namespace check_SAVED_CHUNK_STATE_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, state_id)==4, "Check SAVED_CHUNK_STATE_ID offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date_chunk)==1724, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_MAP_EDITOR_GUI { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check MAP_EDITOR_GUI offset"); } }
namespace { namespace check_COLLISION_SORTABLE_DIST { using lc_type=CollisionSortable; static_assert(__builtin_offsetof(lc_type, dist)==4, "Check COLLISION_SORTABLE_DIST offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_COLLISION_SORTABLE_ID { using lc_type=CollisionSortable; static_assert(__builtin_offsetof(lc_type, id)==0, "Check COLLISION_SORTABLE_ID offset"); } }
namespace { namespace check_PREFAB_ORIGINAL_SCALE { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, original_scale_)==4784, "Check PREFAB_ORIGINAL_SCALE offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_Y { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_y_)==164, "Check MOUSE_WHEEL_DELTA_Y offset"); } }
namespace { namespace check_PREFAB_PREFAB_PATH { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_path)==676, "Check PREFAB_PREFAB_PATH offset"); } }
namespace { namespace check_PREFAB_PREFAB_LOCKED { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_locked)==674, "Check PREFAB_PREFAB_LOCKED offset"); } }
namespace { namespace check_CAMERA_M_CAMERA_OBJECT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, m_camera_object)==1240, "Check CAMERA_M_CAMERA_OBJECT offset"); } }
namespace { namespace check_MOUSE_POS { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, pos_)==144, "Check MOUSE_POS offset"); } }
namespace { namespace check_BOX_SELECTOR_POINTS { using lc_type=BoxSelector; static_assert(__builtin_offsetof(lc_type, points)==4, "Check BOX_SELECTOR_POINTS offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOUBLE_CLICK { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_double_click_)==168, "Check MOUSE_MOUSE_DOUBLE_CLICK offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_PATH_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, source)==4100, "Check PATH_SOURCE offset"); } }
namespace { namespace check_PATH_MOD_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, mod_source)==0, "Check PATH_MOD_SOURCE offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, cube_map_ref)==652, "Check REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_STATE_HISTORY_START_STATE { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, start_state)==28, "Check STATE_HISTORY_START_STATE offset"); } }
namespace { namespace check_SAVED_CHUNK_TYPE { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, type)==8, "Check SAVED_CHUNK_TYPE offset"); } }
namespace { namespace check_SAVED_CHUNK_OBJ_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, obj_id)==12, "Check SAVED_CHUNK_OBJ_ID offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const int, std::map<int, SavedChunk *>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const int, SavedChunk *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const int, SavedChunk *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_objects_)==13168, "Check SCENE_GRAPH_VISIBLE_OBJECTS offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_ID { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LIGHT_PROBE_UPDATE_ENTRY_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_PASS { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, pass)==4, "Check LIGHT_PROBE_UPDATE_ENTRY_PASS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TO_PROCESS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, to_process)==144, "Check LIGHT_PROBE_COLLECTION_TO_PROCESS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_has_been_previously_saved_)==4820, "Check SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_)==13192, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_ENV_OBJECT_MODEL_ID { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, model_id_)==1072, "Check ENV_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_MODEL_TEXEL_DENSITY { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, texel_density)==652, "Check MODEL_TEXEL_DENSITY offset"); } }
namespace { namespace check_CSG_RESULT_COMBINED_RESULT { using lc_type=CSGResultCombined; static_assert(__builtin_offsetof(lc_type, result)==0, "Check CSG_RESULT_COMBINED_RESULT offset"); } }
namespace { namespace check_CSG_MODEL_INFO_VERTS { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, verts)==24, "Check CSG_MODEL_INFO_VERTS offset"); } }
namespace { namespace check_CSG_MODEL_INFO_FACES { using lc_type=CSGModelInfo; static_assert(__builtin_offsetof(lc_type, faces)==0, "Check CSG_MODEL_INFO_FACES offset"); } }
namespace { namespace check_BASIS_UP { using lc_type=Basis; static_assert(__builtin_offsetof(lc_type, up)==0, "Check BASIS_UP offset"); } }
namespace { namespace check_BASIS_FACING { using lc_type=Basis; static_assert(__builtin_offsetof(lc_type, facing)==12, "Check BASIS_FACING offset"); } }
namespace { namespace check_BASIS_RIGHT { using lc_type=Basis; static_assert(__builtin_offsetof(lc_type, right)==24, "Check BASIS_RIGHT offset"); } }
namespace { namespace check_TOOL_MODE { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, mode)==0, "Check TOOL_MODE offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_CLICKED_POINT { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, clicked_point_)==36, "Check CONTROL_EDITOR_INFO_CLICKED_POINT offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_BASIS { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, basis_)==48, "Check CONTROL_EDITOR_INFO_BASIS offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_START_MOUSERAY { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, start_mouseray_)==12, "Check CONTROL_EDITOR_INFO_START_MOUSERAY offset"); } }
namespace { namespace check_TOOL_CENTER { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, center)==24, "Check TOOL_CENTER offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_START_CAM_POS { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, start_cam_pos)==0, "Check CONTROL_EDITOR_INFO_START_CAM_POS offset"); } }
namespace { namespace check_OBJECT_START_TRANSFORM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, start_transform)==92, "Check OBJECT_START_TRANSFORM offset"); } }
namespace { namespace check_SEPARATED_TRANSFORM_SCALE { using lc_type=SeparatedTransform; static_assert(__builtin_offsetof(lc_type, scale)==12, "Check SEPARATED_TRANSFORM_SCALE offset"); } }
namespace { namespace check_TOOL_CONTROL_VERTEX { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, control_vertex)==4, "Check TOOL_CONTROL_VERTEX offset"); } }
namespace { namespace check_SEPARATED_TRANSFORM_TRANSLATION { using lc_type=SeparatedTransform; static_assert(__builtin_offsetof(lc_type, translation)==0, "Check SEPARATED_TRANSFORM_TRANSLATION offset"); } }
namespace { namespace check_TOOL_AROUND { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, around)==36, "Check TOOL_AROUND offset"); } }
namespace { namespace check_TOOL_OLD_MOUSEX { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, old_mousex)==48, "Check TOOL_OLD_MOUSEX offset"); } }
namespace { namespace check_TOOL_OLD_MOUSEY { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, old_mousey)==52, "Check TOOL_OLD_MOUSEY offset"); } }
namespace { namespace check_TOOL_TRACKBALL_ACCUMULATE { using lc_type=Tool; static_assert(__builtin_offsetof(lc_type, trackball_accumulate)==8, "Check TOOL_TRACKBALL_ACCUMULATE offset"); } }
namespace { namespace check_CONTROL_EDITOR_INFO_TOOL { using lc_type=ControlEditorInfo; static_assert(__builtin_offsetof(lc_type, tool_)==92, "Check CONTROL_EDITOR_INFO_TOOL offset"); } }
namespace { namespace check_SEPARATED_TRANSFORM_ROTATION { using lc_type=SeparatedTransform; static_assert(__builtin_offsetof(lc_type, rotation)==24, "Check SEPARATED_TRANSFORM_ROTATION offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_COLORPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, colorpath)==0, "Check DETAIL_MAP_INFO_COLORPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_NORMALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, normalpath)==32, "Check DETAIL_MAP_INFO_NORMALPATH offset"); } }
namespace { namespace check_DETAIL_MAP_INFO_MATERIALPATH { using lc_type=DetailMapInfo; static_assert(__builtin_offsetof(lc_type, materialpath)==64, "Check DETAIL_MAP_INFO_MATERIALPATH offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_TERRAIN_OBJECT_PREVIEW_MODE { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, preview_mode)==648, "Check TERRAIN_OBJECT_PREVIEW_MODE offset"); } }
namespace { namespace check_TERRAIN_INFO_HEIGHTMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, heightmap)==8, "Check TERRAIN_INFO_HEIGHTMAP offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
static_assert(
    sizeof(TerrainInfo)==216 &&
    __builtin_offsetof(TerrainInfo,heightmap)==8 &&
    sizeof(decltype(TerrainInfo::heightmap))==32 &&
    __builtin_offsetof(TerrainInfo,colormap)==40 &&
    sizeof(decltype(TerrainInfo::colormap))==32 &&
    __builtin_offsetof(TerrainInfo,weightmap)==72 &&
    sizeof(decltype(TerrainInfo::weightmap))==32 &&
    __builtin_offsetof(TerrainInfo,model_override)==104 &&
    sizeof(decltype(TerrainInfo::model_override))==32 &&
    __builtin_offsetof(TerrainInfo,shader_extra)==136 &&
    sizeof(decltype(TerrainInfo::shader_extra))==32, "Check terrain_info defaults");
static_assert(sizeof(SkyEditor)==176, "Check sky_editor delete");
static_assert(sizeof(SkyEditor)==176 && alignof(SkyEditor)<=alignof(long double), "Check SkyEditor allocation");
static_assert(sizeof(draw_group_and_prefab_boxes) == 1, "Global layout of draw_group_and_prefab_boxes");
static_assert(sizeof(always_draw_hotspot_connections) == 1, "Global layout of always_draw_hotspot_connections");
static_assert(std::has_virtual_destructor<TerrainObject>::value, "Check terrain_object delete");
static_assert(sizeof(TerrainObject)==1512 && alignof(TerrainObject)<=alignof(long double), "Check TerrainObject allocation");
static_assert(std::has_virtual_destructor<Group>::value, "Check group delete");
static_assert(std::has_virtual_destructor<Prefab>::value, "Check prefab delete");
static_assert(sizeof(show_selected) == 1, "Global layout of show_selected");
static_assert(sizeof(select_scenegraph_search) == 1, "Global layout of select_scenegraph_search");
static_assert(sizeof(show_scenegraph) == 1, "Global layout of show_scenegraph");
static_assert(sizeof(show_color_picker) == 1, "Global layout of show_color_picker");
static_assert(sizeof(TiXmlElement)==216 && alignof(TiXmlElement)<=alignof(long double), "Check TiXmlElement allocation");
static_assert(sizeof(TiXmlDeclaration)==200 && alignof(TiXmlDeclaration)<=alignof(long double), "Check TiXmlDeclaration allocation");
static_assert(sizeof(g_no_reflection_capture) == 1, "Global layout of g_no_reflection_capture");
static_assert(sizeof(kLightProbe2pass) == 1, "Global layout of kLightProbe2pass");
static_assert(sizeof(CSGResultCombined)==384, "Check csg_result_combined defaults");
static_assert(
    sizeof(CSGModelInfo)==96 &&
    __builtin_offsetof(CSGModelInfo,faces)==0 &&
    std::is_trivially_destructible<decltype(CSGModelInfo::faces)::value_type>::value &&
    sizeof(decltype(CSGModelInfo::faces))==24 &&
    alignof(decltype(CSGModelInfo::faces)::value_type)<=alignof(long double) &&
    __builtin_offsetof(CSGModelInfo,verts)==24 &&
    std::is_trivially_destructible<decltype(CSGModelInfo::verts)::value_type>::value &&
    sizeof(decltype(CSGModelInfo::verts))==24 &&
    alignof(decltype(CSGModelInfo::verts)::value_type)<=alignof(long double) &&
    __builtin_offsetof(CSGModelInfo,tex_coords)==48 &&
    std::is_trivially_destructible<decltype(CSGModelInfo::tex_coords)::value_type>::value &&
    sizeof(decltype(CSGModelInfo::tex_coords))==24 &&
    alignof(decltype(CSGModelInfo::tex_coords)::value_type)<=alignof(long double) &&
    __builtin_offsetof(CSGModelInfo,tex_coords2)==72 &&
    std::is_trivially_destructible<decltype(CSGModelInfo::tex_coords2)::value_type>::value &&
    sizeof(decltype(CSGModelInfo::tex_coords2))==24 &&
    alignof(decltype(CSGModelInfo::tex_coords2)::value_type)<=alignof(long double), "Check CSGModelInfo destruction");
static_assert(sizeof(CSGModelInfo)==96, "Check csg_model_info defaults");
static_assert(
    sizeof(DetailMapInfo)==96 &&
    __builtin_offsetof(DetailMapInfo,colorpath)==0 &&
    std::is_same<decltype(DetailMapInfo::colorpath),std::string>::value &&
    __builtin_offsetof(DetailMapInfo,normalpath)==32 &&
    std::is_same<decltype(DetailMapInfo::normalpath),std::string>::value &&
    __builtin_offsetof(DetailMapInfo,materialpath)==64 &&
    std::is_same<decltype(DetailMapInfo::materialpath),std::string>::value, "Check DetailMapInfo destruction");
static_assert(
    sizeof(DetailMapInfo)==96 &&
    __builtin_offsetof(DetailMapInfo,colorpath)==0 &&
    sizeof(decltype(DetailMapInfo::colorpath))==32 &&
    __builtin_offsetof(DetailMapInfo,normalpath)==32 &&
    sizeof(decltype(DetailMapInfo::normalpath))==32 &&
    __builtin_offsetof(DetailMapInfo,materialpath)==64 &&
    sizeof(decltype(DetailMapInfo::materialpath))==32, "Check detail_map_info defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Collision>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<CollisionSortable>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Group::Child>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<AttachmentSlot>) == 24, "container ABI");
static_assert(sizeof(std::map<ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>) == 48, "container ABI");
static_assert(sizeof(std::vector<Collision>) == 24, "container ABI");
static_assert(sizeof(std::vector<CollisionSortable>) == 24, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Collision)==48, "Rust element width");
static_assert(sizeof(CollisionSortable)==8, "Rust element width");
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescriptionField) == 32, "Element size for EntityDescriptionField");
static_assert(sizeof(Object *) == 8, "Element size for Object *");
static_assert(sizeof(mat4) == 64, "Element size for mat4");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<ChunkType::ChunkType, std::map<int, std::map<int, SavedChunk *>>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::map<int, SavedChunk *>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<int, std::map<int, SavedChunk *>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::map<int, SavedChunk *>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, SavedChunk *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, SavedChunk *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, SavedChunk *>>::Value,second)==8, "Rust Tree node");

static_assert(sizeof(AttachmentSlot)==40, "Rust element width");

static_assert(sizeof(LightProbeUpdateEntry)==8, "Rust element width");
static_assert(sizeof(FaceDisplay) == 2 && alignof(FaceDisplay) <= 16 &&
              std::is_trivially_copy_constructible<FaceDisplay>::value && std::is_trivially_destructible<FaceDisplay>::value);
static_assert(sizeof(LineSegment) == 24 && alignof(LineSegment) <= 16 &&
              std::is_trivially_copy_constructible<LineSegment>::value && std::is_trivially_destructible<LineSegment>::value);
static_assert(sizeof(vec2) == 8 && alignof(vec2) <= 16 &&
              std::is_trivially_copy_constructible<vec2>::value && std::is_trivially_destructible<vec2>::value);

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, group_get_bottom_up_complete_children, Group, &Group::GetBottomUpCompleteChildren, LichField::none, LichField::address);
LICH_SLOT(world, group_init_shape, Group, &Group::InitShape, LichField::none);
LICH_SLOT(world, hotspot_accept_connections_to, Hotspot, &Hotspot::AcceptConnectionsTo, LichField::flag, LichField::address);
LICH_SLOT(world, terrain_object_line_check, TerrainObject, &TerrainObject::lineCheck, LichField::word, LichField::address, LichField::address, LichField::address, LichField::address);

static_assert(sizeof(vec4) == 16 && sizeof(vec3) == 12, "Rust xyz assignment");

static_assert(__builtin_offsetof(GameCursor, m_rotation) == 192 && sizeof(((GameCursor*)nullptr)->m_rotation) == 4, "Check GAME_CURSOR_M_ROTATION view");

static_assert(sizeof(LineSegment) == 24, "Rust construction layout");
static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");

LICH_SLOT(resources, asset_get_name, Asset, &Asset::GetName, LichField::address);

LICH_SLOT(world, camera_object_ignore_mouse_input, CameraObject, &CameraObject::IgnoreMouseInput, LichField::none, LichField::flag);

static_assert(sizeof(LineSegment)==24, "Plain assignment for LineSegment");

static_assert(sizeof(Collision)==48 && std::is_standard_layout<Collision>::value && sizeof(vec3)==12 && offsetof(Collision,hit_where)==32, "flat assignment");
