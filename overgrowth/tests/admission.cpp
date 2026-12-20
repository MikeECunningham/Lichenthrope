// Only for sound_check.py, whose original message fixture links the
// pre-port C++ game in place of the Rust game crate. Never linked into play.
// Apache-2.0. The engine owns the lobby, campaign catalog and STL containers.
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
extern "C" {
PlayerState* lich_reset_slot(OnlineSession* session,uint32_t player){
    auto& slot=session->player_states[player];
    slot=PlayerState();
    return &slot;
}
bool lich_spawned_avatar(Object* obj){return obj->created_on_the_fly;}
void lich_exclude_avatar(Object* obj){obj->exclude_from_save=true;obj->exclude_from_undo=true;}
void lich_release_avatar(MovementObject* actor){
    actor->is_player=false;actor->controlled=false;actor->controller_id=-1;actor->camera_id=0;
}
void lich_bind_init(void* p){new (p) Bindings;}
void lich_bind_free(Bindings* b){b->~map();}
void lich_bind_reset(Bindings* b){b->clear();}
void lich_bind_assign(Bindings* b,const Bindings* other){*b=*other;}
void lich_bind_insert(Bindings* b,const char* key,uint8_t value){b->emplace(key,value);}
void lich_bind_each(const Bindings* b,void* ctx,void (*emit)(void*,const char*,uint8_t)){
    for(auto& it:*b)emit(ctx,it.first.c_str(),it.second);
}
void lich_reset_bindings(OnlineSession* session,const Bindings* b,bool compact){
    session->binding_id_map_=*b;
    session->host_supports_compact_camera=compact;
}
void lich_bad_request(Online* net,Peer* p){
    net->CloseConnection(p->conn_id,ConnectionClosedReason::BAD_REQUEST);
}
void lich_names_local(Names* names,Screens* screens,std::string* token,uint8_t* origin){
    auto* net=Online::Instance();
    *names=net->LocalLobbyNames();
    *screens=net->LocalLobbyScreens();
    *token=net->MigrationJoinToken();
    *origin=static_cast<uint8_t>(net->MigrationOriginPeer());
}
void lich_names_init(void* names,void* screens){new (names) Names;new (screens) Screens;}
void lich_names_free(Names* names,Screens* screens){names->~vector();screens->~vector();}
size_t lich_names_view(const Names* names,const std::string** ptr){*ptr=names->data();return names->size();}
size_t lich_screens_view(const Screens* screens,const int** ptr){*ptr=screens->data();return screens->size();}
void lich_names_clear(Names* names,Screens* screens){names->clear();screens->clear();}
void lich_names_add(Names* names,const char* data,size_t n){names->emplace_back(data,n);}
void lich_screens_add(Screens* screens,int screen){screens->push_back(screen);}
void lich_accept_client(OnlineSession* session,PeerID peer,PCSClientParametersMessage* args){
    session->client_connection_manager.ApplyPackage(peer,args);
}
std::string* lich_preload_name(Online* net){return &net->preloaded_level;}
bool* lich_preloaded(Online* net){return &net->preload_loaded;}
void lich_set_level(Online* net,const std::string* name,const std::string* campaign){
    net->level_name=*name;
    net->campaign_id=*campaign;
}
void lich_reset_avatars(OnlineSession* session){session->free_avatars.clear();}
void lich_assigned_file(Online* net,const std::string* name,std::string* file){
    *file=net->ReceivedLevel(*name);
}
void lich_catalog_levels(const std::string* campaign,void* context,
                         void (*emit)(void*,const std::string*,const std::string*)){
    auto lookup=*campaign;
    const auto data=ModLoading::Instance().GetCampaign(lookup);
    for(const auto& level:data.levels){
        const std::string name=level.path.str();
        const std::string id=level.id.str();
        emit(context,&name,&id);
    }
}
bool lich_has_map(const std::string* name){return FileExists(*name,kAnyPath);}
void lich_menu_request(const std::string* command){Engine::Instance()->ScriptableUICallback(*command);}
void lich_map_error(const std::string* message){Engine::Instance()->QueueErrorMessage("Error",*message);}
}
