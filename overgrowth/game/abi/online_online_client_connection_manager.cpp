// ABI storage, native library calls and class dispatch for Online/online_client_connection_manager.
// Game logic lives in ../src/online/online_client_connection_manager.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: online_client_connection_manager.cpp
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
#include "online_client_connection_manager.h"

#include <Online/online_datastructures.h>
#include <Online/online_connection_states.h>

#include <Online/Message/pcs_build_version_message.h>
#include <Online/Message/pcs_loading_completed_message.h>
#include <Online/Message/pcs_client_parameters_message.h>

#include <Online/online.h>

BaseState<PendingConnection>* LichPending(int);
namespace {
struct PartyMember {uint32_t local; PeerID peer;};
extern "C" int lich_connect_initial(bool,bool,PeerID,const PartyMember*,size_t,size_t*);
extern "C" void lich_connect_order(PeerID*,size_t);
}

namespace { namespace check_CLIENT_CONNECTION_MANAGER_CONNECTION_STATES { using lc_type=ClientConnectionManager; static_assert(__builtin_offsetof(lc_type, connection_states)==0, "Check CLIENT_CONNECTION_MANAGER_CONNECTION_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned char, StateMachine<PendingConnection>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_STATE_MACHINE_ACTOR { using lc_type=StateMachine<PendingConnection>; static_assert(__builtin_offsetof(lc_type, actor)==16, "Check STATE_MACHINE_ACTOR offset"); } }
namespace { namespace check_PENDING_CONNECTION_FINISHED_LOADING { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, finished_loading)==204, "Check PENDING_CONNECTION_FINISHED_LOADING offset"); } }
namespace { namespace check_PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, finished_sending_persistent_queue)==205, "Check PENDING_CONNECTION_FINISHED_SENDING_PERSISTENT_QUEUE offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTED_PEERS_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connected_peers_lock)==168, "Check ONLINE_SESSION_CONNECTED_PEERS_LOCK offset"); } }
namespace { namespace check_PARTY_MEMBER_LOCAL { using lc_type=PartyMember; static_assert(__builtin_offsetof(lc_type, local)==0, "Check PARTY_MEMBER_LOCAL offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PARTY_MEMBER_PEER { using lc_type=PartyMember; static_assert(__builtin_offsetof(lc_type, peer)==4, "Check PARTY_MEMBER_PEER offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTED_PEERS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connected_peers)==208, "Check ONLINE_SESSION_CONNECTED_PEERS offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_PLAYER_ID { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, player_id)==200, "Check PENDING_CONNECTION_PLAYER_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_PLAYER_NAME { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, player_name)==48, "Check PENDING_CONNECTION_PLAYER_NAME offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned char, StateMachine<PendingConnection>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PENDING_CONNECTION_RECEIVED_VERSION { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, received_version)==41, "Check PENDING_CONNECTION_RECEIVED_VERSION offset"); } }
namespace { namespace check_PCS_BUILD_VERSION_MESSAGE_BUILD_ID { using lc_type=OnlineMessages::PCSBuildVersionMessage; static_assert(__builtin_offsetof(lc_type, build_id)==8, "Check PCS_BUILD_VERSION_MESSAGE_BUILD_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_BUILD_ID { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, build_id)==4, "Check PENDING_CONNECTION_BUILD_ID offset"); } }
namespace { namespace check_PENDING_CONNECTION_OO_VERSION { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, oo_version)==8, "Check PENDING_CONNECTION_OO_VERSION offset"); } }
namespace { namespace check_PCS_BUILD_VERSION_MESSAGE_OO_VERSION { using lc_type=OnlineMessages::PCSBuildVersionMessage; static_assert(__builtin_offsetof(lc_type, oo_version)==16, "Check PCS_BUILD_VERSION_MESSAGE_OO_VERSION offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_PLAYER_NAME { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, player_name)==8, "Check PCS_CLIENT_PARAMETERS_MESSAGE_PLAYER_NAME offset"); } }
namespace { namespace check_PENDING_CONNECTION_ACTIVE_MODS_STRING { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, active_mods_string)==168, "Check PENDING_CONNECTION_ACTIVE_MODS_STRING offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_ENABLED_MODS_STRING { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, enabled_mods_string)==40, "Check PCS_CLIENT_PARAMETERS_MESSAGE_ENABLED_MODS_STRING offset"); } }
namespace { namespace check_PENDING_CONNECTION_LOCAL_NAMES { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, local_names)==80, "Check PENDING_CONNECTION_LOCAL_NAMES offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_NAMES { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, local_names)==72, "Check PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_NAMES offset"); } }
namespace { namespace check_PENDING_CONNECTION_LOCAL_SCREENS { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, local_screens)==104, "Check PENDING_CONNECTION_LOCAL_SCREENS offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_SCREENS { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, local_screens)==96, "Check PCS_CLIENT_PARAMETERS_MESSAGE_LOCAL_SCREENS offset"); } }
namespace { namespace check_PENDING_CONNECTION_MIGRATION_TOKEN { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, migration_token)==128, "Check PENDING_CONNECTION_MIGRATION_TOKEN offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_TOKEN { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, migration_token)==120, "Check PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_TOKEN offset"); } }
namespace { namespace check_PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_ORIGIN_PEER { using lc_type=OnlineMessages::PCSClientParametersMessage; static_assert(__builtin_offsetof(lc_type, migration_origin_peer)==152, "Check PCS_CLIENT_PARAMETERS_MESSAGE_MIGRATION_ORIGIN_PEER offset"); } }
namespace { namespace check_PENDING_CONNECTION_MIGRATION_ORIGIN_PEER { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, migration_origin_peer)==160, "Check PENDING_CONNECTION_MIGRATION_ORIGIN_PEER offset"); } }
namespace { namespace check_PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS { using lc_type=PendingConnection; static_assert(__builtin_offsetof(lc_type, received_client_params)==42, "Check PENDING_CONNECTION_RECEIVED_CLIENT_PARAMS offset"); } }
static_assert(sizeof(StateMachine<PendingConnection>)==224 &&
    sizeof(PendingConnection)==208 && __builtin_offsetof(StateMachine<PendingConnection>,current_state)==0 &&
    __builtin_offsetof(StateMachine<PendingConnection>,start_state)==8 &&
    __builtin_offsetof(PendingConnection,version_requested)==40 &&
    __builtin_offsetof(PendingConnection,net_connection_id)==0,
    "Pending peer storage");
