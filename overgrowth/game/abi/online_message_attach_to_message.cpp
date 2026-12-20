// ABI storage, native library calls and class dispatch for Online/Message/attach_to_message.
// Game logic lives in ../src/online/message/attach_to_message.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: attach_to_message.cpp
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
#include "attach_to_message.h"
// Preserve every caller's C++ signature and stored slot index.
#ifndef LICH_ARMOR_API
#define LICH_ARMOR_API
#include <array>
#include <string>
class Object;
namespace ArmorProtection {
void ApplyMaterial(Object&,int);
enum Material {Wood=1, Chitin=2, Dog=3, Grey=4, Leather=Wood, Reinforced=Chitin, Metal=Dog};
using Coverage=std::array<int,9>;
extern "C" {
bool lich_armor_guard(unsigned);
int lich_material_next(unsigned,int);
int lich_material_restore(unsigned,int,bool);
const char* lich_material_name(int);
int lich_material(const char*,size_t,int);
float lich_armor_rating(const int*);
}
}
#endif

#include <Main/engine.h>
#include <Online/online.h>
#include <Utility/binn_util.h>

namespace { namespace check_ATTACH_TO_MESSAGE_WEARABLE_SOCKET { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, wearable_socket)==24, "Check ATTACH_TO_MESSAGE_WEARABLE_SOCKET offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_BONE_ID { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, bone_id)==16, "Check ATTACH_TO_MESSAGE_BONE_ID offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_ATTACH { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, attach)==20, "Check ATTACH_TO_MESSAGE_ATTACH offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_MIRRORED { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, mirrored)==21, "Check ATTACH_TO_MESSAGE_MIRRORED offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_PARENT_ID { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, parent_id)==8, "Check ATTACH_TO_MESSAGE_PARENT_ID offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_CHILD_ID { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, child_id)==12, "Check ATTACH_TO_MESSAGE_CHILD_ID offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_EXACT_ENV { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, exact_env)==22, "Check ATTACH_TO_MESSAGE_EXACT_ENV offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_ENV_SCALE { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, env_scale)==344, "Check ATTACH_TO_MESSAGE_ENV_SCALE offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_ENV_REGION { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, env_region)==356, "Check ATTACH_TO_MESSAGE_ENV_REGION offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_MATERIAL_TIER { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, material_tier)==360, "Check ATTACH_TO_MESSAGE_MATERIAL_TIER offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_RUNTIME_ITEM { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, runtime_item)==23, "Check ATTACH_TO_MESSAGE_RUNTIME_ITEM offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_ATTACH_TO_MESSAGE_ENV_BONES { using lc_type=OnlineMessages::AttachToMessage; static_assert(__builtin_offsetof(lc_type, env_bones)==56, "Check ATTACH_TO_MESSAGE_ENV_BONES offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_HOLDING { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, holding)==89, "Check ITEM_OBJECT_SCRIPT_READER_HOLDING offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_ref)==104, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connection_dirty)==0, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_ATTACHMENT_REF { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, attachment_ref)==16, "Check ATTACHMENT_SLOT_ATTACHMENT_REF offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
static_assert(
    sizeof(OnlineMessages::AttachToMessage)==368 &&
    __builtin_offsetof(OnlineMessages::AttachToMessage,wearable_socket)==24 &&
    std::is_same<decltype(OnlineMessages::AttachToMessage::wearable_socket),std::string>::value, "Check OnlineMessages::AttachToMessage destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::list<AttachmentSlot>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(const BoneConnect[4])==288,"array extent");

static_assert(sizeof(std::array<BoneConnect, 4>) == 288, "Rust array end");

static_assert(_at_attachment == 2 && int(OnlineMessageCategory::LEVEL_PERSISTENT)==2);
static_assert(sizeof(BoneConnect)==72 && offsetof(BoneConnect,rel_mat)==8 && kMaxBoneConnects==4);
