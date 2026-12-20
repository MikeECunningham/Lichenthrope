// SPDX-License-Identifier: Apache-2.0
// The transport remains the source of peer IDs and addresses. Effects are
// performed only after Rust releases its lock: stopping the engine can call
// OnLobbySessionStopping and requesting a snapshot queries the current phase.
namespace {
using J = Json::Value;
struct Text {
    const char* ptr;
    size_t len;
    Text(const std::string& s):ptr(s.data()),len(s.size()){}
    std::string str() const {return len?std::string(ptr,len):std::string();}
};
struct Return {
    void* context;
    void (*write)(void*,Text);
};
struct Adapter {
    Online* online;
    NetFramework* transport;
};
enum Effect {
    Discover, RememberHost, Listen, Port, Submit, Broadcast, Direct,
    Probe, Reply, StopProbes, Restore, Join, Stop, Admit, Invite
};
enum Event { Begin, Control, Update, Stopping, Admission };
using Apply = void (*)(Adapter*,int,Text,Return);
extern "C" {
unsigned lich_transfer_flags();
unsigned lich_transfer_origin();
void lich_transfer_handshake(Text,PeerID);
void lich_transfer_text(bool,Return);
int lich_transfer(int,double,Text,Adapter*,Apply);
}
std::string Read(bool token) {
    std::string value;
    lich_transfer_text(token,{&value,[](void* ctx,Text v){*static_cast<std::string*>(ctx)=v.str();}});
    return value;
}
#ifdef USE_GNS_NETWORK_FRAMEWORK
// Native credential entropy
void Address(NetFramework& net, NetConnectionID id, J& out) {
    std::string ip;
    uint64_t steam=0;
    out["ok"]=net.RemoteAddress(id,&ip,&steam);
    out["ip"]=ip;
    out["steam"]=Json::UInt64(steam);
}
J DiscoverTarget(Online& game,NetFramework& net,const J& a) {
    J out;
    const auto target=a["target"].asUInt();
    out["allowed"]=game.IsHosting() && game.CanPromoteLobbyHost(target,a["actor"].asUInt());
    if (!out["allowed"].asBool() || !game.online_session) return out;
    const auto player=game.online_session->player_states.find(target);
    if (player==game.online_session->player_states.end()) return out;
    const auto candidate=player->second.peer_id;
    out["candidate"]=unsigned(candidate);
    auto peers=game.GetPeers();
    for (const auto& p:peers) if (p.peer_id==candidate) Address(net,p.conn_id,out);
    if (!out.get("ok",false).asBool()) return out;
    out["secret"]=Secret();
    Json::Reader().parse(game.ExportLobbyForMigration(),out["snapshot"],false);
    auto credential=[&](PeerID id) {
        J row;
        row["peer"]=unsigned(id); row["token"]=Secret();
        out["tokens"].append(row);
    };
    credential(255);
    for (const auto& p:peers) credential(p.peer_id);
    return out;
}
#endif
void ApplyEffect(Adapter* env,int op,Text request,Return sink) {
    J a,out;
    if (!Json::Reader().parse(request.ptr,request.ptr+request.len,a,false)) return;
    auto& game=*env->online;
    switch(op) {
        case Admit:
            out["ok"]=game.RestoreMigratedPeer(PeerID(a["new"].asUInt()),PeerID(a["old"].asUInt()));
            break;
#ifdef USE_GNS_NETWORK_FRAMEWORK
        case Discover:
            out=DiscoverTarget(game,*env->transport,a);
            break;
        case RememberHost:
            if (auto* host=game.GetPeerFromID(0)) Address(*env->transport,host->conn_id,out);
            break;
        case Listen: {
            std::string error;
            const bool compatible=SessionMods::Validate(a["saved_mods"],SessionMods::Scope::Handoff,error);
            out["compatible"]=compatible;
            out["ok"]=compatible && env->transport->BeginMigrationListener(a["secret"].asString());
            out["port"]=unsigned(NetFramework::DefaultPort());
            break;
        }
        case Port: {
            SteamNetworkingIPAddr address;
            address.Clear();
            if (address.ParseString(a["ip"].asCString())) {
                address.m_port=uint16_t(a.get("port",unsigned(NetFramework::DefaultPort())).asUInt());
                char ip[SteamNetworkingIPAddr::k_cchMaxString];
                address.ToString(ip,sizeof(ip),true);
                out["ip"]=ip;
            }
            break;
        }
        case Submit:
            if (game.IsClient()) game.Send<OnlineMessages::LobbyControl>(request.str());
            break;
        case Broadcast:
            game.Send<OnlineMessages::LobbyControl>(request.str());
            break;
        case Direct: {
            if (auto* peer=game.GetPeerFromID(PeerID(a["peer"].asUInt())))
                game.SendTo<OnlineMessages::LobbyControl>(peer->conn_id,Json::FastWriter().write(a["message"]));
            break;
        }
        case Probe:
            env->transport->BeginMigrationProbe(a["ip"].asString(),a["steam"].asUInt64(),a["secret"].asString());
            break;
        case Reply:
            env->transport->SetMigrationReply(a["value"].asString());
            break;
        case StopProbes: env->transport->StopMigrationProbes();break;
        case Restore:
            if (a["start"].asBool()) game.StartHostingMultiplayer();
            out["ok"]=game.RestoreLobbyForMigration(Json::FastWriter().write(a["snapshot"]),PeerID(a["origin"].asUInt()),a["target"].asUInt());
            break;
        case Join: {
            auto steam=a["steam"].asUInt64();
            if (steam) game.ConnectP2P(steam); else game.ConnectByIPAddress(a["ip"].asString());
            break;
        }
        case Stop: game.StopMultiplayer();break;
        case Invite: game.OpenToFriends(false);break;
#endif
    }
    if (!out.isNull()) sink.write(sink.context,Json::FastWriter().write(out));
}

bool Dispatch(Online& online,NetFramework& net,Event op,const J& a) {
    using namespace std::chrono;
    double now=duration<double>(steady_clock::now().time_since_epoch()).count();
    Adapter adapter{&online,&net};
    return lich_transfer(op,now,Json::FastWriter().write(a),&adapter,ApplyEffect);
}
}

