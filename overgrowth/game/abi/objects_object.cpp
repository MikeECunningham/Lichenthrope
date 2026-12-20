// ABI storage, native library calls and class dispatch for Objects/object.
// Game logic lives in ../src/objects/object.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: object.cpp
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
#include "object.h"

#include <Internal/common.h>
#include <Internal/memwrite.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Objects/prefab.h>
#include <Asset/Asset/material.h>
#include <Game/level.h>
#include <Editors/map_editor.h>
#include <Utility/ieee.h>
#include <GUI/gui.h>
#include <Online/online.h>

#include <tinyxml.h>
#include <SDL_assert.h>

#include <cstdarg>
#include <unordered_map>
#include <chrono>

extern Timer game_timer;

bool IsDifferentEnough(const vec3 &a, const vec3 &b);

bool IsDifferentEnough(const quaternion &a, const quaternion &b);




namespace { namespace check_SAVED_CHUNK_OBJ_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, obj_id)==12, "Check SAVED_CHUNK_OBJ_ID offset"); } }
namespace { namespace check_SAVED_CHUNK_TYPE { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, type)==8, "Check SAVED_CHUNK_TYPE offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_OBJECT_TRANSFORM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transform_)==416, "Check OBJECT_TRANSFORM offset"); } }
namespace { namespace check_OBJECT_ROTATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, rotation_)==620, "Check OBJECT_ROTATION offset"); } }
namespace { namespace check_OBJECT_TRANSLATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, translation_)==556, "Check OBJECT_TRANSLATION offset"); } }
namespace { namespace check_OBJECT_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scale_)==544, "Check OBJECT_SCALE offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_OBJECT_SELECTABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selectable_)==44, "Check OBJECT_SELECTABLE offset"); } }
namespace { namespace check_OBJECT_SELECTED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, selected_)==352, "Check OBJECT_SELECTED offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_OBJECT_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_to)==320, "Check OBJECT_CONNECTED_TO offset"); } }
namespace { namespace check_OBJECT_CONNECTED_FROM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, connected_from)==296, "Check OBJECT_CONNECTED_FROM offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_OBJECT_LOADED_TRANSLATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, loaded_translation_)==584, "Check OBJECT_LOADED_TRANSLATION offset"); } }
namespace { namespace check_OBJECT_LOADED_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, loaded_scale_)==596, "Check OBJECT_LOADED_SCALE offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
namespace { namespace check_OBJECT_LOADED_ROTATION { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, loaded_rotation_)==568, "Check OBJECT_LOADED_ROTATION offset"); } }
namespace { namespace check_OBJECT_ROTATION_EULER { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, rotation_euler_)==636, "Check OBJECT_ROTATION_EULER offset"); } }
namespace { namespace check_OBJECT_UNFINALIZED_CONNECTED_TO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, unfinalized_connected_to)==272, "Check OBJECT_UNFINALIZED_CONNECTED_TO offset"); } }
namespace { namespace check_OBJECT_UNFINALIZED_CONNECTED_FROM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, unfinalized_connected_from)==248, "Check OBJECT_UNFINALIZED_CONNECTED_FROM offset"); } }
namespace { namespace check_OBJECT_NAME { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, name)==8, "Check OBJECT_NAME offset"); } }
namespace { namespace check_OBJECT_ROTATION_UPDATED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, rotation_updated)==616, "Check OBJECT_ROTATION_UPDATED offset"); } }
namespace { namespace check_OBJECT_WALLTIME_LAST_UPDATE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, walltime_last_update)==140, "Check OBJECT_WALLTIME_LAST_UPDATE offset"); } }
namespace { namespace check_OBJECT_RECEIVE_DEPTH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, receive_depth)==608, "Check OBJECT_RECEIVE_DEPTH offset"); } }
namespace { namespace check_OBJECT_ONLINE_TRANSFORM_DIRTY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, online_transform_dirty)==132, "Check OBJECT_ONLINE_TRANSFORM_DIRTY offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_OBJECT_ROTATION_MAT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, rotation_mat_)==480, "Check OBJECT_ROTATION_MAT offset"); } }
namespace { namespace check_OBJECT_ID { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, id)==612, "Check OBJECT_ID offset"); } }

