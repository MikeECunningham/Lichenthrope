// ABI storage, native library calls and class dispatch for Asset/Asset/item.
// Game logic lives in ../src/asset/asset/item.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: item.cpp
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
#include "item.h"

#include <Asset/Asset/animation.h>
#include <Asset/Asset/attacks.h>
#include <Asset/Asset/reactions.h>
#include <Asset/Asset/objectfile.h>

#include <XML/xml_helper.h>
#include <Graphics/animationflags.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <algorithm>



namespace { namespace check_ITEM_SUB_ERROR { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, sub_error)==56, "Check ITEM_SUB_ERROR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ITEM_OBJ_PATH { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, obj_path)==504, "Check ITEM_OBJ_PATH offset"); } }
namespace { namespace check_ITEM_TYPE { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, type)==944, "Check ITEM_TYPE offset"); } }
namespace { namespace check_ITEM_MASS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, mass)==952, "Check ITEM_MASS offset"); } }
namespace { namespace check_ITEM_RANGE_EXTENDER { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, range_extender)==956, "Check ITEM_RANGE_EXTENDER offset"); } }
namespace { namespace check_ITEM_RANGE_MULTIPLIER { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, range_multiplier)==960, "Check ITEM_RANGE_MULTIPLIER offset"); } }
namespace { namespace check_ITEM_POINTS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, points)==536, "Check ITEM_POINTS offset"); } }
namespace { namespace check_ITEM_HANDS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, hands)==948, "Check ITEM_HANDS offset"); } }
namespace { namespace check_ITEM_SOUND_MODIFIER { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, sound_modifier_)==880, "Check ITEM_SOUND_MODIFIER offset"); } }
namespace { namespace check_ITEM_ANIM_OVERRIDE_FLAGS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, anim_override_flags)==704, "Check ITEM_ANIM_OVERRIDE_FLAGS offset"); } }
namespace { namespace check_ITEM_ANIM_BLEND { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, anim_blend)==752, "Check ITEM_ANIM_BLEND offset"); } }
namespace { namespace check_ITEM_ANIM_OVERRIDES { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, anim_overrides)==608, "Check ITEM_ANIM_OVERRIDES offset"); } }
namespace { namespace check_ITEM_ATTACK_OVERRIDES { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, attack_overrides)==800, "Check ITEM_ATTACK_OVERRIDES offset"); } }
namespace { namespace check_ITEM_ATTACHMENTS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, attachments)==480, "Check ITEM_ATTACHMENTS offset"); } }
namespace { namespace check_ITEM_ATTACHMENT { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, attachment)==64, "Check ITEM_ATTACHMENT offset"); } }
namespace { namespace check_ITEM_ATTACHMENT_IK_LABEL { using lc_type=ItemAttachment; static_assert(__builtin_offsetof(lc_type, ik_label)==8, "Check ITEM_ATTACHMENT_IK_LABEL offset"); } }
namespace { namespace check_ITEM_ATTACHMENT_ANIM { using lc_type=ItemAttachment; static_assert(__builtin_offsetof(lc_type, anim)==40, "Check ITEM_ATTACHMENT_ANIM offset"); } }
namespace { namespace check_ITEM_ATTACHMENT_EXISTS { using lc_type=ItemAttachment; static_assert(__builtin_offsetof(lc_type, exists)==0, "Check ITEM_ATTACHMENT_EXISTS offset"); } }
namespace { namespace check_ITEM_ATTACHMENT_ANIM_BASE { using lc_type=ItemAttachment; static_assert(__builtin_offsetof(lc_type, anim_base)==72, "Check ITEM_ATTACHMENT_ANIM_BASE offset"); } }
namespace { namespace check_ITEM_LINES { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, lines)==584, "Check ITEM_LINES offset"); } }
namespace { namespace check_WEAPON_LINE_MATERIAL { using lc_type=WeaponLine; static_assert(__builtin_offsetof(lc_type, material)==0, "Check WEAPON_LINE_MATERIAL offset"); } }
namespace { namespace check_WEAPON_LINE_START { using lc_type=WeaponLine; static_assert(__builtin_offsetof(lc_type, start)==32, "Check WEAPON_LINE_START offset"); } }
namespace { namespace check_WEAPON_LINE_END { using lc_type=WeaponLine; static_assert(__builtin_offsetof(lc_type, end)==64, "Check WEAPON_LINE_END offset"); } }
namespace { namespace check_ITEM_LABEL { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, label)==912, "Check ITEM_LABEL offset"); } }
namespace { namespace check_ITEM_REACTION_OVERRIDES { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, reaction_overrides)==656, "Check ITEM_REACTION_OVERRIDES offset"); } }
namespace { namespace check_ITEM_CONTAINS { using lc_type=Item; static_assert(__builtin_offsetof(lc_type, contains)==848, "Check ITEM_CONTAINS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, vec3>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(WeaponLine)==96, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, char>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, char>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, char>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, vec3>>::Node)==80 && sizeof(lc::TreeLayout<std::map<std::string, vec3>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, vec3>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(Item)==968 && alignof(Item)==8,"asset object storage");
