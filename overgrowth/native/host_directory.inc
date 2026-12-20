// SPDX-License-Identifier: Apache-2.0
#include <Online/host_directory.h>
#include <Online/online.h>
#include <Internal/filesystem.h>

namespace HostDirectory {
namespace {
struct Text {
    const char* ptr;
    size_t len;
    Text(const std::string& s) : ptr(s.data()), len(s.size()) {}
};
struct Sink {
    void* ctx;
    void (*emit)(void*, const char*, size_t);
};
Sink StringOut(std::string& result) {
    return {&result, [](void* p, const char* data, size_t len) { static_cast<std::string*>(p)->assign(data, len); }};
}
struct Transport {
    void* ctx;
    void (*init)(void*);
    void (*update)(void*);
    void (*dispose)(void*);
    unsigned (*begin)(void*, const char*, size_t);
    int (*poll)(void*, unsigned, Sink);
    void (*close)(void*, unsigned);
};
Transport Callbacks(NetFramework& net) {
    return {
        &net,
        [](void* p){ static_cast<NetFramework*>(p)->Initialize(); },
        [](void* p){ static_cast<NetFramework*>(p)->Update(); },
        [](void* p){ static_cast<NetFramework*>(p)->Dispose(); },
        [](void* p, const char* addr, size_t n){ return static_cast<NetFramework*>(p)->BeginHostProbe(std::string(addr, n)); },
        [](void* p, unsigned id, Sink out){
            Json::Value v;
            int result = static_cast<NetFramework*>(p)->PollHostProbe(id, v);
            if (v.isObject()) {
                const auto s = Json::FastWriter().write(v);
                out.emit(out.ctx, s.data(), s.size());
            }
            return result;
        },
        [](void* p, unsigned id){ static_cast<NetFramework*>(p)->CloseHostProbe(id); }
    };
}
struct Status {
    uint32_t players, open;
    bool automatic, late, waiting;
};
extern "C" {
void* lich_hosts_new(Text, uint16_t);
void lich_hosts_drop(void*);
void lich_hosts_canonical(Text, uint16_t, Sink);
void* lich_hosts_lookup(void*, Text, uint16_t);
void lich_hosts_cancel(void*);
int lich_hosts_resolved(void*, Sink);
void lich_hosts_save(void*, Text, Text, Text, bool, Sink);
int lich_hosts_remove(void*, Text);
void lich_hosts_view(void*, Sink);
void lich_hosts_refresh(void*);
void lich_hosts_update(void*, Transport*, bool);
void lich_hosts_publish(int, const Status*);
void lich_hosts_hello(void*, void (*)(void*, const char*, size_t));
int lich_hosts_read(const void*, size_t, int, Status*);
}
void* Browser() {
    static std::unique_ptr<void, decltype(&lich_hosts_drop)> state(
        lich_hosts_new(std::string(GetWritePath(CoreGameModID)), NetFramework::DefaultPort()), lich_hosts_drop);
    return state.get();
}
int Challenge() { return int(message_handler.GetMessageType<OnlineMessages::PCSBuildVersionRequestMessage>()); }
}
struct Lookup {
    void* job;
    explicit Lookup(const std::string& address) : job(lich_hosts_lookup(Browser(), address, NetFramework::DefaultPort())) {}
    Lookup(const Lookup&) = delete;
    ~Lookup() { lich_hosts_cancel(job); }
};
std::string Canonical(const std::string& address) {
    std::string result;
    lich_hosts_canonical(address, NetFramework::DefaultPort(), StringOut(result));
    return result;
}
std::shared_ptr<Lookup> Resolve(const std::string& address) { return std::make_shared<Lookup>(address); }
bool Resolved(const std::shared_ptr<Lookup>& job, std::vector<std::string>& addresses) {
    std::vector<std::string> result;
    if (!job || !lich_hosts_resolved(job->job, {&result, [](void* p, const char* s, size_t n) {
        static_cast<std::vector<std::string>*>(p)->emplace_back(s, n);
    }})) return false;
    addresses.swap(result);
    return true;
}
std::string Save(const std::string& previous, const std::string& label, const std::string& address) {
    std::string error;
    lich_hosts_save(Browser(), previous, label, address, false, StringOut(error));
    return error;
}
bool Remove(const std::string& address) { return lich_hosts_remove(Browser(), address); }
void Remember(const std::string& address) {
    std::string ignored;
    lich_hosts_save(Browser(), std::string(), std::string(), address, true, StringOut(ignored));
}
std::string View() {
    std::string result;
    lich_hosts_view(Browser(), StringOut(result));
    return result;
}
void Refresh() { lich_hosts_refresh(Browser()); }
void Close(NetFramework& net) { auto api = Callbacks(net); lich_hosts_update(Browser(), &api, true); }
void Update(NetFramework& net) { auto api = Callbacks(net); lich_hosts_update(Browser(), &api, false); }
void Publish(unsigned players, unsigned openings, bool automatic, bool late, bool waiting) {
    Status status{players, openings, automatic, late, waiting};
    lich_hosts_publish(Challenge(), &status);
}
std::vector<char> Hello() {
    std::vector<char> result;
    lich_hosts_hello(&result, [](void* p, const char* data, size_t len) { static_cast<std::vector<char>*>(p)->assign(data, data + len); });
    return result;
}
bool ReadHello(const void* data, size_t bytes, Json::Value& status) {
    Status s{};
    if (!lich_hosts_read(data, bytes, Challenge(), &s)) return false;
    status["players"] = s.players;
    status["open"] = s.open;
    status["automatic"] = s.automatic;
    status["late"] = s.late;
    status["waiting"] = s.waiting;
    status["state"] = "online";
    return true;
}
}
