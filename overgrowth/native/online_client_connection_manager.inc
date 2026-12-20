BaseState<PendingConnection>* LichPending(int);
namespace {
struct PartyMember {uint32_t local; PeerID peer;};
extern "C" int lich_connect_initial(bool,bool,PeerID,const PartyMember*,size_t,size_t*);
extern "C" void lich_connect_order(PeerID*,size_t);
void Rebuild(std::unordered_map<PeerID,StateMachine<PendingConnection>>& states,bool park) {
    auto* game=Online::Instance();
    OnlineSession* session=game->online_session;
    lock_guard<mutex> guard(session->connected_peers_lock);
    states.clear();
    const auto players=park?std::vector<PlayerState>{}:game->GetPlayerStates();
    std::vector<PartyMember> roster;
    for (const auto& player:players) roster.push_back({player.local_index,player.peer_id});
    for (const auto& peer:session->connected_peers) {
        PendingConnection pending(peer.conn_id);
        pending.player_id=peer.peer_id;
        size_t primary=players.size();
        auto first=lich_connect_initial(true,park,peer.peer_id,roster.data(),roster.size(),&primary);
        if (primary<players.size()) pending.player_name=players[primary].playername;
        states.emplace(std::piecewise_construct,std::make_tuple(peer.peer_id),std::make_tuple(LichPending(first),pending));
    }
}
}
void ClientConnectionManager::Update() {
    // An admission can synchronously change the roster. Never retain a map
    // iterator across the callbacks. Process new arrivals on the next tick.
    std::array<PeerID,256> peers{};
    size_t count=0;
    for (const auto& it:connection_states) peers[count++]=it.first;
    lich_connect_order(peers.data(),count);
    for (size_t i=0;i<count;++i){
        auto it=connection_states.find(peers[i]);
        if (it!=connection_states.end()) it->second.Update();
    }
}
void ClientConnectionManager::RemoveConnection(const PeerID id){connection_states.erase(id);}
void ClientConnectionManager::AddConnection(const PeerID id,const NetConnectionID conn,bool greeted) {
    if (HasConnection(id)) return;
    size_t unused=0;
    auto first=lich_connect_initial(false,false,id,nullptr,0,&unused);
    connection_states.emplace(std::piecewise_construct,std::make_tuple(id),
        std::make_tuple(LichPending(first),PendingConnection(conn,greeted)));
}
void ClientConnectionManager::ResetConnections(){Rebuild(connection_states,false);}
void ClientConnectionManager::ParkConnectionsInLobby(){Rebuild(connection_states,true);}
