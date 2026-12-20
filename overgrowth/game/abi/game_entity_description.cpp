// ABI storage, native library calls and class dispatch for Game/EntityDescription.
// Game logic lives in ../src/game/entity_description.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: EntityDescription.cpp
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
#include "EntityDescription.h"

#include <Asset/Asset/objectfile.h>
#include <Asset/Asset/decalfile.h>
#include <Asset/Asset/hotspotfile.h>
#include <Asset/Asset/actorfile.h>
#include <Asset/Asset/ambientsounds.h>
#include <Asset/Asset/item.h>

#include <Objects/envobjectattach.h>
#include <Objects/object.h>

#include <Internal/memwrite.h>
#include <Internal/error.h>

#include <Editors/editor_types.h>
#include <Editors/mem_read_entity_description.h>

#include <Main/engine.h>
#include <Compat/filepath.h>
#include <Game/color_tint_component.h>
#include <Math/mat4.h>
#include <Graphics/lightprobecollection.hpp>
#include <Logging/logdata.h>

#include <tinyxml.h>

#include <sstream>
#include <cmath>


void LoadEnvDescriptionFromXML(EntityDescription& desc, const TiXmlElement* el);

void LoadDecalDescriptionFromXML(EntityDescription& desc, const TiXmlElement* el);

void LoadGroupDescriptionFromXML(EntityDescription& desc, const TiXmlElement* el);

void LoadPrefabDescriptionFromXML(EntityDescription& desc, const TiXmlElement* el);

void LoadActorFromXML(EntityDescription& desc, const TiXmlElement* el, EntityType type);

void LoadHotspotFromXML(EntityDescription& desc, const TiXmlElement* el);


namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ID { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_DATA_ID offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ATTACHMENT_TYPE { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, attachment_type)==4, "Check ITEM_CONNECTION_DATA_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_MIRRORED { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, mirrored)==40, "Check ITEM_CONNECTION_DATA_MIRRORED offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ATTACHMENT_STR { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, attachment_str)==8, "Check ITEM_CONNECTION_DATA_ATTACHMENT_STR offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, offmesh_connection_id)==4, "Check NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_POLY_AREA { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, poly_area)==8, "Check NAV_MESH_CONNECTION_DATA_POLY_AREA offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_PATH_ORIGINAL { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, original)==4, "Check PATH_ORIGINAL offset"); } }
static_assert(sizeof(AttachedEnvObject)==312, "Check AttachedEnvObject destruction");
static_assert(sizeof(BoneConnect)==72, "Check BoneConnect destruction");
static_assert(
    sizeof(ItemConnectionData)==48 &&
    __builtin_offsetof(ItemConnectionData,attachment_str)==8 &&
    std::is_same<decltype(ItemConnectionData::attachment_str),std::string>::value, "Check ItemConnectionData destruction");
static_assert(
    sizeof(ItemConnectionData)==48 &&
    __builtin_offsetof(ItemConnectionData,attachment_str)==8 &&
    sizeof(decltype(ItemConnectionData::attachment_str))==32, "Check item_connection_data defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<NavMeshConnectionData>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, ScriptParam>) == 48, "container ABI");
static_assert(sizeof(std::vector<AttachedEnvObject>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemConnectionData>) == 24, "container ABI");
static_assert(sizeof(std::vector<LabeledColor>) == 24, "container ABI");
static_assert(sizeof(std::vector<NavMeshConnectionData>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescriptionField) == 32, "Element size for EntityDescriptionField");
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(NavMeshConnectionData)==12, "Rust element width");
static_assert(sizeof(char) == 1, "Element size for char");

// Rust also owns recursive vector element construction and assignment.
static_assert(sizeof(EntityDescription) == 48 && alignof(EntityDescription) == 8, "entity storage");
static_assert(__builtin_offsetof(EntityDescription, children) == 0 &&
              __builtin_offsetof(EntityDescription, fields) == 24, "entity vectors");
static_assert(sizeof(EntityDescriptionField) == 32 && alignof(EntityDescriptionField) == 8,
              "field storage");
static_assert(__builtin_offsetof(EntityDescriptionField, type) == 0 &&
              __builtin_offsetof(EntityDescriptionField, data) == 8, "field payload");

static_assert(sizeof(BoneConnect)==72, "Plain assignment for BoneConnect");

static_assert(kMaxBoneConnects==4 && sizeof(AttachedEnvObject)==312 && offsetof(AttachedEnvObject,bone_connects)==20 && offsetof(BoneConnect,rel_mat)==8,"Attachment layout");
