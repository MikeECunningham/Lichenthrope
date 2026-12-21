#include <Online/char_snapshot.h>
#include <cassert>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <limits>
#ifndef AUTHORITY_HEALTH
// std::vector<Bone> in the test driver needs identity construction and
// value copies. The internal Rust helpers have no C++ symbols.
quaternion::quaternion() : entries{0.f, 0.f, 0.f, 1.f} {}
quaternion::quaternion(const quaternion&) = default;
#endif
using namespace CharSnapshot;
using Bytes = std::vector<uint8_t>;

static uint32_t noise() {
    static uint32_t state = 17;
    state = state * 1664525 + 1013904223;
    return state;
}

static void bytes(const Bytes& v) {
    for (auto value : v) printf("%02x", unsigned(value));
    printf(" %016llx\n", (unsigned long long)Hash(v.data(), v.size()));
}

static void point(vec3 v) {
    for (int i = 0; i < 3; ++i) printf(" %a", double(v[i]));
}

static void describe(const Frame& f, const char* kind) {
    const Vitals& v = f.vitals;
    printf("%s %d %u %u %d %d %zu %zu %d", kind, f.id, f.src_ms, f.skeleton,
           f.has_morphs, f.resumed, f.bones.size(), f.morphs.size(), Finite(f));
    point(f.position);
    point(f.velocity);
    point(f.facing);
    printf(" %d %u %u %u %u %a %a %a %a %a %d %u %d %a %d %d %u",
           v.valid, v.knocked_out, v.state, v.flags, v.ko_shield, v.temp_health,
           v.permanent_health, v.blood_health, v.block_health, v.duck_amount, v.target_id,
           v.tethered, v.tether_id, v.block_stunned, v.block_stunned_by, v.attacked_by,
           v.primary_slot);
    for (auto slot : v.slots) printf(" %d", slot);
    puts("");
    for (auto& bone : f.bones) {
        printf("%s.bone %d %d %a", kind, bone.present, bone.derived, bone.scale);
        point(bone.translation);
        for (float x : bone.rotation.entries) printf(" %a", x);
        puts("");
    }
    for (auto& m : f.morphs) printf("m %u %a %a\n", m.index, m.disp_weight, m.mod_weight);
}

static Frame packet(int i, Rig& rig, size_t n) {
    Frame f;
    f.src_ms = 1000 + 37 * i;
    f.id = i * 13;
    f.skeleton = noise();
    f.position = vec3(i * .01f, 13.76f, .125f);
    f.velocity = vec3(.005f * i, -.12f, -.175f);
    f.facing = vec3(.6f, 0, -.8f);
    f.resumed = i % 11 == 0;
    rig.links.resize(n);
    rig.order.resize(n);
    f.bones.resize(n);
    for (size_t k = 0; k < n; ++k) {
        rig.order[k] = int(k);
        Bone& bone = f.bones[k];
        BoneLink& link = rig.links[k];
        bone.rotation = UnpackQuat(0xc0000000u | ((450 + noise()%120) << 20)
                                    | ((410 + noise()%200) << 10) | (480 + noise()%60));
        bone.present = !k || (k + i) % 9;
        bone.scale = k % 4 ? 1.f : .836f;
        if (k == 0) {
            bone.translation = f.position;
        } else {
            link.parent = int((k-1)/2);
            link.joint_in_parent = vec3(.01f, .32f, -.018f);
            link.joint_in_child = vec3(0.f, .07f, .051f);
            const auto& p = f.bones[link.parent];
            bone.translation = PredictFromParent(link, p.rotation, p.translation, bone.rotation);
            if (k % 5 == 2) bone.translation[0] += .4f;
        }
    }
    f.has_morphs = i % 3;
    if (f.has_morphs) {
        for (int j = 0; j < (i%7 == 0 ? 130 : i%20); ++j)
            f.morphs.push_back({uint8_t(j), j * .00125f, j * -.0025f});
    }
    auto& v = f.vitals;
    v.valid = i % 4 != 1;
    v.temp_health = (i%7)*.091f;
    v.permanent_health = .886f;
    v.blood_health = .473f;
    v.block_health = -.13f;
    v.ko_shield = uint8_t(noise());
    v.knocked_out = i%3;
    v.primary_slot = i%2;
    v.flags = i%128;
    v.state = i%11;
    v.duck_amount = .375f;
    v.target_id = i - 7;
    v.tethered = i%3;
    v.tether_id = 13;
    v.attacked_by = 300-i;
    v.block_stunned = .41f;
    v.block_stunned_by = 56;
    for (int j=0; j<6; ++j) if ((i+j)%3) v.slots[j] = i*6+j;
    return f;
}

static void codec() {
    for (int i = 0; i < 256; ++i) {
        Rig rig;
        const auto f = packet(i,rig,i%70);
        int sent = -1;
        Bytes full{19, 2}, brief{12, 1};
        Write(full, f, i%4 ? &rig : nullptr, &sent, &brief);
        printf("packet %d %d ", i, sent);
        bytes(full); bytes(brief);
        for (const auto* wire : {&full,&brief}) {
            Frame out;
            out.bones.resize(65);
            out.morphs.resize(5);
            for (auto& b : out.bones) b.translation = vec3(-7.f);
            size_t offset = 2;
            assert(Read(wire->data(),wire->size(),offset,out));
            assert(offset == wire->size());
            describe(out, "decode");
            if (out.bones.size() < rig.order.size()) {
                rig.order.resize(out.bones.size());
                rig.links.resize(out.bones.size());
            }
            Frame wrong = out;
            printf("check %d %d", Resolve(wrong, Rig()), Resolve(out, rig));
            printf(" %d %d %d\n", Similar(f,out), SameVitals(f.vitals,out.vitals), Similar(out,out));
            describe(out, "resolve");
        }
        if (i==70 || i==63 || i==14) {
            for (size_t size=2; size<full.size(); ++size) {
                Frame out;
                size_t offset=2;
                assert(!Read(full.data(),size,offset,out));
                printf("cut %zu %zu\n",size,offset);
            }
        }
        for (auto& b : f.bones) printf("quat %08x\n", PackQuat(b.rotation));
    }
    Frame bad;
    bad.position[1] = std::numeric_limits<float>::quiet_NaN();
    assert(!Finite(bad));
}

