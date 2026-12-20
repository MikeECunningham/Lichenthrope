// Adapted from Source/Objects/riggedobject.cpp, Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0

namespace {
using ReadSample = bool (*)(RiggedObject*, size_t, float*, float*);
using ReadRotation = bool (*)(RiggedObject*, size_t, float*, float*);
using ApplyForce = void (*)(RiggedObject*, size_t, const float*);

struct RagdollBones {
    RiggedObject* rig;
    size_t count;
    ReadSample read;

    RagdollBones(RiggedObject* r, ReadSample sample)
        : rig(r), count(r->skeleton_.physics_bones.size()), read(sample) {}
};
struct JointEnds {
    const BulletObject *a, *b;
};
struct RagdollJoints {
    RiggedObject* rig;
    size_t bodies, joints, frame_bones, weights;
    const BulletObject* (*body)(RiggedObject*, size_t);
    JointEnds (*ends)(RiggedObject*, size_t);
    float (*weight)(RiggedObject*, size_t);
    void (*set_strength)(RiggedObject*, size_t, float);
};
extern "C" {
    void lich_ragdoll_position(const RagdollBones*, float*);
    void lich_ragdoll_weighted_mean(const RagdollBones*, bool, float*);
    void lich_ragdoll_rotation(RiggedObject*, size_t, ReadRotation, float*);
    void lich_ragdoll_force(const RagdollBones*, const float*, const float*, const float*, ApplyForce);
    void lich_ragdoll_joints(const RagdollJoints*, float);
}

void UpdateRagdollJoints(RiggedObject* rig, float strength) {
    const RagdollJoints joints{
        rig, rig->skeleton_.physics_bones.size(), rig->skeleton_.physics_joints.size(),
        rig->animation_frame_bone_matrices.size(), rig->pose_output_.physics_weights.size(),
        [](RiggedObject* r, size_t i) -> const BulletObject* {
            return r->skeleton_.physics_bones[i].bullet_object;
        },
        [](RiggedObject* r, size_t i) {
            const auto& joint = r->skeleton_.physics_joints[i];
            return JointEnds{joint.bt_bone[0], joint.bt_bone[1]};
        },
        [](RiggedObject* r, size_t i) { return r->pose_output_.physics_weights[i]; },
        [](RiggedObject* r, size_t i, float amount) {
            r->skeleton_.SetGFStrength(r->skeleton_.physics_joints[i], amount);
        }};
    lich_ragdoll_joints(&joints, strength);
}

void DistributeRagdollForce(RiggedObject* rig, const vec3& force, const vec3& point,
                            const float* line) {
    const RagdollBones bones(rig, [](RiggedObject* r, size_t i, float* pos, float* mass) {
        BulletObject* body = r->skeleton_.physics_bones[i].bullet_object;
        if (!body || r->skeleton_.fixed_obj[i]) return false;
        std::copy_n(body->GetPosition().entries, 3, pos);
        *mass = body->GetMass();
        return true;
    });
    lich_ragdoll_force(&bones, force.entries, point.entries, line,
        [](RiggedObject* r, size_t i, const float* f) {
            BulletObject* body = r->skeleton_.physics_bones[i].bullet_object;
            body->ApplyForceAtWorldPoint(body->GetPosition(), vec3(f[0], f[1], f[2]));
        });
}

template<vec3 (BulletObject::*getter)() const>
vec3 RagdollVelocity(RiggedObject* rig) {
    const RagdollBones bones(rig, [](RiggedObject* r, size_t i, float* v, float* mass) {
        BulletObject* body = r->skeleton_.physics_bones[i].bullet_object;
        if (!body || !body->linked) return false;
        *mass = body->GetMass();
        std::copy_n((body->*getter)().entries, 3, v);
        return true;
    });
    vec3 result;
    lich_ragdoll_weighted_mean(&bones, false, result.entries);
    return result;
}
}  // namespace

void RiggedObject::ApplyForceToRagdoll(const vec3& force, const vec3& position) {
    DistributeRagdollForce(this, force, position, nullptr);
}

void RiggedObject::ApplyForceLineToRagdoll(const vec3& force, const vec3& position, const vec3& line_dir) {
    DistributeRagdollForce(this, force, position, line_dir.entries);
}

vec3 RiggedObject::GetAvgPosition() {
    const RagdollBones bones(this, [](RiggedObject* r, size_t i, float* pos, float*) {
        BulletObject* body = r->skeleton_.physics_bones[i].bullet_object;
        if (!body) return false;
        std::copy_n(body->GetPosition().entries, 3, pos);
        return true;
    });
    vec3 result;
    lich_ragdoll_position(&bones, result.entries);
    return result;
}

vec3 RiggedObject::GetAvgVelocity() {
    return RagdollVelocity<&BulletObject::GetLinearVelocity>(this);
}

vec3 RiggedObject::GetAvgAngularVelocity() {
    return RagdollVelocity<&BulletObject::GetAngularVelocity>(this);
}

quaternion RiggedObject::GetAvgRotation() {
    quaternion result;
    lich_ragdoll_rotation(this, skeleton_.physics_bones.size(),
        [](RiggedObject* r, size_t i, float* rotation, float* mass) {
            const auto& bone = r->skeleton_.physics_bones[i];
            if (!bone.bullet_object) return false;
            const mat4 rel = bone.bullet_object->GetRotation() * invert(bone.initial_rotation);
            std::copy_n(rel.entries, 16, rotation);
            *mass = bone.bullet_object->GetMass();
            return true;
        }, result.entries);
    return result;
}

static vec3 GetFrameCenterOfMass(RiggedObject* rig) {
    const RagdollBones bones(rig, [](RiggedObject* r, size_t i, float* pos, float* mass) {
        std::copy_n(r->animation_frame_bone_matrices[i].origin.entries, 3, pos);
        *mass = r->skeleton_.bones[i].mass;
        return true;
    });
    vec3 result;
    lich_ragdoll_weighted_mean(&bones, true, result.entries);
    return result;
}
