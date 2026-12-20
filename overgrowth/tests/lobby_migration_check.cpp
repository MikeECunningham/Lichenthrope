// SPDX-License-Identifier: Apache-2.0
// Rehearse each side of the handoff against a manual clock. The adapter
// receives real JsonCpp payloads, fake connections and no transport handles.
#define USE_GNS_NETWORK_FRAMEWORK 1
#include <JSON/json.h>
#include <chrono>
#include <random>
#include <map>
#include <set>
#include <iomanip>
#include <sstream>
#include <iostream>
#include <atomic>
#include <cstdlib>

void* og_malloc(size_t n,unsigned char){return std::malloc(n);}
void og_free(void* p){std::free(p);}
using PeerID=uint8_t;
using PlayerID=uint32_t;
using NetConnectionID=unsigned;
using Value=Json::Value;
struct Member {PlayerID player_id;PeerID peer_id;};
struct Peer {PeerID peer_id;NetConnectionID conn_id;};
struct Session {std::map<PlayerID,Member> player_states;std::vector<Peer> connected_peers{{1,101},{2,102}};};
std::string encode(const Value& v){return Json::FastWriter().write(v);}
Value decode(const std::string& s){Value v;Json::Reader().parse(s,v,false);return v;}
static double tick=0;
static unsigned nonce=0;
std::string test_secret(){return std::string(58,'X')+std::to_string(++nonce);}
struct NetFramework{
    std::string state;
    static unsigned DefaultPort(){return 9999;}
    bool RemoteAddress(unsigned id,std::string* ip,uint64_t* steam){
        *ip=std::to_string(id);*steam=0;return true;
    }
    bool BeginMigrationListener(const std::string&){std::cout<<"listen\n";return true;}
    void BeginMigrationProbe(const std::string& addr,uint64_t,const std::string&){std::cout<<"probe "<<addr<<"\n";}
    void StopMigrationProbes(){state.clear();std::cout<<"end probe\n";}
    std::string MigrationReply()const{return state;}
    void SetMigrationReply(const std::string& v){state=v;std::cout<<"reply "<<v<<"\n";}
};
struct SteamNetworkingIPAddr{
    std::string ip;
    unsigned m_port;
    static constexpr size_t k_cchMaxString=100;
    void Clear(){ip.clear();}
    bool ParseString(const char* txt){ip=txt;return !ip.empty();}
    void ToString(char* dst,size_t n,bool){std::snprintf(dst,n,"%s:%u",ip.c_str(),m_port);}
};
namespace SessionMods {
    enum class Scope {Handoff};
    bool Validate(const Value& mods,Scope,std::string&){return mods.isObject();}
}
namespace OnlineMessages {struct LobbyControl{};}
struct Online{
    Session store;
    Session* online_session=&store;
    NetFramework net;
    std::atomic<bool> lobby_migration_transport_lost_{false};
    bool hosting=true,client=false;
    PeerID origin=255;
    std::string packet;
    std::vector<Member> local;
    std::vector<Peer> peers{{1,101},{2,102}};
    bool IsHosting()const{return hosting;}
    bool IsClient()const{return client;}
    bool IsActive()const{return hosting||client;}
    bool LobbyWaiting()const{return true;}
    bool IsAwaitingShutdown()const{return false;}
    bool CanPromoteLobbyHost(PlayerID p,PlayerID actor)const{return p==12&&actor==255;}
    PlayerID LobbyHostPlayerID()const{return 255;}
    PeerID LocalPeerID()const{return origin;}
    auto GetLocalPlayerStates()const{return local;}
    Peer* GetPeerFromID(PeerID id){
        static Peer host{0,999};
        if (!id)return &host;
        for(auto& p:peers) if(p.peer_id==id)return &p;
        return nullptr;
    }
    auto GetPeers()const{return peers;}
    template<class T>void Send(const std::string& s){packet=s;std::cout<<"broadcast "<<encode(decode(s));}
    template<class T>void SendTo(unsigned who,const std::string& s){packet=s;std::cout<<"to "<<who<<" "<<encode(decode(s));}
    void SubmitLobbyRequest(const std::string& s){Send<OnlineMessages::LobbyControl>(s);}
    void StopMultiplayer(){
        std::cout<<"stop\n";OnLobbySessionStopping();hosting=false;client=false;
    }
    void StartHostingMultiplayer(){std::cout<<"start\n";hosting=true;}
    void OpenToFriends(bool){std::cout<<"open\n";}
    void ConnectP2P(uint64_t id){std::cout<<"steam "<<id<<" "<<MigrationJoinToken()<<"\n";client=true;}
    void ConnectByIPAddress(const std::string& addr){std::cout<<"ip "<<addr<<" "<<MigrationJoinToken()<<"\n";client=true;}
    bool RestoreMigratedPeer(PeerID n,PeerID old){std::cout<<"bind "<<int(n)<<" "<<int(old)<<"\n";return n!=9;}
    std::string ExportLobbyForMigration(){return R"({"decision_host":255,"saved_mods":{"sensitive":true},"players":[{"id":9,"peer":2},{"id":13,"peer":2},{"id":46,"peer":2,"bot":true}]})";}
    bool RestoreLobbyForMigration(const std::string& s,PeerID origin,unsigned target){
        std::cout<<"restore "<<unsigned(origin)<<" "<<target<<" "<<encode(decode(s));return true;
    }
    std::string LobbyMigrationStatus()const;
    bool LobbyMigrationBusy()const;
    unsigned MigrationOriginPeer()const;
    std::string MigrationJoinToken()const;
    void ConfigureClientMigrationHandshake(const std::string&,PeerID);
    void OnLobbySessionStopping();
    bool BeginLobbyHostMigration(PlayerID,PlayerID);
    bool AdmitMigratingPeer(PeerID,const std::string&,PeerID);
    bool HandleLobbyMigrationControl(PeerID,const std::string&);
    void UpdateLobbyHostMigration();
    void update(double t){
        tick=t;UpdateLobbyHostMigration();
        std::cout<<t<<" "<<LobbyMigrationBusy()<<" "<<LobbyMigrationStatus()<<"\n";
    }
};
#include "migration_impl.inc"
int main(){
    Online g;
    g.store.player_states[12]={12,1};
    std::cout<<g.BeginLobbyHostMigration(12,255)<<"\n";g.update(0);
    Value prepare=decode(g.packet);
    auto control=[&](std::string op){
        Value v;v["action"]="handoff_"+op;v["secret"]=prepare["secret"];return v;
    };
    auto listener=control("listener");
    listener["ok"]=true;
    listener["token"]=prepare["join_token"];
    g.HandleLobbyMigrationControl(1,encode(listener));
    Value client=decode(g.packet);
    auto ready=control("ready");
    ready["token"]=client["join_token"];
    g.net.state="ready";g.update(1);
    g.HandleLobbyMigrationControl(2,encode(ready));g.update(2);
    auto commit=decode(g.packet);
    g.net.state="joined";g.update(3);
    // Old host lost its new connection and must become the server again.
    g.lobby_migration_transport_lost_=true;g.OnLobbySessionStopping();g.update(4);g.update(5);
    std::cout<<g.AdmitMigratingPeer(4,ready["token"].asString(),2)<<"\n";
    g.update(6);
    g.OnLobbySessionStopping();
    // Candidate side, including a failed seat bind, retry and duplicate.
    g.client=true;g.hosting=false;g.origin=1;
    g.HandleLobbyMigrationControl(0,encode(prepare));
    g.HandleLobbyMigrationControl(0,encode(commit));
    g.update(7);
    for (int peer:{9,4,6}) std::cout<<g.AdmitMigratingPeer(peer,ready["token"].asString(),2)<<"\n";
    g.update(8);
    for(const auto& row:prepare["tokens"])if(row["peer"].asUInt()==255)
        std::cout<<g.AdmitMigratingPeer(3,row["token"].asString(),255)<<"\n";
    g.update(9);g.update(10);g.OnLobbySessionStopping();
    // Ordinary client, complete recovery needs both local controllers.
    g.client=true;g.hosting=false;g.origin=2;
    g.HandleLobbyMigrationControl(0,encode(client));
    g.net.state="ready";g.update(11);g.update(12);
    g.HandleLobbyMigrationControl(0,encode(commit));
    g.update(12.2);g.update(12.7);g.update(38);
    g.lobby_migration_transport_lost_=true;g.OnLobbySessionStopping();
    g.client=false;g.update(38.3);g.update(38.6);
    g.local={{9,1}};g.update(39);
    g.local.push_back({13,1});g.update(40);
    // No listener answered.
    g.client=false;g.hosting=true;g.origin=255;
    g.BeginLobbyHostMigration(12,255);g.update(41);g.update(61);
}
