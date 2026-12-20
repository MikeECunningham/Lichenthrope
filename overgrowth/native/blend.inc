// Adapted from Source/Asset/Asset/animation.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
#include <cstddef>
#include <type_traits>

namespace {
template <typename T>
struct LichView {
    const T* data;
    size_t count;
    LichView() : data(nullptr), count(0) {}
    LichView(const vector<T>& v) : data(v.data()), count(v.size()) {}
};

struct LichSample {
    size_t frames[4];
    float interp;
    float weights[4];
};

struct LichFrame {
    LichView<BoneTransform> bones, inverse;
    LichView<float> physics;
    vec3 center;
    float rotation;

    LichFrame(const Keyframe& f)
        : bones(f.bone_mats), inverse(f.invert_bone_mats), physics(f.weights),
          center(f.center_offset), rotation(f.rotation) {}
};

struct LichPose {
    LichView<BoneTransform> bones;
    LichView<float> physics;
    LichPose(const AnimOutput& p) : bones(p.matrices), physics(p.physics_weights) {}
};

struct LichOutput {
    BoneTransform* bones;
    size_t bone_count;
    float* physics;
    size_t joint_count;
    LichOutput(AnimOutput& out)
        : bones(out.matrices.data()), bone_count(out.matrices.size()),
          physics(out.physics_weights.data()), joint_count(out.physics_weights.size()) {}
};
static_assert(std::is_standard_layout<BoneTransform>::value &&
              sizeof(vec3) == 12 && sizeof(quaternion) == 16 &&
              sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16 &&
              offsetof(LichFrame, center) == 3 * sizeof(LichView<float>) &&
              sizeof(LichFrame) == 3 * sizeof(LichView<float>) + 16,
              "Update blend.rs for this engine's transform layout");
}  // namespace

extern "C" {
    float lich_clip_local(float, int);
    float lich_clip_normalized(float, int);
    float lich_clip_period(int);
    float lich_clip_frequency(int);
    LichSample lich_clip_sample(const Keyframe*, size_t, int (*)(const Keyframe*, size_t),
                                float, int, bool, bool);
    float lich_clip_pose(const LichSample&, const LichFrame*, const LichView<int>&, LichOutput&, vec3&);
    void lich_blend_pose(const LichPose&, const LichPose&, float, bool, LichOutput&);
    void lich_blend_four(const BoneTransform*, const float*, BoneTransform&);
    void lich_blend_pair(const BoneTransform&, const BoneTransform&, float, BoneTransform&);
}

float Animation::LocalFromNormalized(float normalized_time) const {
    return lich_clip_local(normalized_time, length);
}

BoneTransform BlendFourBones(BoneTransform* transforms, float* weights) {
    BoneTransform result;
    lich_blend_four(transforms, weights, result);
    return result;
}

static void BlendSkeleton(const AnimOutput& a, const AnimOutput& b, float alpha,
                          bool additive, AnimOutput& result) {
    result.matrices.resize(a.matrices.size());
    result.physics_weights.resize(max(a.physics_weights.size(), b.physics_weights.size()), 1.0f);
    LichOutput out(result);
    lich_blend_pose(a, b, alpha, additive, out);
}