#ifdef AUTHORITY_HEALTH
// Overdone delays even health by the presentation buffer. Lichenthrope
// uses the latest authority health but still samples equipment, pose and
// target at the playhead. Adjust only these fields in the reference.
static void account_for_owner(Vitals& v, const Vitals& head) {
    if (!head.valid) return;
    if (!v.valid) {
        v = head;
        return;
    }
    v.temp_health = head.temp_health;
    v.permanent_health = head.permanent_health;
    v.blood_health = head.blood_health;
    v.block_health = head.block_health;
    v.ko_shield = head.ko_shield;
    v.knocked_out = head.knocked_out;
    v.attacked_by = head.attacked_by;
    constexpr int mask = kVitalHasWound | kVitalRestorePhase | kVitalRestoreSucceeded;
    v.flags = (v.flags & ~mask) | (head.flags & mask);
}
#endif

// A native queue contains deques, while a Rust queue owns a ring of
// reusable pose vectors. Never apply a method from one layout to the other.
#ifdef AUTHORITY_HEALTH
using TestQueue = Buffer;
#else
extern "C" {
void* probe_new();
void probe_drop(void*);
void probe_clear(void*);
void probe_push(void*, const Frame&, double);
bool probe_sample(void*, double, Frame&);
int probe_size(void*);
bool probe_position_at(void*, uint32_t, vec3&);
bool probe_source_time_range(void*, uint32_t&, uint32_t&);
double probe_interval_ms(void*);
double probe_delay_ms(void*);
double probe_time(void*);
bool probe_extrapolating(void*);
}
struct TestQueue {
    void* handle = probe_new();
    TestQueue() = default;
    TestQueue(const TestQueue&) = delete;
    TestQueue& operator=(const TestQueue&) = delete;
    ~TestQueue() { probe_drop(handle); }
    void Clear() { probe_clear(handle); }
    void Push(const Frame& f, double t) { probe_push(handle, f, t); }
    bool Sample(double now, Frame& f) { return probe_sample(handle, now, f); }
    int Size() { return probe_size(handle); }
    bool PositionAt(uint32_t t, vec3& v) { return probe_position_at(handle, t, v); }
    bool SourceTimeRange(uint32_t& lo, uint32_t& hi) { return probe_source_time_range(handle, lo, hi); }
    double IntervalMs() { return probe_interval_ms(handle); }
    double DelayMs() { return probe_delay_ms(handle); }
    double RenderSrcMs() { return probe_time(handle); }
    bool Extrapolating() { return probe_extrapolating(handle); }
};
#endif

static void playback() {
    TestQueue q;
    Frame sample;
    Rig rig;
    Vitals latest;
    uint32_t time = 1200;
    for (int i=0; i<900; ++i) {
        if (i%311==0) {
            q.Clear();
            latest = Vitals();
            assert(!q.Sample(time,sample));
            uint32_t a=11,b=14;
            assert(!q.SourceTimeRange(a,b) && a==11 && b==14);
        }
        auto f = packet(i,rig,(i/40)%9 + 1);
        time += i%53==0 ? 1200 : (i%31==0 ? 413 : 29+noise()%12);
        f.src_ms = time;
        f.resumed = i%31==0;
        if (f.vitals.valid) latest=f.vitals;
#ifdef AUTHORITY_HEALTH
        // The Rust buffer, unlike the bare Overdone buffer, inherits the
        // last full vitals on a lite packet as part of its own Push.
        else if (latest.valid) f.vitals=latest;
#endif
        const double arrival = time + 67 + (noise()%48) + (i%79==0 ? 440.5 : .25);
        q.Push(f, arrival);
        f.src_ms -= i%10;
        f.vitals.temp_health = -3.f;
        q.Push(f, arrival+2);  // stale or duplicate
        uint32_t a=0,b=0;
        assert(q.SourceTimeRange(a,b) && b==time);
        printf("buffer %d %d %u %u %a %a\n",i,q.Size(),a,b,q.IntervalMs(),q.DelayMs());
        for (uint32_t t : {a-1,a,(a+b)/2,b,b+20,b+100,b+101}) {
            vec3 v(-33.f);
            printf("root %u %d",t,q.PositionAt(t,v));
            point(v);
            puts("");
        }
        // Fill all ring windows twice before advancing the first playhead.
        if (i%311<145) continue;
        for (double dt : {0., 9.75, i%8==0 ? 195. : 18.5}) {
            assert(q.Sample(arrival+dt,sample));
#ifdef AUTHORITY_HEALTH
            account_for_owner(sample.vitals,latest);
#endif
            printf("clock %d %a %a %d\n",q.Size(),q.RenderSrcMs(),q.DelayMs(),q.Extrapolating());
            describe(sample,"sample");
        }
    }
    q.Clear();
}

int main() {
    codec();
    playback();
}
