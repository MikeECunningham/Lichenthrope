// Apache-2.0. Compile-time contracts for the Rust lobby admission code.
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Objects/movementobject.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <Online/Message/pcs_loading_completed_message.h>
#include <Online/Message/pcs_client_parameters_message.h>
#include <Internal/modloading.h>
#include <Internal/filesystem.h>
#include <new>
using namespace OnlineMessages;
using Bindings=std::map<std::string,uint8_t>;
using Names=std::vector<std::string>;
using Screens=std::vector<int>;
static_assert(sizeof(PlayerState)==72 && offsetof(PlayerState,playername)==24 &&
              offsetof(PlayerState,object_id)==56 && offsetof(PlayerState,camera_id)==68,
              "PlayerState");
static_assert(sizeof(Bindings)==48 && sizeof(Names)==24 && sizeof(Screens)==24,"STL ABI");
static_assert(static_cast<int>(ConnectionClosedReason::BAD_REQUEST)==2000, "bad request");
static_assert(sizeof(std::_Rb_tree_node<Bindings::value_type>)==72 &&
              offsetof(Bindings::value_type,second)==32, "action table");
static_assert(sizeof(ModInstance::Campaign)==1168 && sizeof(ModInstance::Level)==824 &&
              offsetof(ModInstance::Campaign,levels)==928 &&
              offsetof(ModInstance::Level,path)==355 &&
              offsetof(ModInstance::Level,id)==0, "level catalog");
// Native layout assertions
#include <Online/Message/set_player_state.h>
#include <Online/Message/pcs_client_parameters_message.h>
#include <Online/Message/pcs_session_parameters_message.h>
#include <Online/Message/pcs_file_transfer_metadata_message.h>
static_assert(sizeof(OnlineMessages::SetPlayerState)==80,"SetPlayerState");
static_assert(sizeof(OnlineMessages::PCSClientParametersMessage)==160,"PCSClientParametersMessage");
static_assert(sizeof(OnlineMessages::PCSSessionParametersMessage)==64,"PCSSessionParametersMessage");
static_assert(sizeof(OnlineMessages::PCSFileTransferMetadataMessage)==80,"PCSFileTransferMetadataMessage");
