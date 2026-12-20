// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
namespace {
using SampleIK = bool (*)(void*, size_t, bool, mat4&, vec3&);
extern "C" {
void lich_ik_match(BoneTransform*, size_t, const vec3&, const vec3&, int, int, float);
void lich_ik_transform(BoneTransform*, size_t, const BoneTransform&);
int lich_ik_member(const int*, size_t, int, int);
void lich_ik_average(void*, SampleIK, const int*, size_t, int, int, mat4*, vec3*);
}
bool sampleIK(void* ptr, size_t id, bool matrix, mat4& transform, vec3& pos) {
    auto& bodies = static_cast<Skeleton*>(ptr)->physics_bones;
    if (id >= bodies.size() || !bodies[id].bullet_object)
        return false;
    if (matrix)
        transform = bodies[id].bullet_object->GetTransform();
    else
        pos = bodies[id].bullet_object->GetPosition();
    return true;
}
void averageIK(Skeleton& rig, const std::string& name, mat4* matrix, vec3* point) {
    const auto it = rig.simple_ik_bones.find(name);
    if (it == rig.simple_ik_bones.end())
        return;
    lich_ik_average(&rig, sampleIK, rig.parents.data(), rig.parents.size(), it->second.bone_id,
                    it->second.chain_length, matrix, point);
}
} // namespace
int GetAttachmentBone(const Skeleton& rig, const std::string& label, int depth) {
    const auto it = rig.simple_ik_bones.find(label);
    if (it == rig.simple_ik_bones.end())
        return -1;
    return lich_ik_member(rig.parents.data(), rig.parents.size(), it->second.bone_id, depth);
}
int GetIKAttachBone(const Skeleton& rig, const std::string& name) {
    const int bone = GetAttachmentBone(rig, name, 0);
    return bone == -1 && name == "hip" ? GetAttachmentBone(rig, "torso", 2) : bone;
}

mat4 RiggedObject::GetAvgIKChainTransform(const std::string& target) {
    mat4 matrix(0.0f);
    averageIK(skeleton_, target, &matrix, nullptr);
    return matrix;
}
vec3 RiggedObject::GetAvgIKChainPos(const std::string& target) {
    vec3 pos;
    averageIK(skeleton_, target, nullptr, &pos);
    return pos;
}
mat4 RiggedObject::GetIKChainTransform(const std::string& target, int which) {
    mat4 result;
    vec3 unused;
    sampleIK(&skeleton_, GetAttachmentBone(skeleton_, target, which), true, result, unused);
    return result;
}
vec3 RiggedObject::GetIKChainPos(const std::string& target, int which) {
    vec3 result;
    mat4 unused;
    sampleIK(&skeleton_, GetAttachmentBone(skeleton_, target, which), false, unused, result);
    return result;
}
void RotateBoneToMatchVec(RiggedObject* rig, const vec3& a, const vec3& b, int id) {
    auto& mats = rig->animation_frame_bone_matrices;
    lich_ik_match(mats.data(), mats.size(), a, b, id, -1, 0.0f);
}
void RotateBonesToMatchVec(RiggedObject* rig, const vec3& a, const vec3& c, int id, int next,
                           float weight) {
    auto& mats = rig->animation_frame_bone_matrices;
    lich_ik_match(mats.data(), mats.size(), a, c, id, next, weight);
}
static void TransformAllFrameMats(RiggedObject* rig, const BoneTransform& transform) {
    auto& mats = rig->animation_frame_bone_matrices;
    lich_ik_transform(mats.data(), mats.size(), transform);
}
