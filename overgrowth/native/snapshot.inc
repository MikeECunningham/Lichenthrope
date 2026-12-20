// Overgrowth Online (crxhvrd). Adapted from Source/Online/char_snapshot.cpp.
// SPDX-License-Identifier: Apache-2.0
namespace {
struct SnapshotRoot {
    int32_t id;
    uint32_t src_ms, skeleton;
    vec3 position, velocity, facing;
    bool has_morphs, resumed;
    Vitals vitals;
};
struct SnapshotView {
    SnapshotRoot root;
    const Bone* bones;
    size_t bone_count;
    const Morph* morphs;
    size_t morph_count;
};
struct SnapshotRig {
    const BoneLink* links;
    const int* order;
    size_t count;
};
static_assert(kMaxBones == 64 && kMaxMorphs == 128 &&
              sizeof(Bone) == 36 && offsetof(Bone, present) == 32 && sizeof(BoneLink) == 28 &&
              sizeof(Morph) == 12 && offsetof(Morph, disp_weight) == 4 &&
              sizeof(Vitals) == 80 && offsetof(Vitals, temp_health) == 8 &&
              offsetof(Vitals, target_id) == 28 && offsetof(Vitals, slots) == 56 &&
              sizeof(SnapshotRoot) == 132 && offsetof(SnapshotRoot, vitals) == 52,
              "Check snapshot.rs against the new native layout and protocol constants");

SnapshotView BorrowFrame(const Frame& f) {
    return {{f.id, f.src_ms, f.skeleton, f.position, f.velocity, f.facing, f.has_morphs, f.resumed, f.vitals},
            f.bones.data(), f.bones.size(), f.morphs.data(), f.morphs.size()};
}
SnapshotRig BorrowRig(const Rig* rig) {
    if (!rig || !rig->Matches(rig->links.size())) return {nullptr, nullptr, 0};
    return {rig->links.data(), rig->order.data(), rig->links.size()};
}

void CopyRoot(Frame* f, const SnapshotRoot& root) {
    f->id = root.id;
    f->src_ms = root.src_ms;
    f->skeleton = root.skeleton;
    f->position = root.position;
    f->velocity = root.velocity;
    f->facing = root.facing;
    f->has_morphs = root.has_morphs;
    f->resumed = root.resumed;
    f->vitals = root.vitals;
}
void CopyFrame(Frame* f, const SnapshotView* data) {
    CopyRoot(f, data->root);
    f->bones.resize(data->bone_count);
    for (size_t i = 0; i < data->bone_count; ++i) {
        // Read leaves an existing derived position in place until Resolve.
        const vec3 previous = f->bones[i].translation;
        f->bones[i] = data->bones[i];
        if (f->bones[i].derived) f->bones[i].translation = previous;
    }
    f->morphs.clear();
    if (data->morph_count) f->morphs.assign(data->morphs, data->morphs + data->morph_count);
}
using Bytes = std::vector<uint8_t>;
void AppendRecord(Bytes* out, const uint8_t* data, size_t size) {
    out->insert(out->end(), data, data + size);
}
extern "C" {
    uint32_t lich_snapshot_pack(const quaternion*);
    void lich_snapshot_unpack(uint32_t, quaternion*);
    void lich_snapshot_predict(const BoneLink*, const quaternion*, const vec3*, const quaternion*, vec3*);
    int lich_snapshot_write(const SnapshotView*, const SnapshotRig*, Bytes*, Bytes*,
                            void (*)(Bytes*, const uint8_t*, size_t));
    bool lich_snapshot_read(const uint8_t*, size_t, size_t*, Frame*, void (*)(Frame*, const SnapshotView*));
    bool lich_snapshot_resolve(Bone*, size_t, const SnapshotRig*);
    bool lich_snapshot_finite(const SnapshotView*);
    bool lich_snapshot_same_vitals(const Vitals*, const Vitals*);
    bool lich_snapshot_similar(const SnapshotView*, const SnapshotView*, float, float);
    uint64_t lich_snapshot_hash(const uint8_t*, size_t);
}
}  // namespace

