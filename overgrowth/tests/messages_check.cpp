// Offline parity fixture for the message ABI used by the game's template table.
#include <Online/Message/combat_messages.h>
#include <Online/Message/timed_slow_motion.h>
#include <Online/Message/ping.h>
#include <Online/Message/pong.h>
#include <Online/Message/lobby_control.h>
#include <Online/Message/host_session_flag.h>
#include <Online/Message/pcs_assign_player_id.h>
#include <Online/clock_sync.h>
#include <limits>
#include <map>
#include <cassert>
#include <cstdio>
#include <cstring>
using namespace OnlineMessages;

OnlineMessageRef::OnlineMessageRef() : message_id(0x1234) {}
OnlineMessageRef::~OnlineMessageRef() {}
OnlineMessageID OnlineMessageRef::GetID() const { return message_id; }

struct OnlineSession {
    std::map<OnlineFlags, bool> host_session_flags;
    PlayerID local_player_id = 0;
};
struct Peer {
    int conn_id = 18;
    ClockSync clock;
    float current_ping_delta = 0;
};
double OnlineClockMs() { return 654.375; }
void ClockSync::AddSample(double a, double b, double c) {
    printf("sample %a %a %a\n",a,b,c);
}
double ClockSync::Rtt() const { return 87.123; }

class Online {
  public:
    static Online* Instance() { static Online observer; return &observer; }
    OnlineSession session;
    OnlineSession* online_session = &session;
    Peer remote;
    Peer* GetPeerFromID(PeerID);
    void ReceiveLobbyControl(PeerID, const std::string&);
    template <class T> void SendTo(int conn, uint32_t ping, double sent, double reply) {
        printf("reply %d %u %a %a\n",conn,ping,sent,reply);
    }
    void ReceiveHitRequest(const OnlineMessageRef&, HitRequest*, PeerID);
    void ReceiveHitResult(const OnlineMessageRef&, HitResult*, PeerID);
    void ReceiveItemLaunch(ItemLaunch*, PeerID);
    void ReceiveItemHit(ItemHit*);
    void ReceiveAvatarCharacter(int, const std::string&, PeerID);
    void ReceiveItemDrop(int, int);
    void ReceiveItemUnstick(const OnlineMessageRef&, int, int, PeerID);
    void ReceiveOwnerOverride(int, PlayerID, bool, float, PeerID, int);
};

Peer* Online::GetPeerFromID(PeerID id) { return id == 254 ? &remote : nullptr; }
void Online::ReceiveLobbyControl(PeerID id, const std::string& payload) {
    printf("control %d %zu\n",id,payload.size());
}

void Online::ReceiveHitRequest(const OnlineMessageRef& r, HitRequest* m, PeerID p) {
    printf("hit %u %d %u %s %a\n", r.GetID(), p, m->src_ms, m->type.c_str(), m->max_range);
}
void Online::ReceiveHitResult(const OnlineMessageRef& r, HitResult* m, PeerID p) {
    printf("result %u %d %u %d\n", r.GetID(), p, m->request_ms, m->result);
}
void Online::ReceiveItemLaunch(ItemLaunch* m, PeerID p) { printf("launch %d %d %d\n", p, m->straight, m->item); }
void Online::ReceiveItemHit(ItemHit* m) { printf("impact %d %s\n", m->bone, m->material.c_str()); }
void Online::ReceiveAvatarCharacter(int ch, const std::string& s, PeerID p) { printf("avatar %d %s %d\n", ch, s.c_str(), p); }
void Online::ReceiveItemDrop(int ch, int item) { printf("drop %d %d\n", ch, item); }
void Online::ReceiveItemUnstick(const OnlineMessageRef& r, int ch, int item, PeerID p) {
    printf("unstick %u %d %d %d\n", r.GetID(), ch, item, p);
}
void Online::ReceiveOwnerOverride(int ch, PlayerID id, bool active, float seconds, PeerID p, int actor) {
    printf("owner %d %u %d %a %d %d\n", ch, id, active, seconds, p, actor);
}

#include "message_impl.inc"
quaternion::quaternion() : entries{0,0,0,1} {}

void record(binn* data) {
    assert(data);
    fwrite(binn_ptr(data), 1, binn_size(data), stdout);
    binn_free(data);
}

template <class T>
void check(T& msg) {
    alignas(T) unsigned char slot[sizeof(T)];
    memset(slot, 0xa5, sizeof(slot));
    T* decoded = static_cast<T*>(T::Construct(slot));
    printf("delivery %d %d\n", decoded->reliable_delivery, int(decoded->cat));
    record(T::Serialize(decoded));
    binn* data = T::Serialize(&msg);
    T::Deserialize(decoded, data);
    record(data);
    record(T::Serialize(decoded));
    T::Execute(OnlineMessageRef(), decoded, 254);
    binn* legacy = binn_object();
    T::Deserialize(decoded, legacy);
    binn_free(legacy);
    record(T::Serialize(decoded));
    T::Destroy(decoded);
}

int main() {
    const vec3 dir(1, -2, 3), pos(4, 5, 6.25f);
    std::string path(500, 'q');
    HitRequest h(100, 232, "attackimpact", path, dir, pos, .75f, 2.5f, 8.25f);
    h.src_ms = 0xfedcba98;
    check(h);
    HitResult r(2, 3, "attackblocked", 3, 0xfedcba98); check(r);
    ItemLaunch l;
    l.item = 512; l.thrower = 1; l.position = pos; l.rotation_x = dir; l.angular_velocity = pos; l.straight = true;
    check(l);
    ItemHit i;
    i.character = 5000; i.point = dir; i.material = path; i.stick_end = dir;
    i.stick_x = pos; i.bone = 99; i.rel_y = dir;
    check(i);
    AvatarCharacter a(21, path); check(a);
    ItemDrop d(22, 100); check(d);
    ItemUnstick u(31, 400); check(u);
    OwnerOverride o(31, -1, true, .5f); check(o); o.choke_actor = 404; check(o);
    TimedSlowMotion t(1.25f, 3.f, 5.f); check(t);

    Ping ping(0xfedcba98, 78.123); check(ping);
    Ping::Execute(OnlineMessageRef(), &ping, 1);
    Pong pong(0xfedcba98, 78.123, 82.53); check(pong);
    Pong::Execute(OnlineMessageRef(), &pong, 1);
    pong.ping_send_ms = 0;
    Pong::Execute(OnlineMessageRef(), &pong, 254);
    LobbyControl control(path); check(control);
    control.payload.resize(1u << 20);
    LobbyControl::Execute(OnlineMessageRef(), &control, 1);
    control.payload.push_back('x');
    LobbyControl::Execute(OnlineMessageRef(), &control, 1);
    HostSessionFlag f(OnlineFlags::ALLOWSEDITOR, true); check(f);
    PCSAssignPlayerID assignment(999); check(assignment);
    Online* online = Online::Instance();
    printf("state %u %d %a\n", online->session.local_player_id,
        online->session.host_session_flags[OnlineFlags::ALLOWSEDITOR], online->remote.current_ping_delta);

    // Character pose packets use the compact snapshot stream. Its active
    // encoder, decoder and rig reconstruction are compared by game/checks/snapshot.py.
}
