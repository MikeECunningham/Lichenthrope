    // Gather the shared records once. The Rust scheduler accesses the
    // session's send cursors via a callback so teardown and handoffs still
    // clear them at exactly the original points.
    static_assert(sizeof(StreamSent) == 40 && offsetof(StreamSent, hash) == 8 &&
                  offsetof(StreamSent, vitals_ms) == 32, "Check streaming.rs Cursor layout");
    struct Receiver {
        PeerID peer;
        NetConnectionID connection;
    };
    std::vector<Receiver> receivers;
    {
        lock_guard<mutex> guard(online_session->connected_peers_lock);
        for (const auto& peer : online_session->connected_peers)
            receivers.push_back({peer.peer_id, peer.conn_id});
    }
    if (receivers.empty() || stream_latest.empty()) return;

    std::vector<LichRecord> records;
    records.reserve(stream_latest.size());
    for (const auto& entry : stream_latest) {
        const auto& r = entry.second;
        records.push_back({entry.first, r.src_ms, r.hash, r.bytes.size(), r.lite.size(), r.position,
                           r.owner, r.vitals_version, r.target, r.attacker, r.player});
    }
    std::vector<CommonObjectID> humans;
    for (const auto& entry : online_session->player_states) {
        const auto& player = entry.second;
        if (!player.is_bot && player.object_id >= 0) humans.push_back(GetOriginalID(player.object_id));
    }
    std::vector<LichDelivery> deliveries(records.size());
    std::vector<LichView> views;
    std::vector<uint8_t> bundle;
    const bool host = IsHosting();
    for (const auto& receiver : receivers) {
        views.clear();
        if (host) for (const auto& entry : online_session->player_states) {
            const auto& player = entry.second;
            if (player.peer_id != receiver.peer) continue;
            Object* object = sg->GetObjectFromID(player.object_id);
            if (!object || object->GetType() != _movement_object) continue;
            auto* camera = player.camera_id >= 0 ? ActiveCameras::GetCamera(player.camera_id) : nullptr;
            const auto pos = static_cast<MovementObject*>(object)->position;
            const auto id = GetOriginalID(player.object_id);
            const auto observer = stream_latest.find(id);
            const bool tracked = observer != stream_latest.end();
            views.push_back({pos, camera ? camera->GetPos() : pos,
                             camera ? camera->GetFacing() : vec3(0.f, 0.f, 1.f), id,
                             tracked ? observer->second.target : -1,
                             tracked ? observer->second.attacker : -1, camera != nullptr, tracked});
        }
        LichStream stream{records.data(), records.size(), views.data(), views.size(), humans.data(),
                          humans.size(), receivers.size(), receiver.peer, host, this,
                          [](void* ptr, uint32_t peer, CommonObjectID id) -> void* {
                              return &static_cast<Online*>(ptr)->stream_sent[std::make_pair(static_cast<PeerID>(peer), id)];
                          }};
        size_t count = lich_stream_plan(&stream, now, deliveries.data());
        int in_bundle = 0;
        auto flush = [&]() {
            snapshot_bytes_out += bundle.size();
            snapshot_records_out += in_bundle;
            SendTo<OnlineMessages::CharacterSnapshots>(receiver.connection, bundle);
            bundle.clear();
            in_bundle = 0;
        };
        for (size_t i = 0; i < count; ++i) {
            const auto& delivery = deliveries[i];
            const auto& record = stream_latest.at(delivery.id);
            const auto& bytes = delivery.lite ? record.lite : record.bytes;
            if (delivery.flush_first) flush();
            bundle.insert(bundle.end(), bytes.begin(), bytes.end());
            ++in_bundle;
        }
        if (in_bundle) flush();
    }
}
