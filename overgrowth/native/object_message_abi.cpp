// Copyright 2022 Wolfire Games LLC, Overgrowth Online contributors. Apache-2.0.
// Nontrivial C++ values, containers, editor and graphics interface.
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>
#include <Online/online.h>
#include <Objects/envobject.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Objects/riggedobject.h>
extern Timer game_timer;
static_assert(_env_object==20 && _movement_object==21 && _item_object==32,
              "wire entity type IDs");
static_assert(sizeof(mat4)==64 && sizeof(quaternion)==16,"transform ABI");
static_assert(sizeof(MorphTargetStateStorage)==48 && offsetof(MorphTargetStateStorage,name)==16,"morph layout");
using MorphEntry = std::pair<const std::string,MorphTargetStateStorage>;
static_assert(sizeof(std::__detail::_Hash_node<MorphEntry,true>) == 96 &&
              offsetof(MorphEntry,second) == 32, "incoming expression node");
static_assert(sizeof(LabeledColor) == 48 && offsetof(LabeledColor,color)==32, "avatar color");
// Native layout assertions
#include <Online/Message/env_object_update.h>
#include <Online/Message/item_update.h>
#include <Online/Message/morph_target_update.h>
#include <Online/Message/editor_transform_change.h>
#include <Online/Message/set_avatar_palette.h>
#include <Online/Message/create_entity.h>
static_assert(sizeof(OnlineMessages::EnvObjectUpdate)==80,"EnvObjectUpdate");
static_assert(sizeof(OnlineMessages::ItemUpdate)==80,"ItemUpdate");
static_assert(sizeof(OnlineMessages::MorphTargetUpdate)==148,"MorphTargetUpdate");
static_assert(sizeof(OnlineMessages::EditorTransformChange)==52,"EditorTransformChange");
static_assert(sizeof(OnlineMessages::SetAvatarPalette)==28,"SetAvatarPalette");
static_assert(sizeof(OnlineMessages::CreateEntity)==64,"CreateEntity");
