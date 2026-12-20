// Copyright 2022 Wolfire Games LLC. Apache-2.0.
// ScriptParam is a non-trivial C++ value, including its editor description.
#include <Scripting/scriptparams.h>
#include <Online/online.h>
static_assert(ScriptParam::FLOAT==1 && ScriptParam::INT==2 && ScriptParam::OTHER==4,"script value tags");
static_assert(ScriptParamEditorType::UNDEFINED==0 && ScriptParamEditorType::CUSTOM_WINDOW_LAUNCHER==7,
              "editor types");
// Native layout assertions
#include <Online/Message/sp_remove_message.h>
#include <Online/Message/sp_rename_message.h>
#include <Online/Message/sp_string_message.h>
#include <Online/Message/sp_union_message.h>
static_assert(sizeof(OnlineMessages::SPRemoveMessage)==48,"SPRemoveMessage");
static_assert(sizeof(OnlineMessages::SPRenameMessage)==80,"SPRenameMessage");
static_assert(sizeof(OnlineMessages::SPStringMessage)==120,"SPStringMessage");
static_assert(sizeof(OnlineMessages::SPUnionMessage)==96,"SPUnionMessage");
