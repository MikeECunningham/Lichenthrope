// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct LichBlurBone {vec3 velocity; int parent;};
static_assert(sizeof(LichBlurBone)==16,"rig_draw.rs velocity ABI");
extern "C" void lich_skin_velocities(const LichBlurBone*,size_t,const vec4*,const vec4*,size_t,vec3*);
struct LichMorph {
    float weight, display, alpha;
    int start, end;
};
static_assert(kMaxBoneConnects == 4 && sizeof(BoneConnect) == 72 && sizeof(vec4) == 16,
              "Check display attachment layout");
struct MorphChannel {
    const float* values;
    size_t len;
    const int* indices;
    size_t count;
};
struct MorphSource {
    MorphChannel uv, position;
    float weight;
};
static_assert(sizeof(vec2) == 8 && sizeof(vec3) == 12, "Review morph vertex layout");
extern "C" {
bool lich_morph_active(float, float, float, float);
void lich_morph_accumulate(vec2*, vec3*, size_t, const MorphSource*, size_t, vec3*, const int*, size_t);
void lich_pose_bind(const mat4&, const vec3&, float, const mat4&, const vec3&, mat4&);
void lich_pose_inflate(mat4&, BoneTransform&, float, float, const mat4&, const vec3&);
void lich_pose_mount(const BoneTransform*, size_t, const BoneConnect*, mat4&);
void lich_pose_item(const mat4&, const mat4&, float, bool, const mat4*, const mat4*, const mat4*, float,
                    mat4&);
int lich_pose_lod(const vec3&, const vec3&, float, float, bool, const int*);
void lich_pose_skin(const mat4*, size_t, const vec3&, const vec4&, const vec4&, vec3&);
float lich_morph_weight(float, float, float, bool);
LichMorph lich_morph_pose(float, float, float, int, const float*);
void lich_morph_blend(float*, const float*, const float*, size_t, const int*, size_t, size_t, float);
}
void placeItem(ItemObjectScriptReader& item, const mat4& frame, bool ragdoll) {
    item.SetPhysicsTransform(frame);
    if (item.just_created) {
        item.SetPhysicsTransform(frame);
        item.just_created = false;
    }
    if (ragdoll)
        item.SetInterpInfo(1, 1);
}
} // namespace
