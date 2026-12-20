// ABI storage, native library calls and class dispatch for Game/avatar_control_manager.
// Game logic lives in ../src/game/avatar_control_manager.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: avatar_control_manager.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#include "avatar_control_manager.h"

#include <Main/engine.h>
#include <Main/scenegraph.h>

#include <Graphics/camera.h>
#include <Editors/map_editor.h>
#include <Objects/cameraobject.h>
#include <Game/level.h>
#include <Online/online.h>
#include <UserInput/input.h>


namespace { namespace check_AVATAR_CONTROL_MANAGER_CLIENT_REMOTE_SLOTS { using lc_type=AvatarControlManager; static_assert(__builtin_offsetof(lc_type, client_remote_slots_)==0, "Check AVATAR_CONTROL_MANAGER_CLIENT_REMOTE_SLOTS offset"); } }
namespace { namespace check_REMOTE_SLOT_CONTROLLER_ID { using lc_type=AvatarControlManager::RemoteSlot; static_assert(__builtin_offsetof(lc_type, controller_id)==0, "Check REMOTE_SLOT_CONTROLLER_ID offset"); } }
namespace { namespace check_REMOTE_SLOT_CAMERA_ID { using lc_type=AvatarControlManager::RemoteSlot; static_assert(__builtin_offsetof(lc_type, camera_id)==4, "Check REMOTE_SLOT_CAMERA_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REMOTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, remote)==793, "Check MOVEMENT_OBJECT_REMOTE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_FOCUSED_CHARACTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, focused_character)==1224, "Check MOVEMENT_OBJECT_FOCUSED_CHARACTER offset"); } }
namespace { namespace check_CAMERA_OBJECT_CONTROLLED { using lc_type=CameraObject; static_assert(__builtin_offsetof(lc_type, controlled)==648, "Check CAMERA_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_ENGINE_AVATAR_IDS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, avatar_ids)==20584, "Check ENGINE_AVATAR_IDS offset"); } }
namespace { namespace check_ENGINE_NUM_AVATARS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, num_avatars)==20568, "Check ENGINE_NUM_AVATARS offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_CONTROLLER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, controller_id)==64, "Check PLAYER_STATE_CONTROLLER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
static_assert(sizeof(MovementObject::_awake) == 4, "Global layout of MovementObject::_awake");
#include "tree_node.h"
static_assert(sizeof(AvatarControlManager::RemoteSlot)==8,"Engine record layout");
