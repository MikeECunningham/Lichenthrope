// ABI storage, native library calls and class dispatch for Editors/actors_editor.
// Game logic lives in ../src/editors/actors_editor.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: actors_editor.cpp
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
#include "actors_editor.h"

#include <Objects/decalobject.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Objects/pathpointobject.h>
#include <Objects/hotspot.h>
#include <Objects/group.h>
#include <Objects/prefab.h>
#include <Objects/placeholderobject.h>
#include <Objects/ambientsoundobject.h>
#include <Objects/lightprobeobject.h>
#include <Objects/lightvolume.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/editorcameraobject.h>
#include <Objects/cameraobject.h>
#include <Objects/terrainobject.h>
#include <Objects/envobject.h>
#include <Objects/navmeshhintobject.h>
#include <Objects/navmeshregionobject.h>
#include <Objects/navmeshconnectionobject.h>
#include <Objects/reflectioncaptureobject.h>

#include <Graphics/models.h>
#include <Graphics/camera.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/palette.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/common.h>
#include <Internal/datemodified.h>
#include <Internal/memwrite.h>
#include <Internal/profiler.h>
#include <Internal/filesystem.h>
#include <Internal/snprintf.h>
#include <Internal/config.h>

#include <XML/xml_helper.h>
#include <XML/level_loader.h>

#include <Online/online_datastructures.h>
#include <Online/online.h>

#include <UserInput/input.h>
#include <UserInput/keycommands.h>

#include <Math/vec4math.h>
#include <GUI/gui.h>
#include <Game/level.h>
#include <Logging/logdata.h>
#include <Game/EntityDescription.h>
#include <Editors/map_editor.h>

#include <tinyxml.h>

#include <algorithm>
#include <cstdarg>

extern bool shadow_cache_dirty;

void LoadGenericEntity(const Path& path, EntityDescriptionList& desc_list);

void LoadGenericEntity(const std::string& rel_path, EntityDescriptionList& desc_list);

void LoadDescriptionsFromXMLSection(TiXmlNode* parent, const std::string& section, EntityDescriptionList& desc_list);

void LoadSavedPrefab(TiXmlNode* parent, EntityDescriptionList& desc_list);

void LoadSavedEntitiesDesc(TiXmlNode* parent, EntityDescriptionList& desc_list);

namespace { namespace check_ENV_OBJECT_OFR { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ofr)==664, "Check ENV_OBJECT_OFR offset"); } }
namespace { namespace check_OBJECT_FILE_DYNAMIC { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, dynamic)==739, "Check OBJECT_FILE_DYNAMIC offset"); } }
namespace { namespace check_ENV_OBJECT_ADDED_TO_PHYSICS_SCENE { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, added_to_physics_scene_)==1076, "Check ENV_OBJECT_ADDED_TO_PHYSICS_SCENE offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ID { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_DATA_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_CAMERA_OBJECT_CONTROLLED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, controlled)==648, "Check CAMERA_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_LINE_SEGMENT_START { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, start)==0, "Check LINE_SEGMENT_START offset"); } }
namespace { namespace check_LINE_SEGMENT_END { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, end)==12, "Check LINE_SEGMENT_END offset"); } }
namespace { namespace check_COLLISION_HIT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit)==0, "Check COLLISION_HIT offset"); } }
namespace { namespace check_COLLISION_HIT_WHAT { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_what)==8, "Check COLLISION_HIT_WHAT offset"); } }
namespace { namespace check_COLLISION_HIT_WHERE { using lc_type=Collision; static_assert(__builtin_offsetof(lc_type, hit_where)==32, "Check COLLISION_HIT_WHERE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_objects_)==13312, "Check SCENE_GRAPH_DECAL_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_DECALS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_decals)==33320, "Check SCENE_GRAPH_DYNAMIC_DECALS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_FILE_GROUND_OFFSET { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, ground_offset)==744, "Check OBJECT_FILE_GROUND_OFFSET offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_PREFAB_PREFAB_PATH { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, prefab_path)==676, "Check PREFAB_PREFAB_PATH offset"); } }
namespace { namespace check_CHILD_DIRECT_PTR { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, direct_ptr)==0, "Check CHILD_DIRECT_PTR offset"); } }
namespace { namespace check_PREFAB_ORIGINAL_SCALE { using lc_type=Prefab; static_assert(__builtin_offsetof(lc_type, original_scale_)==4784, "Check PREFAB_ORIGINAL_SCALE offset"); } }
namespace { namespace check_TYPE_ENABLE_TYPE_ENABLED { using lc_type=TypeEnable; static_assert(__builtin_offsetof(lc_type, type_enabled_)==0, "Check TYPE_ENABLE_TYPE_ENABLED offset"); } }
namespace { namespace check_TYPE_ENABLE_UNKNOWN_TYPES_ENABLED { using lc_type=TypeEnable; static_assert(__builtin_offsetof(lc_type, unknown_types_enabled_)==48, "Check TYPE_ENABLE_UNKNOWN_TYPES_ENABLED offset"); } }
namespace { namespace check_TYPE_ENABLE_CONFIG_POSTFIX { using lc_type=TypeEnable; static_assert(__builtin_offsetof(lc_type, config_postfix)==56, "Check TYPE_ENABLE_CONFIG_POSTFIX offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const EntityType, bool>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_2 offset"); } }
static_assert(sizeof(shadow_cache_dirty) == 1, "Global layout of shadow_cache_dirty");
static_assert(
    sizeof(ItemConnectionData)==48 &&
    __builtin_offsetof(ItemConnectionData,attachment_str)==8 &&
    std::is_same<decltype(ItemConnectionData::attachment_str),std::string>::value, "Check ItemConnectionData destruction");
