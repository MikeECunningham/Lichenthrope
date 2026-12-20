// ABI storage, native library calls and class dispatch for Network/asnetwork.
// Game logic lives in ../src/network/asnetwork.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: asnetwork.cpp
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
#include "asnetwork.h"

#include <Logging/logdata.h>

#include <SDL_net.h>

#include <algorithm>




namespace { namespace check_AS_NETWORK_SOCKETSET { using lc_type=ASNetwork; static_assert(__builtin_offsetof(lc_type, socketset)==80, "Check AS_NETWORK_SOCKETSET offset"); } }
namespace { namespace check_AS_NETWORK_SOCKET_ID_COUNTER { using lc_type=ASNetwork; static_assert(__builtin_offsetof(lc_type, socket_id_counter)==24, "Check AS_NETWORK_SOCKET_ID_COUNTER offset"); } }
namespace { namespace check_AS_NETWORK_SOCKETS { using lc_type=ASNetwork; static_assert(__builtin_offsetof(lc_type, sockets)==32, "Check AS_NETWORK_SOCKETS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, SocketData>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SOCKET_DATA_SOCKET { using lc_type=SocketData; static_assert(__builtin_offsetof(lc_type, socket)==0, "Check SOCKET_DATA_SOCKET offset"); } }
namespace { namespace check_SOCKET_DATA_USED { using lc_type=SocketData; static_assert(__builtin_offsetof(lc_type, used)==16, "Check SOCKET_DATA_USED offset"); } }
namespace { namespace check_SOCKET_DATA_BUF { using lc_type=SocketData; static_assert(__builtin_offsetof(lc_type, buf)==24, "Check SOCKET_DATA_BUF offset"); } }
namespace { namespace check_SOCKET_DATA_VALID { using lc_type=SocketData; static_assert(__builtin_offsetof(lc_type, valid)==8, "Check SOCKET_DATA_VALID offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, SocketData>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_AS_NETWORK_CALLBACKS { using lc_type=ASNetwork; static_assert(__builtin_offsetof(lc_type, callbacks)==0, "Check AS_NETWORK_CALLBACKS offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ASNetworkCallback *) == 8, "Element size for ASNetworkCallback *");

#include "tree_node.h"
static_assert(sizeof(SocketData)==152 && alignof(SocketData)==8,"Session record layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(network, as_network_callback_incoming_tcp_data, ASNetworkCallback, &ASNetworkCallback::IncomingTCPData, LichField::none, LichField::word, LichField::address, LichField::wide);

static_assert(sizeof(SocketData)==152, "Plain assignment for SocketData");
