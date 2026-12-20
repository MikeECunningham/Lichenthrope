// SPDX-License-Identifier: Apache-2.0
// Layout checks for the Rust timeline reader. No live gameplay operations.
#include <Main/scenegraph.h>
#include <Game/level.h>
#include <Online/online.h>
#include <Objects/movementobject.h>
#include <Objects/hotspot.h>
#include <Objects/riggedobject.h>
#include <Objects/itemobject.h>
#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <AI/pathfind.h>
#include <Internal/timer.h>
#include <Physics/bulletobject.h>
#include <Graphics/camera.h>
#include <btBulletDynamicsCommon.h>
#include <cstring>
#include "checkpoint_storage.h"
#include <JSON/jsonhelper.h>

extern "C" {
static_assert(asTYPEID_MASK_OBJECT == 0x1c000000 && asTYPEID_OBJHANDLE == 0x40000000 &&
              asOBJ_POD == 8 && asOBJ_SCRIPT_OBJECT == (1 << 21) &&
              asOBJ_ENUM == (1 << 26) && asOBJ_ABSTRACT == (1 << 29), "script flags");
static_assert(sizeof(AnimationEvent)==40 && offsetof(AnimationEvent,event_string)==8, "event ABI");
using Adapter = std::pair<const std::string,ASContext*>;
static_assert(offsetof(Adapter,second)==32, "context table");
using Contacts = Level::CollisionMap;
static_assert(sizeof(Contacts)==48 && sizeof(Contacts::mapped_type)==48 &&
              sizeof(std::_Rb_tree_node<Contacts::value_type>)==88 &&
              sizeof(std::_Rb_tree_node<int>)==40 &&
              offsetof(Contacts::value_type,second)==8, "level contacts");
using HullKey = std::pair<const std::string,btConvexHullShape*>;
static_assert(sizeof(std::_Rb_tree_node<HullKey>) == 72 && offsetof(HullKey,second) == 32,
              "sight hull table");

}
