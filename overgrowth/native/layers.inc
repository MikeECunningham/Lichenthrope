// Adapted from Source/Graphics/animationclient.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
#include <cstddef>

namespace {
struct LichFlags {
    bool swap, mobile, super_mobile, mirrored;
};

struct LichFade {
    float opacity, speed;
    bool overshoot;
};

struct LichSelection {
    void (*clear)(AnimationClient*);
    bool (*same)(AnimationClient*, const std::string*);
    bool (*exists)(const std::string*);
    bool (*load)(const std::string*, AnimationAssetRef*, bool);
    void (*fade)(AnimationClient*, float);
    void (*apply)(AnimationClient*, const std::string*, AnimationAssetRef*, unsigned char);
};

struct LichPlayback {
    bool (*advance)(AnimationClient*, float);
    void (*finished)(AnimationClient*);
    size_t (*fades)(AnimationClient*, float);
    void (*layer_fades)(AnimationClient*, size_t, float);
    void (*layers)(AnimationClient*, float);
};

struct LichMotion {
    float offset[3], turn;
};

struct LichPose {
    AnimationClient* owner;
    AnimInput& input;
    const std::vector<int>* parents;
};

struct LichCrossfade {
    AnimationFadeOut* fading;
    AnimOutput& base;
    AnimOutput& scratch;
    const std::string& retarget;
    const std::vector<int>* parents;
};

struct LichLayers {
    AnimationLayer* data;
    size_t count;
    int (*id)(const AnimationLayer*, size_t);
    float (*event_time)(AnimationLayer*, size_t, const std::string*);

    LichLayers(std::vector<AnimationLayer>& layers)
        : data(layers.data()), count(layers.size()),
          id([](const AnimationLayer* l, size_t i) { return l[i].id; }),
          event_time([](AnimationLayer* l, size_t i, const std::string* name) {
              return l[i].reader.GetTimeUntilEvent(*name);
          }) {}
};

// Copy only the layer controls. AnimationReader and FadeCollection stay native.
struct LichLayer {
    float fade, opacity, multiplier, speed;
    int id;
    bool fading;

    void apply(AnimationLayer& target) const {
        target.fade_opac = fade;
        target.opac = opacity;
        target.opac_mult = multiplier;
        target.fade_speed = speed;
        target.id = id;
        target.fading = fading;
    }
};

static_assert(_ANM_MOBILE == 1 && _ANM_MIRRORED == 2 && _ANM_SWAP == 4 && _ANM_SUPER_MOBILE == 8 &&
              _ANM_FROM_START == 16,
              "Update animation flag values in layers.rs");
static_assert(sizeof(LichLayer) == 24 && offsetof(LichLayer, fading) == 20 &&
              sizeof(LichFlags) == 4 && sizeof(LichFade) == 12 && sizeof(LichMotion) == 16 &&
              sizeof(mat4) == 64 && sizeof(vec3) == 12,
              "Update layers.rs for this engine layout");
}  // namespace

extern "C" {
    LichFlags lich_layer_flags(unsigned char, bool, bool, bool);
    LichFade lich_fade_start(float);
    bool lich_fade_tick(float&, float, float);
    float lich_fade_weight(float, bool);
    float lich_fade_remaining(const AnimationFadeOut*, size_t, float (*)(const AnimationFadeOut*, size_t));
    LichLayer lich_layer_new(const LichLayers&, float, float);
    int lich_layer_index(const LichLayers&, int);
    float lich_layer_multiplier(float);
    bool lich_layer_tick(LichLayer&, float, bool);
    float lich_layer_event(const LichLayers&, float, const std::string*);
    void lich_client_select(AnimationClient*, const std::string*, AnimationAssetRef*, float,
                            unsigned char, bool, const LichSelection&);
    void lich_client_update(AnimationClient*, float, bool, const LichPlayback&);
    void lich_client_crossfade(LichCrossfade*, size_t, LichFade (*)(LichCrossfade*, size_t),
                               void (*)(LichCrossfade*, float));
    void lich_client_blend(LichPose*, size_t, bool, bool, void (*)(LichPose*),
                           void (*)(LichPose*, size_t));
    void lich_layer_add_offset(vec3&, const vec3&);
    void lich_layer_add_rotation(float&, float&, float);
    LichMotion lich_layer_extract(vec3&, float&, vec3&, float&, float&, const mat4&, float);
    void lich_layer_restore(vec3&, float&, LichMotion);
    void lich_layer_world_motion(const mat4&, const vec3&, const vec3&, vec3&, vec3&);
    void lich_layer_world_pose(const BoneTransform*, const int*, size_t, BoneTransform*);
    float lich_layer_center(const BoneTransform*, const float*, size_t, vec3&);
}
