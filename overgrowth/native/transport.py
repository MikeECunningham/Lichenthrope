"""Additional online.cpp replacements after regroup.py validates its source."""
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent


def patch(source, root):
    header = root / "Source/Online/online.h"
    policy = HERE.parent / "game/src/online/message/kind.rs"
    print(f"cargo:rerun-if-changed={header}")
    print(f"cargo:rerun-if-changed={policy}")
    names = header.read_text().split("typedef OnlineMessageHandlerTemplate<", 1)[1].split(">", 1)[0]
    table = policy.read_text().split("message_table!", 1)[1].split("{", 1)[1].split("}", 1)[0]
    if re.findall(r"\w+", names) != re.findall(r"\w+", table):
        raise ValueError("Review Rust message IDs against OnlineMessageHandler before building")

    def replace(start, end, replacement):
        nonlocal source
        begin = source.index(start)
        source = source[:begin] + replacement + source[source.index(end, begin):]

    replace("void Online::SendPlayerInputState()", "    for (const auto& player",
            (HERE / "transport.inc").read_text() + "\nvoid Online::SendPlayerInputState() {\n")
    replace("            if (std::fabs(local.depth", "                Send<OnlineMessages::PlayerInputMessage>",
            "            if (lich_key_changed(&local,&remote)) {\n")
    replace("bool Online::HostOnlyMessage", "bool Online::IsPlayerCharacter", """bool Online::HostOnlyMessage(OnlineMessageType type) const {
    return lich_host_only(type) != 0;
}

""")
    replace("void Online::ApplyPlayerInput()", "PlayerState Online::GetOwnPlayerState()", """void Online::ApplyPlayerInput() {
    for (auto& entry : online_session->player_inputs) {
        auto owner=online_session->player_states.find(entry.first);
        if (owner==online_session->player_states.end() || entry.second.empty()) continue;
        auto* controller=Input::Instance()->GetController(owner->second.controller_id);
        if (!controller) continue;
        std::array<int,256> counts;
        counts.fill(-1);
        for (auto i=entry.second.begin(); i!=entry.second.end();) {
            const auto& message=*static_cast<PlayerInputMessage*>(i->GetData());
            auto found=online_session->binding_name_map_.find(message.id);
            if (found==online_session->binding_name_map_.end() ||
                lich_key_apply(counts.data(),message.id,message.count,message.depth_count,message.depth,
                               &controller->key_down[found->second])) i=entry.second.erase(i);
            else ++i;
        }
    }
}

""")
    replace("size_t Online::CompressData(", "uint32_t Online::GetPlayerCount()", """size_t Online::CompressData(vector<char>& out, const void* data, uint32_t size) {
    auto bytes=lich_packet_compress(zstdCContext,&out,ResizePacket,data,size,compression_level);
    out.resize(bytes);
    return bytes;
}

size_t Online::DecompressData(vector<char>& out, const void* data, size_t size) {
    return lich_packet_decompress(zstdDContext,&out,ResizePacket,data,size);
}

""")
    replace("void Online::NetworkDataThread()", "void Online::ClearOnlineSession()", """void Online::NetworkDataThread() {
    const LichWorker worker{
        this,
        [](Online* o){return o->IsActive();},
        [](Online* o){return o->net_msgs_out.load();},
        [](Online* o){o->net.Update();},
        [](Online* o){return o->CheckNewMessages();},
        [](Online* o){o->SendMessages();},
        [](Online* o){o->FlushDelayedSends();},
        [](){message_handler.FreeUnreferencedMessagesOnePass();}};
    lich_network_worker(&worker);
}

""")
    replace("namespace {\nint MessageLane", "void Online::SendMessageObjects()", "")
    replace("                bool send_message = true;", "            if (IsHosting()) {\n                if (omb->cat", """                const bool ready = !IsHosting() || omb->cat==OnlineMessageCategory::TRANSIENT ||
                    online_session->client_connection_manager.HasClientGottenPersistentQueue(peer.peer_id);
                if (!lich_message_audience(outgoing_message.broadcast,outgoing_message.target,peer.conn_id,ready)) continue;
                auto route=lich_message_route(message_handler.GetMessageType(outgoing_message.message),
                    omb->reliable_delivery,i+1==online_session->outgoing_messages.size());
                SendMessageToConnection(peer.conn_id, compressed_serialization_buffer.data(), compressed_size,
                                        route.reliable,route.flush,route.lane);
            }

""")
    source = source.replace("    int latency = net_sim_latency_ms.load()", "    if (!bytes) return;\n    int latency = net_sim_latency_ms.load()")
    replace("            int binn_bytes = (int)bytes;", "                if (net_malformed++",
            "            if (!lich_packet_valid(data.data(),bytes)) {\n")
    return source[:source.index("binn* PackageHeader::Serialize()")] + """binn* PackageHeader::Serialize() {
    return lich_packet_write(message_handler.GetMessageType(message_ref),message_handler.Serialize(message_ref));
}

void PackageHeader::Deserialize(void* data) {
    binn* payload=nullptr;
    int tag=lich_packet_read(data,OnlineMessageHandler::COUNT,&payload);
    package_type=tag<0 ? static_cast<Type>(-1) : Type::MESSAGE_OBJECT;
    if (tag>=0) message_ref=message_handler.Deserialize(static_cast<OnlineMessageType>(tag),payload);
}
"""