uint32_t PackQuat(const quaternion& q) { return lich_snapshot_pack(&q); }
quaternion UnpackQuat(uint32_t packed) {
    quaternion q;
    lich_snapshot_unpack(packed, &q);
    return q;
}
vec3 PredictFromParent(const BoneLink& link, const quaternion& rotation, const vec3& position,
                       const quaternion& child) {
    vec3 result;
    lich_snapshot_predict(&link, &rotation, &position, &child, &result);
    return result;
}
void Write(Bytes& out, const Frame& f, const Rig* rig, int* positions_sent, Bytes* without_vitals) {
    const auto frame = BorrowFrame(f);
    const auto links = BorrowRig(rig);
    const int count = lich_snapshot_write(&frame, &links, &out, without_vitals, AppendRecord);
    if (positions_sent && count >= 0) *positions_sent = count;
}
bool Read(const uint8_t* data, size_t size, size_t& offset, Frame& f) {
    return lich_snapshot_read(data, size, &offset, &f, CopyFrame);
}
bool Resolve(Frame& f, const Rig& rig) {
    const auto links = BorrowRig(&rig);
    return lich_snapshot_resolve(f.bones.data(), f.bones.size(), &links);
}
bool Finite(const Frame& f) {
    const auto frame = BorrowFrame(f);
    return lich_snapshot_finite(&frame);
}
bool SameVitals(const Vitals& v, const Vitals& w) {
    return lich_snapshot_same_vitals(&v, &w);
}
bool Similar(const Frame& a, const Frame& b, float pos_tol, float rot_tol) {
    const auto first = BorrowFrame(a), second = BorrowFrame(b);
    return lich_snapshot_similar(&first, &second, pos_tol, rot_tol);
}
uint64_t Hash(const uint8_t* data, size_t size) { return lich_snapshot_hash(data, size); }

// The live frame, clock and root-history deques remain in the original Buffer.
// Rust borrows a frame pair and writes directly into the destination bone array.
namespace {
struct StreamArrival {
    double lag, gap, bracket;
    uint32_t hold_at;
    bool accept, hold, measure;
};
struct StreamSamples {
    double values[Buffer::kLagWindow]{};
    size_t count;
    explicit StreamSamples(const std::deque<double>& samples) : count(samples.size()) {
        std::copy(samples.begin(), samples.end(), values);
    }
};
struct StreamHistory {
    StreamSamples lags,gaps,brackets;
    size_t frames,roots;
    uint32_t last;
};
struct StreamStore {
    StreamArrival event;
    double offset;
    uint8_t prune_frames;
    bool prune_root,prune_lag,prune_gap,prune_bracket,inherit_vitals;
};
static_assert(sizeof(StreamHistory)==1584 && sizeof(StreamStore)==48,"Review snapshot.rs history layout");
struct Playback {
    double play_offset, last_now, render_src, dt;
    vec3 last_position, correction;
    uint32_t last_sampled;
    bool started, extrapolating, rebase, recovering;
};
static_assert(Buffer::kLagWindow == 64 && Buffer::kMaxFrames == 64 &&
              Buffer::kHoldGapMs == 250.0 && Buffer::kSilenceMs == 1000.0 &&
              Buffer::kMaxExtrapolateMs == 100.0 && Buffer::kMarginMs == 4.0 &&
              sizeof(Playback) == 64 && sizeof(StreamArrival) == 32,
              "Check snapshot.rs playback constants and layout");
extern "C" {
    StreamStore lich_stream_store(StreamHistory*, uint32_t, bool, bool, double);
    size_t lich_stream_step(Playback*,double,double,uint32_t,const Buffer*,size_t,uint32_t (*)(const Buffer*,size_t));
    double lich_stream_interval(StreamSamples*);
    double lich_stream_target(StreamSamples*, StreamSamples*, double);
    double lich_stream_delay(const StreamSamples*, double);
    bool lich_stream_position(const void*, size_t, uint32_t, vec3*);
    void lich_stream_render(Playback*, const SnapshotView*, const SnapshotView*, const Vitals*, bool,
                            SnapshotRoot*, Frame*, Bone* (*)(Frame*, size_t));
}
}  // namespace

