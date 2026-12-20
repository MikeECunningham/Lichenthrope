#include <Online/Message/combat_messages.h>
#include <Online/Message/timed_slow_motion.h>
#include <Online/Message/lobby_control.h>
#include <Online/Message/pcs_assign_player_id.h>
#include <Online/Message/ping.h>
#include <Online/Message/pong.h>
#include <Online/Message/host_session_flag.h>
#include <Online/online.h>
#include <new>
#include <type_traits>

// Rust owns the message layouts. Keep these checks beside the native handles.
static_assert(std::is_trivially_copy_constructible<vec3>::value && sizeof(vec3) == 12, "vec3 ABI");
static_assert(sizeof(std::string) == 32 && alignof(std::string) == 8, "string ABI");
static_assert(sizeof(NetworkBone) == 64 && sizeof(RiggedObjectFrame) == 4104, "rig ABI");
static_assert(sizeof(OnlineMessageBase) == 8, "category ABI");
static_assert(int(OnlineMessageCategory::LEVEL_TRANSIENT) == 1 &&
              int(OnlineMessageCategory::LEVEL_PERSISTENT) == 2, "delivery categories");
#define LICH_MSG_SIZE(T, n) static_assert(sizeof(OnlineMessages::T) == n, #T " ABI")
LICH_MSG_SIZE(HitRequest, 120);
LICH_MSG_SIZE(HitResult, 56);
LICH_MSG_SIZE(ItemLaunch, 80);
LICH_MSG_SIZE(ItemHit, 184);
LICH_MSG_SIZE(AvatarCharacter, 48);
LICH_MSG_SIZE(ItemDrop, 16);
LICH_MSG_SIZE(ItemUnstick, 16);
LICH_MSG_SIZE(OwnerOverride, 28);
LICH_MSG_SIZE(TimedSlowMotion, 20);
LICH_MSG_SIZE(Ping, 24);
LICH_MSG_SIZE(Pong, 32);
LICH_MSG_SIZE(LobbyControl, 40);
LICH_MSG_SIZE(HostSessionFlag, 16);
LICH_MSG_SIZE(PCSAssignPlayerID, 12);
#undef LICH_MSG_SIZE

extern "C" void lich_message_construct_string(void* mem) { new (mem) std::string(); }
extern "C" void lich_message_assign_string(std::string* dst, const std::string* src) { *dst = *src; }
extern "C" void lich_message_destroy_string(std::string* value) { value->~basic_string(); }
extern "C" void lich_message_write_string(binn* b, const char* key, const std::string* value) {
    binn_object_set_std_string(b, key, *value);
}
extern "C" void lich_message_read_string(binn* b, const char* key, std::string* value) {
    binn_object_get_std_string(b, key, value);
}
extern "C" Online* lich_message_online() { return Online::Instance(); }
extern "C" size_t lich_message_string_size(const std::string* text) { return text->size(); }
extern "C" void lich_message_pong(Online* online, Peer* peer, uint32_t id, double sent, double now) {
    online->SendTo<OnlineMessages::Pong>(peer->conn_id, id, sent, now);
}
extern "C" ClockSync* lich_message_clock(Peer* peer) { return &peer->clock; }
extern "C" float* lich_message_ping(Peer* peer) { return &peer->current_ping_delta; }
extern "C" OnlineSession* lich_message_session(Online* online) { return online->online_session; }
extern "C" PlayerID* lich_message_local(OnlineSession* session) { return &session->local_player_id; }
extern "C" void lich_message_flag(OnlineSession* session, OnlineFlags flag, bool value) {
    session->host_session_flags[flag] = value;
}
