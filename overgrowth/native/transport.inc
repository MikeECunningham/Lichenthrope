// Source/Online/online.cpp. Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
namespace {
struct LichRoute {
    int lane;
    bool reliable, flush;
};
struct LichWorker {
    Online* context;
    bool (*active)(Online*);
    uint64_t (*sent)(Online*);
    void (*update)(Online*);
    int (*receive)(Online*);
    void (*send)(Online*);
    void (*flush)(Online*);
    void (*collect)();
};
static_assert(sizeof(KeyState)==12 && offsetof(KeyState,depth)==8 && sizeof(LichRoute)==8 &&
              sizeof(OnlineMessageType)==2 && sizeof(NetConnectionID)==1 && sizeof(LichWorker)==64 &&
              sizeof(OnlineMessageCategory)==4 && OnlineMessageHandler::COUNT<=128,
              "Check transport.rs ABI");
using PacketBuffer = std::vector<char>;
static char* ResizePacket(PacketBuffer* packet, size_t size) {
    packet->resize(size);
    return packet->data();
}
extern "C" {
    bool lich_key_changed(const KeyState*,const KeyState*);
    bool lich_key_apply(int*,uint8_t,uint16_t,uint16_t,float,KeyState*);
    int lich_host_only(OnlineMessageType);
    LichRoute lich_message_route(OnlineMessageType,bool,bool);
    bool lich_message_audience(bool,NetConnectionID,NetConnectionID,bool);
    void lich_network_worker(const LichWorker*);
    size_t lich_packet_compress(ZSTD_CCtx*,PacketBuffer*,decltype(&ResizePacket),const void*,size_t,int);
    size_t lich_packet_decompress(ZSTD_DCtx*,PacketBuffer*,decltype(&ResizePacket),const void*,size_t);
    bool lich_packet_valid(void*,size_t);
    binn* lich_packet_write(int,binn*);
    int lich_packet_read(void*,int,binn**);
}
}