// Storage managed by view/owners.rs.
static_assert(sizeof(std::map<std::string, ScriptParam>) == 48, "container ABI");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, double>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<int, double>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, double>>::Value,second)==8, "Rust Hash node");

static_assert(sizeof(std::va_list) == 24 && alignof(std::va_list) == 8);

// Member offsets follow the same SDK declarations as the vtables. The Rust
// side resolves the overriding function for the live object at each call.
#define OBJECT_SLOT(symbol, member, ...) \
    extern "C" constexpr auto lich_vmethod_object_##symbol = static_cast<__VA_ARGS__>(&Object::member); \
    static_assert(sizeof(lich_vmethod_object_##symbol) == 2 * sizeof(void*) && \
                  alignof(decltype(lich_vmethod_object_##symbol)) == alignof(void*))

OBJECT_SLOT(get_type, GetType, EntityType (Object::*)() const);
OBJECT_SLOT(remap_references, RemapReferences, void (Object::*)(std::map<int, int>));
OBJECT_SLOT(set_translation, SetTranslation, void (Object::*)(const vec3&));
OBJECT_SLOT(set_parent, SetParent, void (Object::*)(Object*));
OBJECT_SLOT(set_rotation, SetRotation, void (Object::*)(const quaternion&));
OBJECT_SLOT(selected, Selected, unsigned int (Object::*)());
OBJECT_SLOT(set_scale, SetScale, void (Object::*)(const vec3&));
OBJECT_SLOT(set_enabled, SetEnabled, void (Object::*)(bool));
OBJECT_SLOT(is_group_derived, IsGroupDerived, bool (Object::*)() const);
OBJECT_SLOT(get_desc, GetDesc, void (Object::*)(EntityDescription&) const);
OBJECT_SLOT(select, Select, void (Object::*)(bool));
OBJECT_SLOT(dispose, Dispose, void (Object::*)());
OBJECT_SLOT(connect_to, ConnectTo, bool (Object::*)(Object&, bool));
OBJECT_SLOT(disconnect, Disconnect, bool (Object::*)(Object&, bool, bool));
OBJECT_SLOT(set_collision_enabled, SetCollisionEnabled, void (Object::*)(bool));
OBJECT_SLOT(child_lost, ChildLost, void (Object::*)(Object*));
OBJECT_SLOT(handle_transformation_occurred, HandleTransformationOccurred, void (Object::*)());
OBJECT_SLOT(update_script_params, UpdateScriptParams, void (Object::*)());
OBJECT_SLOT(pre_draw_frame, PreDrawFrame, void (Object::*)(float));
OBJECT_SLOT(get_children, GetChildren, void (Object::*)(std::vector<Object*>*));
OBJECT_SLOT(receive_object_message_va_list, ReceiveObjectMessageVAList, void (Object::*)(OBJECT_MSG::Type, va_list));
OBJECT_SLOT(line_check, lineCheck, int (Object::*)(const vec3&, const vec3&, vec3*, vec3*));
OBJECT_SLOT(get_connection_ids, GetConnectionIDs, void (Object::*)(std::vector<int>*));
OBJECT_SLOT(set_script_params, SetScriptParams, void (Object::*)(const ScriptParamMap&));
OBJECT_SLOT(get_palette, GetPalette, OGPalette* (Object::*)());
OBJECT_SLOT(get_group_depth, GetGroupDepth, int (Object::*)());
OBJECT_SLOT(apply_palette, ApplyPalette, void (Object::*)(const OGPalette&, bool));
OBJECT_SLOT(get_display_name, GetDisplayName, void (Object::*)(char*, int));
OBJECT_SLOT(pre_draw_camera, PreDrawCamera, void (Object::*)(float));
OBJECT_SLOT(initialize, Initialize, bool (Object::*)());
OBJECT_SLOT(set_transformation_matrix, SetTransformationMatrix, void (Object::*)(const mat4&));
OBJECT_SLOT(get_bottom_up_complete_children, GetBottomUpCompleteChildren, void (Object::*)(std::vector<Object*>*));
OBJECT_SLOT(set_translation_rotation_fast, SetTranslationRotationFast, void (Object::*)(const vec3&, const quaternion&));
OBJECT_SLOT(update_parent_hierarchy, UpdateParentHierarchy, void (Object::*)());
OBJECT_SLOT(connected_from, ConnectedFrom, void (Object::*)(Object&));
OBJECT_SLOT(disconnected_from, DisconnectedFrom, void (Object::*)(Object&));
OBJECT_SLOT(get_prefab_parent, GetPrefabParent, Prefab* (Object::*)());
OBJECT_SLOT(set_from_desc, SetFromDesc, bool (Object::*)(const EntityDescription&));
OBJECT_SLOT(notify_deleted, NotifyDeleted, void (Object::*)(Object*));
OBJECT_SLOT(accept_connections_from, AcceptConnectionsFrom, bool (Object::*)(Object::ConnectionType, Object&));
OBJECT_SLOT(save_history_state, SaveHistoryState, void (Object::*)(std::list<SavedChunk>&, int));
OBJECT_SLOT(has_parent, HasParent, bool (Object::*)());
OBJECT_SLOT(save_to_xml, SaveToXML, void (Object::*)(TiXmlElement*));
OBJECT_SLOT(set_imposter, SetImposter, void (Object::*)(bool));
OBJECT_SLOT(get_material_event, GetMaterialEvent, const MaterialEvent& (Object::*)(const std::string&, const vec3&, int*));
OBJECT_SLOT(get_material_event_with_modifier, GetMaterialEvent, const MaterialEvent& (Object::*)(const std::string&, const vec3&, const std::string&, int*));
OBJECT_SLOT(draw_imgui_editor, DrawImGuiEditor, void (Object::*)());
OBJECT_SLOT(get_shader_names, GetShaderNames, void (Object::*)(std::map<std::string, int>&));
OBJECT_SLOT(get_material_decal, GetMaterialDecal, const MaterialDecal& (Object::*)(const std::string&, const vec3&, int*));
OBJECT_SLOT(get_material_particle, GetMaterialParticle, const MaterialParticle& (Object::*)(const std::string&, const vec3&, int*));
OBJECT_SLOT(draw_depth_map, DrawDepthMap, void (Object::*)(const mat4&, const vec4*, int, Object::DrawType));
OBJECT_SLOT(get_top_down_complete_children, GetTopDownCompleteChildren, void (Object::*)(std::vector<Object*>*));
OBJECT_SLOT(propagate_transforms_down, PropagateTransformsDown, void (Object::*)(bool));
OBJECT_SLOT(locked_children, LockedChildren, bool (Object::*)());
OBJECT_SLOT(toggle_imposter, ToggleImposter, void (Object::*)());
OBJECT_SLOT(reset, Reset, void (Object::*)());
OBJECT_SLOT(reload, Reload, void (Object::*)());
OBJECT_SLOT(finalize_loaded_connections, FinalizeLoadedConnections, void (Object::*)());
OBJECT_SLOT(draw, Draw, void (Object::*)());
OBJECT_SLOT(update, Update, void (Object::*)(float));
OBJECT_SLOT(infrequent_update, InfrequentUpdate, void (Object::*)());
OBJECT_SLOT(child_moved, ChildMoved, void (Object::*)(Object::MoveType));
OBJECT_SLOT(moved, Moved, void (Object::*)(Object::MoveType));
OBJECT_SLOT(collided, Collided, void (Object::*)(const vec3&, float, const CollideInfo&, BulletObject*));
OBJECT_SLOT(receive_as_vec3_message, ReceiveASVec3Message, void (Object::*)(int, const vec3&, const vec3&));
#undef OBJECT_SLOT

static_assert(sizeof(Object)==648, "scene object prefix");
static_assert(__builtin_offsetof(Object,permission_flags)==40 && __builtin_offsetof(Object,enabled_)==45 &&
              __builtin_offsetof(Object,box_color)==48 && __builtin_offsetof(Object,editor_visible)==88 &&
              __builtin_offsetof(Object,start_transform)==92 && __builtin_offsetof(Object,obj_file)==144 &&
              __builtin_offsetof(Object,editor_label)==176 && __builtin_offsetof(Object,editor_label_scale)==220,
              "scene object defaults");
