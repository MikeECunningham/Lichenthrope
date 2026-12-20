namespace {
struct Field {
    const char* data;
    size_t size;
    Field(const std::string& value):data(value.data()),size(value.size()){}
    std::string str() const {return size?std::string(data,size):std::string();}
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
int Perform(PendingConnection* p,int action,Field text) {
    auto* game=Online::Instance();
    const auto conn=p->net_connection_id;
    switch(action){
        case VersionQuery: game->SendTo<OnlineMessages::PCSBuildVersionRequestMessage>(conn);break;
        case SessionParameters: game->SendTo<OnlineMessages::PCSSessionParametersMessage>(conn,game->online_session->binding_id_map_);break;
        case LevelFile: game->SendLevelFile(conn,game->level_name);break;
        case LevelMetadata: game->SendTo<OnlineMessages::PCSFileTransferMetadataMessage>(conn,game->level_name,game->campaign_id);break;
        case GetPeer: {
            auto* peer=game->GetPeerFromConnection(conn);
            if (!peer) return 0;
            p->player_id=peer->peer_id;
            break;
        }
        case AssignId: game->SendTo<OnlineMessages::PCSAssignPlayerID>(conn,p->player_id);break;
        case Rename: p->player_name=text.str();break;
        case RestorePeer: return game->AdmitMigratingPeer(PeerID(p->player_id),p->migration_token,p->migration_origin_peer);
        case AddParty: return game->EstablishPeerPlayers(PeerID(p->player_id),
            p->local_names.empty()?std::vector<std::string>{p->player_name}:p->local_names,p->local_screens);
        case Log: LOGI << text.str() << std::endl;break;
        case LocalChat: game->AddLocalChatMessage(text.str());break;
        case PublicChat: game->SendRawChatMessage(text.str());break;
        case ClientOutdated: game->CloseConnection(conn,ConnectionClosedReason::CLIENT_OUTDATED);break;
        case HostOutdated: game->CloseConnection(conn,ConnectionClosedReason::SERVER_OUTDATED);break;
        case ModsMismatch: game->CloseConnection(conn,ConnectionClosedReason::MOD_MISMATCH);break;
        case Disconnect: game->CloseConnection(conn,ConnectionClosedReason::DISCONNECTED);break;
        case LateDisabled: game->CloseConnection(conn,ConnectionClosedReason::LATE_JOIN_DISABLED);break;
        case LobbyFull: game->CloseConnection(conn,ConnectionClosedReason::LOBBY_FULL);break;
        case AssignAvatars: game->AssignPeerAvatars(PeerID(p->player_id));break;
        case CompleteLoad: game->Send<OnlineMessages::PCSLoadingCompletedMessage>();break;
        case Broadcast: game->BroadcastLobby();break;
        case PlayerList:
            for (const auto& item:game->online_session->player_states)
                game->SendTo<OnlineMessages::SetPlayerState>(conn,item.first,&item.second);
            break;
        case CurrentState: game->GenerateStateForNewConnection(conn);break;
    }
    return 1;
}
class PendingAdapter final: public BaseState<PendingConnection> {
    int phase;
    void Step(bool initial) {
        auto* game=Online::Instance();
        const auto& p=*actor;
        const bool compare=phase==CheckVersion && !initial && p.received_version;
        const bool admitting=phase==Handshake && !initial && p.received_client_params;
        const auto mods=admitting?OnlineUtility::GetActiveModsString():std::string();
        const auto& version=GetNetworkVersion();
        // The actor's name can be updated by the adapter while the step is
        // running. Borrow an independent copy for the whole transition.
        const std::string name=p.player_name;
        Inputs input{ name,p.oo_version,version,p.active_mods_string,mods,p.build_id,GetBuildID(),
            p.version_requested,p.received_version,p.received_client_params,p.finished_loading,
            game->LobbyWaiting(),!game->level_name.empty(),phase==Waiting && game->ForceMapStartOnLoad(),
            admitting && game->LobbyMigrationBusy(),!p.migration_token.empty(),game->LobbyAllowLatecomers(),
            compare && OnlineUtility::CompareVersions(p.oo_version,version)<0,
            admitting && OnlineUtility::IsValidPlayerName(name) };
        phase=lich_connect_step(phase,initial,&input,actor,Perform);
    }
public:
    explicit PendingAdapter(int first):phase(first){}
    void OnEnter() override {Step(true);}
    BaseState<PendingConnection>* OnUpdate() override {
        Step(false);
        return phase<0?nullptr:this;
    }
};
}
BaseState<PendingConnection>* LichPending(int initial){return new PendingAdapter(initial);}