double Buffer::IntervalMs() const {
    StreamSamples gaps(gaps_);
    return lich_stream_interval(&gaps);
}

double Buffer::Target() const {
    StreamSamples lags(lags_), brackets(bracket_offsets_);
    return lich_stream_target(&lags, &brackets, IntervalMs());
}

double Buffer::DelayMs() const {
    const StreamSamples lags(lags_);
    return lich_stream_delay(&lags, play_offset_);
}

void Buffer::Push(const Frame& f, double arrival_ms) {
    StreamHistory history{StreamSamples(lags_),StreamSamples(gaps_),StreamSamples(bracket_offsets_),
                          frames_.size(),root_history_.size(),frames_.empty()?0:frames_.back().src_ms};
    const auto store=lich_stream_store(&history,f.src_ms,f.resumed,f.vitals.valid,arrival_ms);
    if (!store.event.accept) return;
    for (uint8_t i=0;i<store.prune_frames;++i) frames_.pop_front();
    if (store.prune_root) root_history_.pop_front();
    if (store.prune_lag) lags_.pop_front();
    if (store.prune_gap) gaps_.pop_front();
    if (store.prune_bracket) bracket_offsets_.pop_front();
    if (store.event.hold) {
        Frame hold=frames_.back();
        hold.src_ms=store.event.hold_at;
        hold.velocity=vec3(0.f);
        frames_.push_back(std::move(hold));
    }
    if (store.event.measure) {
        bracket_offsets_.push_back(store.event.bracket);
        gaps_.push_back(store.event.gap);
    }
    frames_.push_back(f);
    if (store.inherit_vitals) frames_.back().vitals=frames_[frames_.size()-2].vitals;
    frames_.back().morphs.clear();
    root_history_.push_back({f.src_ms,f.position,f.velocity});
    lags_.push_back(store.event.lag);
    target_offset_=store.offset;
}

bool Buffer::PositionAt(uint32_t source_ms, vec3& out) const {
    static_assert(sizeof(RootPose) == 28, "Check snapshot.rs ReceivedRoot layout");
    RootPose history[kMaxFrames];
    std::copy(root_history_.begin(), root_history_.end(), history);
    return lich_stream_position(history, root_history_.size(), source_ms, &out);
}

bool Buffer::Sample(double now_ms, Frame& out) {
    if (frames_.empty()) return false;
    Playback state{play_offset_, last_now_, render_src_, 0.0, last_position_, recovery_offset_,
                   last_sampled_newest_, started_, extrapolating_, false, false};
    const auto discard=lich_stream_step(&state,target_offset_,now_ms,frames_.back().src_ms,this,frames_.size(),
        [](const Buffer* history,size_t i) { return history->frames_[i].src_ms; });
    for (size_t i=0;i<discard;++i) frames_.pop_front();
    const auto first = BorrowFrame(frames_.front());
    const auto second = frames_.size() > 1 ? BorrowFrame(frames_[1]) : first;
    auto root = BorrowFrame(out).root;
    lich_stream_render(&state, &first, frames_.size() > 1 ? &second : nullptr,
                       &frames_.back().vitals, frames_.back().resumed, &root, &out, [](Frame* f, size_t count) {
                           f->bones.resize(count);
                           return f->bones.data();
                       });
    CopyRoot(&out, root);
    out.morphs.clear();
    play_offset_ = state.play_offset;
    last_now_ = state.last_now;
    render_src_ = state.render_src;
    last_position_ = state.last_position;
    recovery_offset_ = state.correction;
    last_sampled_newest_ = state.last_sampled;
    started_ = state.started;
    extrapolating_ = state.extrapolating;
    return true;
}

extern "C" void lich_snapshot_copy(Frame* frame, const void* view) {
    CopyFrame(frame,static_cast<const SnapshotView*>(view));
}
