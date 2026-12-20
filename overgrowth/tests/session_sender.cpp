// SPDX-License-Identifier: Apache-2.0
// Only for the comparison fixture linked against the reference C++ Online.
// The playable client uses game/src/online/message/outgoing.rs.
#include <Main/engine.h>
#include <Sound/soundplayinfo.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <Version/version.h>
#include <Online/Message/pcs_build_version_message.h>
#include <Online/Message/pcs_client_parameters_message.h>
#include <Online/Message/pcs_loading_completed_message.h>
#include <Online/Message/chat_entry_message.h>

using namespace OnlineMessages;
extern "C" {
void lich_sync_sound_group(SoundGroupRef* out, AssetManager* manager, const std::string* name) {
    *out = manager->LoadSync<SoundGroup>(*name);
}
void lich_send_build(Online* net, Peer* peer) {
    net->SendTo<PCSBuildVersionMessage>(peer->conn_id, GetBuildID(), GetNetworkVersion());
}
void lich_send_client(Online* net) {
    net->Send<PCSClientParametersMessage>(OnlineUtility::GetPlayerName(), OnlineUtility::GetActiveModsString());
}
void lich_signal_loaded(Online* net) { net->Send<PCSLoadingCompletedMessage>(); }
void lich_send_chat(Online* net, const std::string* entry) { net->Send<ChatEntryMessage>(*entry); }
}

// Apache-2.0. Storage, C++ template calls and inline members only.
#include <Main/engine.h>
#include <Game/level.h>
#include <Main/scenegraph.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <Editors/map_editor.h>
#include <Version/version.h>
#include <Logging/logdata.h>
#include <Online/Message/chat_entry_message.h>
#include <Online/Message/pcs_loading_completed_message.h>
#include <Online/Message/pcs_build_version_message.h>
using namespace OnlineMessages;
extern "C" {
int lich_sender(Online* online,PeerID id){return online->ApiPlayerID(id);}
bool lich_waiting(Online* online){return online->LobbyWaiting();}
const std::string* lich_online_level(Online* online){return &online->level_name;}
void lich_apply_version(OnlineSession* session,PeerID peer,PCSBuildVersionMessage* m){
    session->client_connection_manager.ApplyPackage(peer,m);
}
void lich_apply_loaded(OnlineSession* session,PeerID peer,PCSLoadingCompletedMessage* m){
    session->client_connection_manager.ApplyPackage(peer,m);
}
void lich_forget_player(OnlineSession* session,uint32_t id){session->player_states.erase(id);}
const std::string* lich_chat_player(OnlineSession* session,PeerID id){
    auto it=session->player_states.find(id);
    return it==session->player_states.end() ? nullptr : &it->second.playername;
}
void lich_receive_chat(Online* online,const std::string* entry){ online->AddLocalChatMessage(*entry); }
void lich_test_log(const std::string* entry){LOGW<<"TestMessage Received and being Executed: "<<*entry<<std::endl;}
SceneGraph* lich_message_graph(){return Engine::Instance()->GetSceneGraph();}
int lich_entity_type(Object* obj){return static_cast<int>(obj->GetType());}
void lich_erase_object(SceneGraph* scene,Object* obj){scene->map_editor->RemoveObject(obj,scene,true);}
void lich_enable_object(Object* obj,bool enabled){obj->SetEnabled(enabled);}
void lich_follow_speed(float scale){Engine::Instance()->FollowGameSpeed(scale);}
void lich_route_level(Online* online,SceneGraph* graph,const char* data,size_t count,
                      bool translate,const char* src,size_t n) {
    const bool old=online->delivering_network_level_message;
    online->delivering_network_level_message=true;
    const std::string body(data,count);
    graph->level->Message(std::string(src,n)+(translate?online->TranslateIDs(body,false):body));
    online->delivering_network_level_message=old;
}
}
