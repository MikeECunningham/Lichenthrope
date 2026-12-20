// ABI storage, native library calls and class dispatch for Online/online_connection_states.
// Game logic lives in ../src/online/online_connection_states.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: online_connection_states.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#include "online_connection_states.h"

#include <Online/online.h>
#include <Online/online_utility.h>

#include <Main/engine.h>
#include <Version/version.h>

namespace {
struct Field {
    const char* data;
    size_t size;
    Field(const std::string& value);
};
struct Inputs {
    Field name,remote_version,host_version,remote_mods,host_mods;
    int remote_build,host_build;
    bool version_requested,received_version,received_params,finished_loading;
    bool waiting,level_present,force_start,migration_busy,migration_join,late,client_older,valid_name;
};
enum Action {
    VersionQuery, SessionParameters, LevelFile, LevelMetadata, GetPeer, AssignId, Rename, RestorePeer,
    AddParty, Log, LocalChat, PublicChat, ClientOutdated, HostOutdated, ModsMismatch, Disconnect,
    LateDisabled, LobbyFull, AssignAvatars, CompleteLoad, Broadcast, PlayerList, CurrentState
};
enum Phase { CheckVersion, Handshake, Lobby, Sync, Waiting, Established, Suspended };
using Emit = int (*)(PendingConnection*,int,Field);
extern "C" int lich_connect_step(int,bool,const Inputs*,PendingConnection*,Emit);
static_assert(sizeof(Field) == 16 && std::is_trivially_copyable<Field>::value, "host callback layout");
class PendingAdapter final: public BaseState<PendingConnection> {
    int phase;
    void Step(bool initial);
public:
    BaseState<PendingConnection>* OnUpdate() override;
};
}
BaseState<PendingConnection>* LichPending(int initial);

