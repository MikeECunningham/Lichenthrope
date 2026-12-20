// ABI storage, native library calls and class dispatch for Online/weapon_inventory.
// Game logic lives in ../src/online/weapon_inventory.rs.
#include "support.h"
#include <Online/weapon_inventory.h>
#include <Editors/map_editor.h>
#include <Internal/filesystem.h>
#include <Main/scenegraph.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Online/Message/attach_to_message.h>
#include <Online/Message/create_entity.h>
#include <Online/Message/set_object_enabled_message.h>
#include <Online/online.h>
#include <Online/friendly_progression.h>
#include <Online/weapon_categories.h>
#include <Online/online_utility.h>
#include <tinyxml.h>
#include <algorithm>
#include <cmath>
#include <map>

namespace {
}

// SPDX-License-Identifier: Apache-2.0
// The game owns ItemObject pointers, rig attachment lists and asset references.
static_assert(_at_grip == 0 && _at_sheathe == 1, "attachment type values changed");



namespace {
}

namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_WEAPON_INVENTORY_SLOTS { using lc_type=WeaponInventory; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check WEAPON_INVENTORY_SLOTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<MovementObject *, Json::Value>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<MovementObject *const, WeaponInventory>>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<MovementObject *const, WeaponInventory>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<MovementObject *, Json::Value>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_BUILD_WEAPONS { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, weapons)==80, "Check BUILD_WEAPONS offset"); } }
namespace { namespace check_ASSIGNED_WEAPON_CATEGORY { using lc_type=FriendlyProgression::AssignedWeapon; static_assert(__builtin_offsetof(lc_type, category)==0, "Check ASSIGNED_WEAPON_CATEGORY offset"); } }
namespace { namespace check_CATEGORY_OFFHAND { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, offhand)==101, "Check CATEGORY_OFFHAND offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    std::is_same<decltype(FriendlyProgression::Build::weapons),std::array<FriendlyProgression::AssignedWeapon,4>>::value, "Check FriendlyProgression::Build destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::list<AttachmentSlot>) == 24, "container ABI");
static_assert(sizeof(std::map<MovementObject *, WeaponInventory>) == 48, "container ABI");

#include "tree_node.h"
static_assert(sizeof(WeaponInventory)==32,"Engine record layout");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(std::array<ItemObject *, 4>) == 32, "Rust array end");
