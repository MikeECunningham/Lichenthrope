// Adapted from Source/Graphics/animationreader.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0

namespace {
using Queue = std::queue<AnimationEvent>;
using Point = float[3];

struct EventKey {
    float time;
    unsigned anim_id;
};

// Stack-only adapter. Rust reads the sorted vector lazily and asks the engine
// to copy a string into the active queue only when the event actually fires.
struct EventView {
    const NormalizedAnimationEvent *data;
    size_t count;
    EventKey (*read)(const NormalizedAnimationEvent *, size_t);
    void (*enqueue)(Queue *, const NormalizedAnimationEvent *, size_t);
    bool (*named)(const NormalizedAnimationEvent *, size_t, const std::string *);

    EventView(const std::vector<NormalizedAnimationEvent> &events)
        : data(events.data()), count(events.size()),
          read([](const NormalizedAnimationEvent *e, size_t i) {
              return EventKey{e[i].time, e[i].anim_id};
          }),
          enqueue([](Queue *q, const NormalizedAnimationEvent *e, size_t i) {
              q->push(e[i].event);
          }),
          named([](const NormalizedAnimationEvent *e, size_t i, const std::string *name) {
              return e[i].event.event_string == *name;
          }) {}
};

struct PoseView {
    AnimOutput &out;
    const std::vector<int> *parents;
};

Point *bone_origin(PoseView *pose, size_t i) {
    auto &out = pose->out;
    if (i < out.matrices.size()) {
        if (pose->parents && (*pose->parents)[i] != -1) {
            return nullptr;
        }
        return &out.matrices[i].origin.entries;
    }
    return &out.ik_bones[i - out.matrices.size()].transform.origin.entries;
}
}  // namespace

extern "C" {
unsigned lich_anim_attach(const EventView &);
unsigned lich_anim_seek(const EventView &, unsigned, float);
float lich_anim_speed(float, float);
bool lich_anim_finished(float);
bool lich_anim_advance(const EventView &, Queue *, unsigned &, float &, float, float, int, bool);
unsigned lich_anim_previous(const EventView &, Queue *, unsigned, float, float, float, int);
float lich_anim_until(const EventView &, float, const std::string *, float, const AnimationAsset *,
                      float (*)(const AnimationAsset *, float));
float lich_anim_event_time(const EventView &, float, const std::string *, const AnimationAsset *,
                           const BlendMap *, float (*)(const AnimationAsset *, const BlendMap *));
float lich_anim_motion(const Point &, float, bool &, Point &, float &, Point &);
void lich_anim_offsets(bool, bool, Point &, Point &, PoseView *, size_t, Point *(*)(PoseView *, size_t));
}

float AnimationReader::GetSpeedNormalized(const BlendMap &blendmap) const {
    return lich_anim_speed(anim->GetFrequency(blendmap), speed_mult);
}

bool AnimationReader::IncrementTime(const BlendMap &blendmap, float timestep) {
    if (!anim.valid()) {
        FatalError("Error", "No animation bound to reader");
    }
    const float speed = GetSpeedNormalized(blendmap);
    int anim_id = 0;
    const int active = anim->GetActiveID(blendmap, anim_id);
    return lich_anim_advance(events, &active_events, next_event, normalized_time, timestep,
                             speed, active, anim->IsLooping());
}

void AnimationReader::GetPrevEvents(const BlendMap &blendmap, float timestep) {
    const float frequency = anim->GetFrequency(blendmap);
    int anim_id = 0;
    const int active = anim->GetActiveID(blendmap, anim_id);
    next_event = lich_anim_previous(events, &active_events, next_event, normalized_time,
                                    timestep, frequency, active);
}

float AnimationReader::GetTimeUntilEvent(const std::string &event) {
    return lich_anim_until(events, normalized_time, &event, speed_mult, anim.operator->(),
                           [](const AnimationAsset *clip, float delta) {
                               return clip->AbsoluteTimeFromNormalized(delta);
                           });
}

float AnimationReader::GetAnimationEventTime(const std::string &name, const BlendMap &blendmap) const {
    return lich_anim_event_time(events, normalized_time, &name, anim.operator->(), &blendmap,
                                [](const AnimationAsset *clip, const BlendMap *blend) {
                                    return clip->GetFrequency(*blend);
                                });
}

void AnimationReader::SetTime(float time) {
    normalized_time = time;
    skip_offset = true;
    next_event = lich_anim_seek(events, next_event, time);
}

bool AnimationReader::Finished() {
    return lich_anim_finished(normalized_time);
}