static_assert(sizeof(MovementObject)==2592 && alignof(MovementObject)<=alignof(long double), "Check MovementObject allocation");
static_assert(sizeof(ItemObject)==4272 && alignof(ItemObject)<=alignof(long double), "Check ItemObject allocation");
static_assert(sizeof(AmbientSoundObject)==680 && alignof(AmbientSoundObject)<=alignof(long double), "Check AmbientSoundObject allocation");
static_assert(sizeof(PathPointObject)==672 && alignof(PathPointObject)<=alignof(long double), "Check PathPointObject allocation");
static_assert(sizeof(EnvObject)==1328 && alignof(EnvObject)<=alignof(long double), "Check EnvObject allocation");
static_assert(sizeof(DecalObject)==720 && alignof(DecalObject)<=alignof(long double), "Check DecalObject allocation");
static_assert(sizeof(Hotspot)==928 && alignof(Hotspot)<=alignof(long double), "Check Hotspot allocation");
static_assert(sizeof(Group)==680 && alignof(Group)<=alignof(long double), "Check Group allocation");
static_assert(sizeof(Prefab)==4800 && alignof(Prefab)<=alignof(long double), "Check Prefab allocation");
static_assert(sizeof(PlaceholderObject)==872 && alignof(PlaceholderObject)<=alignof(long double), "Check PlaceholderObject allocation");
static_assert(sizeof(LightProbeObject)==664 && alignof(LightProbeObject)<=alignof(long double), "Check LightProbeObject allocation");
static_assert(sizeof(ReflectionCaptureObject)==736 && alignof(ReflectionCaptureObject)<=alignof(long double), "Check ReflectionCaptureObject allocation");
static_assert(sizeof(LightVolumeObject)==656 && alignof(LightVolumeObject)<=alignof(long double), "Check LightVolumeObject allocation");
static_assert(sizeof(DynamicLightObject)==672 && alignof(DynamicLightObject)<=alignof(long double), "Check DynamicLightObject allocation");
static_assert(sizeof(NavmeshHintObject)==688 && alignof(NavmeshHintObject)<=alignof(long double), "Check NavmeshHintObject allocation");
static_assert(sizeof(NavmeshConnectionObject)==672 && alignof(NavmeshConnectionObject)<=alignof(long double), "Check NavmeshConnectionObject allocation");
static_assert(sizeof(NavmeshRegionObject)==648 && alignof(NavmeshRegionObject)<=alignof(long double), "Check NavmeshRegionObject allocation");
static_assert(std::has_virtual_destructor<Prefab>::value, "Check prefab delete");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<EntityDescription *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<NavMeshConnectionData>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<EntityType, bool>) == 48, "container ABI");
static_assert(sizeof(std::vector<EntityDescription *>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemConnectionData>) == 24, "container ABI");
static_assert(sizeof(std::vector<NavMeshConnectionData>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescription *) == 8, "Element size for EntityDescription *");
static_assert(sizeof(NavMeshConnectionData)==12, "Rust element width");
static_assert(sizeof(Object *) == 8, "Element size for Object *");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<EntityType, bool>>::Node)==40 && sizeof(lc::TreeLayout<std::map<EntityType, bool>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<EntityType, bool>>::Value,second)==4, "Rust Tree node");

static_assert(sizeof(DecalObject *)==8, "Rust element width");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, group_init_rel_mats, Group, &Group::InitRelMats, LichField::none);
LICH_SLOT(world, group_propagate_transforms_down, Group, &Group::PropagateTransformsDown, LichField::none, LichField::flag);
LICH_SLOT(world, prefab_init_shape, Prefab, &Prefab::InitShape, LichField::none);

static_assert(sizeof(Group::Child)==48 && offsetof(Group::Child,rel_rotation)==20 && sizeof(ItemConnectionData)==48,"Child and attachment layouts");
