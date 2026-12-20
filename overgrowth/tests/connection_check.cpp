// SPDX-License-Identifier: Apache-2.0
// Compare emitted effects and their tick boundaries without opening sockets.
#include <cstdint>
#include <map>
#include <string>
#include <vector>
#include <iostream>
#include <Online/state_machine.h>

using PeerID=uint8_t;
using NetConnectionID=uint8_t;
using PlayerID=uint32_t;
#include "actor.inc"

#define LOGI std::cout
const std::string& GetNetworkVersion(){static const std::string version("match");return version;}
bool IsNetworkVersionCompatible(const std::string& v){return v==GetNetworkVersion();}
int GetBuildID(){return 15;}
namespace OnlineUtility{
    int CompareVersions(const std::string& a,const std::string& b){return a.compare(b);}
    bool IsValidPlayerName(const std::string& v){return v.size()>=3;}
    std::string GetActiveModsString(){return "enabled";}
}
enum class ConnectionClosedReason{
    CLIENT_OUTDATED,SERVER_OUTDATED,MOD_MISMATCH,DISCONNECTED,LATE_JOIN_DISABLED,LOBBY_FULL
};
namespace OnlineMessages {
    enum {PCSBuildVersionRequestMessage,PCSSessionParametersMessage,PCSFileTransferMetadataMessage,
        PCSAssignPlayerID,PCSLoadingCompletedMessage,SetPlayerState};
}
struct Session{
    int binding_id_map_=0;
    std::map<int,int> player_states{{1,23},{2,34}};
};
struct Peer{PeerID peer_id=7;};
struct Online{
    static Online* Instance(){static Online instance;return &instance;}
    Session session;
    Session* online_session=&session;
    Peer p;
    std::string level_name,campaign_id;
    bool waiting=true,migrating=false,accept=true,present=true,force=false,late=true;
    bool LobbyMigrationBusy(){return migrating;}
    bool LobbyWaiting(){return waiting;}
    bool ForceMapStartOnLoad(){return force;}
    bool LobbyAllowLatecomers(){return late;}
    bool AdmitMigratingPeer(PeerID,const std::string&,PeerID){std::cout<<"restore\n";return accept;}
    bool EstablishPeerPlayers(PeerID,const std::vector<std::string>& names,const std::vector<int>&){
        std::cout<<"admit "<<names.front()<<" "<<names.size()<<"\n";return accept;
    }
    Peer* GetPeerFromConnection(NetConnectionID){return present?&p:nullptr;}
    void AssignPeerAvatars(PeerID id){std::cout<<"avatars "<<int(id)<<"\n";}
    void BroadcastLobby(){std::cout<<"broadcast\n";}
    void AddLocalChatMessage(const std::string& msg){std::cout<<"local "<<msg<<"\n";}
    void SendRawChatMessage(const std::string& msg){std::cout<<"chat "<<msg<<"\n";}
    void SendLevelFile(NetConnectionID,const std::string& name){std::cout<<"level "<<name<<"\n";}
    void GenerateStateForNewConnection(NetConnectionID){std::cout<<"stream\n";}
    void CloseConnection(NetConnectionID,ConnectionClosedReason reason){std::cout<<"disconnect "<<int(reason)<<"\n";}
    template<int Kind>void Send(){std::cout<<"send "<<Kind<<"\n";}
    template<int Kind,class... Args>void SendTo(NetConnectionID,Args...){std::cout<<"sendto "<<Kind<<"\n";}
};
#include "client_impl.inc"
int main(){
    for (int trial=0;trial<14;trial++){
        auto& game=*Online::Instance();
        game.level_name.clear();
        game.migrating=trial==7||trial==8||trial==9;
        game.late=trial!=10;
        game.present=trial!=11;
        game.accept=trial!=9&&trial!=10&&trial!=12;
        game.waiting=game.late;
        game.force=false;
#ifdef ADAPTER
        auto* first=LichPending(0);
#else
        auto* first=new StateVersionCheck();
#endif
        StateMachine<PendingConnection> sm(first,PendingConnection(1,trial==1));
        auto& actor=sm.actor;
        actor.player_name=trial==6?"?":"Rabbit";
        if (trial==13) actor.local_names={"One","Two"};
        actor.oo_version=trial==2?"":trial==3?"new":"match";
        actor.build_id=trial==4?17:15;
        actor.active_mods_string=trial==5?"bad":"enabled";
        if (trial==8||trial==9)actor.migration_token="credential";
        std::cout<<"trial "<<trial<<"\n";
        for(int frame=0;frame<14;frame++){
            std::cout<<"tick "<<frame<<"\n";
            actor.received_version=frame>=2;
            actor.received_client_params=frame>=4;
            if (frame==5)game.waiting=false;
            if (frame==6)game.level_name="map";
            actor.finished_loading=frame>=8;
            game.force=frame>=10;
            sm.Update();
        }
    }
}
