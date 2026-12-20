// ABI storage, native library calls and class dispatch for Utility/binn_util.
// Game logic lives in ../src/utility/binn_util.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: binn_util.cpp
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
#include "binn_util.h"


#include <Online/Message/combat_messages.h>
#include <Online/Message/timed_slow_motion.h>
#include <Online/Message/lobby_control.h>
#include <Online/Message/pcs_assign_player_id.h>
#include <Online/Message/ping.h>
#include <Online/Message/pong.h>
#include <Online/Message/host_session_flag.h>
#include <Online/online.h>
#include <new>
#include <type_traits>

// Rust owns the message layouts. Keep these checks beside the native handles.
static_assert(std::is_trivially_copy_constructible<vec3>::value && sizeof(vec3) == 12, "vec3 ABI");
static_assert(sizeof(std::string) == 32 && alignof(std::string) == 8, "string ABI");
static_assert(sizeof(NetworkBone) == 64 && sizeof(RiggedObjectFrame) == 4104, "rig ABI");
static_assert(sizeof(OnlineMessageBase) == 8, "category ABI");
static_assert(int(OnlineMessageCategory::LEVEL_TRANSIENT) == 1 &&
              int(OnlineMessageCategory::LEVEL_PERSISTENT) == 2, "delivery categories");
#define LICH_MSG_SIZE(T, n) static_assert(sizeof(OnlineMessages::T) == n, #T " ABI")
LICH_MSG_SIZE(HitRequest, 120);
LICH_MSG_SIZE(HitResult, 56);
LICH_MSG_SIZE(ItemLaunch, 80);
LICH_MSG_SIZE(ItemHit, 184);
LICH_MSG_SIZE(AvatarCharacter, 48);
LICH_MSG_SIZE(ItemDrop, 16);
LICH_MSG_SIZE(ItemUnstick, 16);
LICH_MSG_SIZE(OwnerOverride, 28);
LICH_MSG_SIZE(TimedSlowMotion, 20);
LICH_MSG_SIZE(Ping, 24);
LICH_MSG_SIZE(Pong, 32);
LICH_MSG_SIZE(LobbyControl, 40);
LICH_MSG_SIZE(HostSessionFlag, 16);
LICH_MSG_SIZE(PCSAssignPlayerID, 12);
#undef LICH_MSG_SIZE

extern "C" void lich_message_construct_string(void* mem);
extern "C" void lich_message_assign_string(std::string* dst, const std::string* src);
extern "C" void lich_message_destroy_string(std::string* value);
extern "C" void lich_message_write_string(binn* b, const char* key, const std::string* value);
extern "C" void lich_message_read_string(binn* b, const char* key, std::string* value);
extern "C" Online* lich_message_online();
extern "C" size_t lich_message_string_size(const std::string* text);
extern "C" void lich_message_pong(Online* online, Peer* peer, uint32_t id, double sent, double now);
extern "C" ClockSync* lich_message_clock(Peer* peer);
extern "C" float* lich_message_ping(Peer* peer);
extern "C" OnlineSession* lich_message_session(Online* online);
extern "C" PlayerID* lich_message_local(OnlineSession* session);
extern "C" void lich_message_flag(OnlineSession* session, OnlineFlags flag, bool value);

namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PEER_CLOCK { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, clock)==72, "Check PEER_CLOCK offset"); } }
namespace { namespace check_PEER_CURRENT_PING_DELTA { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, current_ping_delta)==68, "Check PEER_CURRENT_PING_DELTA offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_LOCAL_PLAYER_ID { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, local_player_id)==0, "Check ONLINE_SESSION_LOCAL_PLAYER_ID offset"); } }
namespace { namespace check_ONLINE_SESSION_HOST_SESSION_FLAGS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, host_session_flags)==840, "Check ONLINE_SESSION_HOST_SESSION_FLAGS offset"); } }