namespace { namespace check_FIELD_DATA { using lc_type=Field; static_assert(__builtin_offsetof(lc_type, data)==0, "Check FIELD_DATA offset"); } }
namespace { namespace check_FIELD_SIZE { using lc_type=Field; static_assert(__builtin_offsetof(lc_type, size)==8, "Check FIELD_SIZE offset"); } }
namespace { namespace check_PENDING_CONNECTION_NET_CONNECTION_ID { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, net_connection_id)==0, "Check PENDING_CONNECTION_NET_CONNECTION_ID offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_BINDING_ID_MAP { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, binding_id_map_)==896, "Check ONLINE_SESSION_BINDING_ID_MAP offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_id)==2696, "Check ONLINE_CAMPAIGN_ID offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_PLAYER_ID { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, player_id)==200, "Check PENDING_CONNECTION_PLAYER_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_PLAYER_NAME { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, player_name)==48, "Check PENDING_CONNECTION_PLAYER_NAME offset"); } }
namespace { namespace check_PENDING_CONNECTION_MIGRATION_TOKEN { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, migration_token)==128, "Check PENDING_CONNECTION_MIGRATION_TOKEN offset"); } }
namespace { namespace check_PENDING_CONNECTION_MIGRATION_ORIGIN_PEER { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, migration_origin_peer)==160, "Check PENDING_CONNECTION_MIGRATION_ORIGIN_PEER offset"); } }
namespace { namespace check_PENDING_CONNECTION_LOCAL_NAMES { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, local_names)==80, "Check PENDING_CONNECTION_LOCAL_NAMES offset"); } }
namespace { namespace check_PENDING_CONNECTION_LOCAL_SCREENS { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, local_screens)==104, "Check PENDING_CONNECTION_LOCAL_SCREENS offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_BASE_STATE_ACTOR { using lc_type=BaseState<PendingConnection>; static_assert(__builtin_offsetof(lc_type, actor)==8, "Check BASE_STATE_ACTOR offset"); } }
namespace { namespace check_PENDING_ADAPTER_PHASE { using lc_type=PendingAdapter; static_assert(__builtin_offsetof(lc_type, phase)==16, "Check PENDING_ADAPTER_PHASE offset"); } }
namespace { namespace check_PENDING_CONNECTION_RECEIVED_VERSION { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, received_version)==41, "Check PENDING_CONNECTION_RECEIVED_VERSION offset"); } }
namespace { namespace check_PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, received_client_params)==42, "Check PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS offset"); } }
namespace { namespace check_INPUTS_NAME { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, name)==0, "Check INPUTS_NAME offset"); } }
namespace { namespace check_INPUTS_REMOTE_VERSION { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, remote_version)==16, "Check INPUTS_REMOTE_VERSION offset"); } }
namespace { namespace check_PENDING_CONNECTION_OO_VERSION { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, oo_version)==8, "Check PENDING_CONNECTION_OO_VERSION offset"); } }
namespace { namespace check_INPUTS_HOST_VERSION { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, host_version)==32, "Check INPUTS_HOST_VERSION offset"); } }
namespace { namespace check_INPUTS_REMOTE_MODS { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, remote_mods)==48, "Check INPUTS_REMOTE_MODS offset"); } }
namespace { namespace check_PENDING_CONNECTION_ACTIVE_MODS_STRING { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, active_mods_string)==168, "Check PENDING_CONNECTION_ACTIVE_MODS_STRING offset"); } }
namespace { namespace check_INPUTS_HOST_MODS { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, host_mods)==64, "Check INPUTS_HOST_MODS offset"); } }
namespace { namespace check_INPUTS_REMOTE_BUILD { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, remote_build)==80, "Check INPUTS_REMOTE_BUILD offset"); } }
namespace { namespace check_PENDING_CONNECTION_BUILD_ID { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, build_id)==4, "Check PENDING_CONNECTION_BUILD_ID offset"); } }
namespace { namespace check_INPUTS_HOST_BUILD { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, host_build)==84, "Check INPUTS_HOST_BUILD offset"); } }
namespace { namespace check_INPUTS_VERSION_REQUESTED { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, version_requested)==88, "Check INPUTS_VERSION_REQUESTED offset"); } }
namespace { namespace check_PENDING_CONNECTION_VERSION_REQUESTED { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, version_requested)==40, "Check PENDING_CONNECTION_VERSION_REQUESTED offset"); } }
namespace { namespace check_INPUTS_RECEIVED_VERSION { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, received_version)==89, "Check INPUTS_RECEIVED_VERSION offset"); } }
namespace { namespace check_INPUTS_RECEIVED_PARAMS { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, received_params)==90, "Check INPUTS_RECEIVED_PARAMS offset"); } }
namespace { namespace check_INPUTS_FINISHED_LOADING { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, finished_loading)==91, "Check INPUTS_FINISHED_LOADING offset"); } }
namespace { namespace check_PENDING_CONNECTION_FINISHED_LOADING { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, finished_loading)==204, "Check PENDING_CONNECTION_FINISHED_LOADING offset"); } }
namespace { namespace check_INPUTS_WAITING { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, waiting)==92, "Check INPUTS_WAITING offset"); } }
namespace { namespace check_INPUTS_LEVEL_PRESENT { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, level_present)==93, "Check INPUTS_LEVEL_PRESENT offset"); } }
namespace { namespace check_INPUTS_FORCE_START { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, force_start)==94, "Check INPUTS_FORCE_START offset"); } }
namespace { namespace check_INPUTS_MIGRATION_BUSY { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, migration_busy)==95, "Check INPUTS_MIGRATION_BUSY offset"); } }
namespace { namespace check_INPUTS_MIGRATION_JOIN { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, migration_join)==96, "Check INPUTS_MIGRATION_JOIN offset"); } }
namespace { namespace check_INPUTS_LATE { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, late)==97, "Check INPUTS_LATE offset"); } }
namespace { namespace check_INPUTS_CLIENT_OLDER { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, client_older)==98, "Check INPUTS_CLIENT_OLDER offset"); } }
namespace { namespace check_INPUTS_VALID_NAME { using lc_type=Inputs; static_assert(__builtin_offsetof(lc_type, valid_name)==99, "Check INPUTS_VALID_NAME offset"); } }

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, unsigned char>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, unsigned char>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, unsigned char>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(PendingAdapter)==24 && alignof(PendingAdapter)==8);
