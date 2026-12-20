// Source/Online/online.cpp, Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
namespace {
struct LichRecord {
    CommonObjectID id;
    uint32_t source_ms;
    uint64_t hash;
    size_t full, lite;
    vec3 position;
    PlayerID owner;
    int version;
    CommonObjectID target, attacker;
    bool player;
};
struct LichView {
    vec3 position, eye, direction;
    CommonObjectID avatar, target, attacker;
    bool camera, tracked;
};
struct LichDelivery {
    CommonObjectID id;
    bool lite, flush_first;
};
struct LichStream {
    const LichRecord* records;
    size_t count;
    const LichView* views;
    size_t view_count;
    const CommonObjectID* humans;
    size_t human_count, receivers;
    uint32_t peer;
    bool host;
    void* context;
    void* (*cursor)(void*, uint32_t, CommonObjectID);
};
static_assert(sizeof(LichRecord) == 64 && offsetof(LichRecord, position) == 32 &&
              offsetof(LichRecord, player) == 60 && sizeof(LichView) == 52 &&
              sizeof(LichDelivery) == 8 && sizeof(LichStream) == 80 &&
              sizeof(CharSnapshot::Morph) == 12 && sizeof(CommonObjectID) == 4 &&
              sizeof(PlayerID) == 4, "Check streaming.rs layouts");
extern "C" {
    bool lich_stream_capture(double, double*);
    size_t lich_stream_morphs(int*, CharSnapshot::Morph*, size_t, int*, bool*);
    size_t lich_stream_plan(const LichStream*, double, LichDelivery*);
    bool lich_item_due(const float*, const float*, double);
}
}  // namespace

namespace {
enum class LichImpact : int { Miss, Reach, BlockOnly };
enum class LichGrab : int { Denied, Allowed, CheckSight };
static_assert(CharSnapshot::Buffer::kMaxExtrapolateMs == 100., "Review owner pose expiry");
extern "C" {
    double lich_hit_wait(bool, uint32_t, double);
    bool lich_hit_validate(const vec3*, const vec3*, float*, float*);
    LichImpact lich_hit_resolve(const vec3*, const vec3*, float, bool, uint32_t, uint32_t, uint32_t);
    bool lich_hit_answer(uint32_t, uint32_t, uint32_t);
    LichGrab lich_remote_grab(const vec3*, bool, float, bool, int);
    bool lich_handoff_due(double*, double, double, double, bool, bool, int, int, const vec3*);
}
}  // namespace
