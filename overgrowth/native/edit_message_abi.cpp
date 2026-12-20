// SPDX-License-Identifier: Apache-2.0
#include <Online/online.h>
// Native layout assertions
#include <Online/Message/edit_messages.h>
static_assert(sizeof(OnlineMessages::EditBatch)==48,"EditBatch");
static_assert(sizeof(OnlineMessages::BuildStateMessage)==56,"BuildStateMessage");
static_assert(sizeof(OnlineMessages::BuilderPresence)==56,"BuilderPresence");
static_assert(sizeof(OnlineMessages::LevelFileChunk)==80,"LevelFileChunk");
static_assert(sizeof(OnlineMessages::BuildRequest)==12,"BuildRequest");
