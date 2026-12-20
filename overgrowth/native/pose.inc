// Adapted from Source/Asset/Asset/syncedanimation.cpp. Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
namespace {
struct PoseTrack {
    float coordinate, ground_speed, run_bounce;
};
struct PoseGroup {
    const SyncedAnimation* tracks;
    size_t count;
    PoseTrack (*read)(const SyncedAnimation*, size_t);

    PoseGroup(const std::vector<SyncedAnimation>& group)
        : tracks(group.data()), count(group.size()),
          read([](const SyncedAnimation* tracks, size_t i) {
              const auto& a = tracks[i];
              return PoseTrack{a.blend_coord, a.ground_speed, a.run_bounce};
          }) { LOG_ASSERT(_no_ground_speed == -1.0f); }
};
struct PoseSample {
    PrevNext pair;
    float weight;
    bool clear_center;
};
struct PoseMerge {
    float weight;
    bool retarget_first, retarget_second, retargeted;
};
struct PoseCoordinate {
    float value;
    bool present;
};
struct PoseContext {
    const SyncedAnimation& clip;
    const AnimInput& input;
    AnimOutput& output;
};
struct PoseReader {
    PoseContext* context;
    float (*sample)(PoseContext*, float);
    float (*frequency)(PoseContext*);
    PoseCoordinate (*ground)(PoseContext*);
    float (*gravity)();
};
struct PoseTiming {
    const BlendMap* map;
    float (*ground)(const SyncedAnimation*, size_t, const BlendMap*);
    float (*frequency)(const SyncedAnimation*, size_t, const BlendMap*);
};

PoseCoordinate PoseValue(const BlendMap& map, const std::string& label) {
    const auto it = map.find(label);
    return it == map.end() ? PoseCoordinate{0.0f, false} : PoseCoordinate{it->second, true};
}

static_assert(sizeof(PrevNext) == 8 && sizeof(PoseSample) == 16 &&
              sizeof(PoseMerge) == 8 && sizeof(PoseTrack) == 12 && sizeof(PoseCoordinate) == 8,
              "Update pose.rs for the animation group layout");
}  // namespace

extern "C" {
    PrevNext lich_pose_pair(const PoseGroup&, float);
    unsigned lich_pose_nearest(const PoseGroup&, float);
    float lich_pose_weight(const PoseGroup&, PrevNext, float);
    PoseSample lich_pose_sample(const PoseGroup&, float, bool, bool);
    PoseMerge lich_pose_merge(float, bool, bool, bool, bool);
    float lich_pose_read(const PoseReader&, PoseTrack, float, PoseCoordinate, bool);
    float lich_pose_frequency(const PoseGroup&, const PoseTiming&, PoseCoordinate, PoseCoordinate);
    float lich_pose_period(float);
    float lich_pose_ground(PoseCoordinate);
    int lich_pose_active(const PoseGroup&, PoseCoordinate, const BlendMap*, int*,
                         int (*)(const SyncedAnimation*, size_t, const BlendMap*, int*));
}

PrevNext SyncedAnimationGroup::NearestAnimations(float coordinate) const {
    return lich_pose_pair(animations, coordinate);
}
unsigned SyncedAnimationGroup::NearestAnimation(float coordinate) const {
    return lich_pose_nearest(animations, coordinate);
}
float SyncedAnimationGroup::GetInterpolationValue(const PrevNext& keys, float coordinate) const {
    return lich_pose_weight(animations, keys, coordinate);
}

namespace {
void GetMatricesFromSyncedAnimation(const SyncedAnimation& clip, float time, AnimOutput& output,
                                    const AnimInput& input) {
    PROFILER_ZONE(g_profiler_ctx, "GetMatricesFromSyncedAnimation");
    PoseContext ctx{clip, input, output};
    const PoseReader reader{&ctx,
        [](PoseContext* p, float phase) {
            p->clip.animation->GetMatrices(phase, p->output, p->input);
            return p->output.center_offset[1];
        },
        [](PoseContext* p) { return p->clip.animation->GetFrequency(p->input.blendmap); },
        [](PoseContext* p) { return PoseValue(p->input.blendmap, "ground_speed"); },
        []() { return Physics::Instance()->gravity[1]; }};
    const auto phase = clip.time_coord_label.empty() ? PoseCoordinate{0.0f, false}
                                                     : PoseValue(input.blendmap, clip.time_coord_label);
    output.center_offset[1] = lich_pose_read(reader, {clip.blend_coord, clip.ground_speed, clip.run_bounce},
                                             time, phase, animation_config.kDisableModifiers);
}
}  // namespace

void SyncedAnimationGroup::GetMatrices(int first, int second, float weight, float time,
                                       AnimOutput& output, const AnimInput& input) const {
    AnimOutput a, b;
    GetMatricesFromSyncedAnimation(animations[first], time, a, input);
    GetMatricesFromSyncedAnimation(animations[second], time, b, input);
    const auto mode = lich_pose_merge(weight, animation_config.kDisableAnimationMix, a.old_path == b.old_path,
                                      a.old_path == "retargeted", b.old_path == "retargeted");
    if (mode.retarget_first) Retarget(input, a, a.old_path);
    if (mode.retarget_second) Retarget(input, b, b.old_path);
    output = mix(a, b, mode.weight);
    output.old_path = mode.retargeted ? "retargeted" : a.old_path;
}

void SyncedAnimationGroup::GetMatrices(float time, AnimOutput& output, const AnimInput& input,
                                       float coordinate) const {
    LOG_ASSERT(!animations.empty());
    if (animations.empty()) return;
    const auto sample = lich_pose_sample(animations, coordinate, overshoot, in_air);
    if (sample.pair.prev_index == sample.pair.next_index) {
        GetMatricesFromSyncedAnimation(animations[sample.pair.prev_index], time, output, input);
    } else {
        GetMatrices(sample.pair.prev_index, sample.pair.next_index, sample.weight, time, output, input);
    }
    if (sample.clear_center) output.center_offset = vec3(0.0f);
}

void SyncedAnimationGroup::GetMatrices(float time, AnimOutput& output, const AnimInput& input) const {
    GetMatrices(time, output, input, PoseValue(input.blendmap, coord_label).value);
}

float SyncedAnimationGroup::GetFrequency(const BlendMap& map) const {
    const PoseTiming timing{&map,
        [](const SyncedAnimation* tracks, size_t i, const BlendMap* m) { return tracks[i].animation->GetGroundSpeed(*m); },
        [](const SyncedAnimation* tracks, size_t i, const BlendMap* m) { return tracks[i].animation->GetFrequency(*m); }};
    return lich_pose_frequency(animations, timing, PoseValue(map, coord_label), PoseValue(map, "ground_speed"));
}
float SyncedAnimationGroup::GetPeriod(const BlendMap& map) const {
    return lich_pose_period(GetFrequency(map));
}
float SyncedAnimationGroup::GetGroundSpeed(const BlendMap& map) const {
    return lich_pose_ground(PoseValue(map, "ground_speed"));
}
int SyncedAnimationGroup::GetActiveID(const BlendMap& map, int& id) const {
    return lich_pose_active(animations, PoseValue(map, coord_label), &map, &id,
        [](const SyncedAnimation* tracks, size_t i, const BlendMap* m, int* cursor) {
            return tracks[i].animation->GetActiveID(*m, *cursor);
        });
}