std::string Online::MigrationJoinToken() const {return Read(true);}
unsigned Online::MigrationOriginPeer() const {return lich_transfer_origin();}
void Online::ConfigureClientMigrationHandshake(const std::string& token,PeerID origin) {lich_transfer_handshake(token,origin);}
std::string Online::LobbyMigrationStatus() const {return Read(false);}
bool Online::LobbyMigrationBusy() const {return (lich_transfer_flags()&1)!=0;}
void Online::OnLobbySessionStopping() {
    J a;
    a["lost"]=lobby_migration_transport_lost_.exchange(false);
    Dispatch(*this,net,Stopping,a);
}
bool Online::BeginLobbyHostMigration(PlayerID target,PlayerID actor) {
    J a;
    a["target"]=target;
    a["actor"]=actor;
    a["allowed"]=IsHosting() && LobbyWaiting() && CanPromoteLobbyHost(target,actor);
#ifdef USE_GNS_NETWORK_FRAMEWORK
    a["supported"]=true;
#endif
    return Dispatch(*this,net,Begin,a);
}
bool Online::AdmitMigratingPeer(PeerID peer,const std::string& token,PeerID old) {
    J a;
    a["hosting"]=IsHosting();a["token"]=token;a["new"]=unsigned(peer);a["old"]=unsigned(old);
    return Dispatch(*this,net,Admission,a);
}
bool Online::HandleLobbyMigrationControl(PeerID from,const std::string& payload) {
    if (payload.find("handoff_")==std::string::npos) return false;
    J a;
    if (!Json::Reader().parse(payload,a["message"],false)) return false;
    a["from"]=unsigned(from);a["origin"]=unsigned(LocalPeerID());
    a["client"]=IsClient();a["hosting"]=IsHosting();a["waiting"]=LobbyWaiting();
#ifdef USE_GNS_NETWORK_FRAMEWORK
    a["supported"]=true;
#endif
    return Dispatch(*this,net,Control,a);
}
void Online::UpdateLobbyHostMigration() {
#ifdef USE_GNS_NETWORK_FRAMEWORK
    const auto flags=lich_transfer_flags();
    if (!flags) return;
    J a;
    a["hosting"]=IsHosting();
    if (flags&4) a["reply"]=net.MigrationReply();
    if (flags&8) {
        a["client"]=IsClient();a["waiting"]=LobbyWaiting();
        a["host"]=LobbyHostPlayerID();a["active"]=IsActive();a["stopping"]=IsAwaitingShutdown();
        if (IsClient() && LobbyWaiting()) for (const auto& p:GetLocalPlayerStates()) a["local"].append(p.player_id);
    }
    Dispatch(*this,net,Update,a);
#endif
}
