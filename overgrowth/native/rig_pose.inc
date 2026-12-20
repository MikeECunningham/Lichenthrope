// RiggedObject pose scheduling and ragdoll handoff.
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct LichPoseClock {
    int until, current, previous, period;
};
struct LichPosePlan {
    LichPoseClock clock;
    unsigned char step;
    bool twist, sample, recent;
};
struct LichDrive {
    BulletObject* (*body)(RiggedObject*, size_t);
    void (*velocity)(BulletObject*, const BoneTransform&, int);
    void (*rotate)(BulletObject*, const quaternion&);
    void (*position)(BulletObject*, const vec3&);
    void (*discontinuity)(BulletObject*);
    void (*advance)(BulletObject*);
};
struct LichHandoff {
    RiggedObject* rig;
    size_t bones, joints;
    BulletObject* (*body)(RiggedObject*, size_t);
    void (*activate)(BulletObject*);
    void (*history)(BulletObject*, int, int);
    void (*damp)(BulletObject*, float);
    void (*sleep)(BulletObject*);
    void (*sleep_items)(RiggedObject*);
    void (*constrain_items)(RiggedObject*, bool);
    void (*link)(RiggedObject*, bool);
    void (*relax)(RiggedObject*, size_t);
    void (*reset)(RiggedObject*);
    void (*set_animated)(RiggedObject*, bool);
    void (*twist)(RiggedObject*);
    int (*draw)();
};
extern "C" {
LichPosePlan lich_pose_prepare(LichPoseClock, bool, bool, bool, bool, bool, float, float);
unsigned char lich_pose_commit(unsigned char, bool);
LichPoseClock lich_pose_finish(int, int);
void lich_pose_frame(BoneTransform*, BoneTransform*, size_t, float, vec3&, float&, const vec3&, float, bool,
                     BoneTransform&);
void lich_pose_attachment(const BoneTransform&, BoneTransform&, float, mat4*);
void lich_pose_key(float&, float, float, bool, float);
void lich_pose_drive(RiggedObject*, const LichDrive&, const BoneTransform*, size_t, int, bool);
void lich_pose_activate(const LichHandoff&, bool, bool, int, int);
void lich_pose_damping(const LichHandoff&, float);
int lich_pose_recover(const LichHandoff&, bool, int, int);
}
static_assert(RiggedObject::kPoseNone == 0 && RiggedObject::kPoseAnimated == 1 &&
              RiggedObject::kPoseRagdoll == 2);
static BulletObject* bodyAt(RiggedObject* r, size_t i) {
    return r->skeleton_.physics_bones[i].bullet_object;
}
static const LichDrive drive{bodyAt,
                             [](BulletObject* b, const BoneTransform& t, int frames) {
                                 b->SetRotationAndVel(t.rotation, frames);
                                 b->SetPositionAndVel(t.origin, frames);
                             },
                             [](BulletObject* b, const quaternion& q) { b->SetRotation(q); },
                             [](BulletObject* b, const vec3& p) { b->SetPosition(p); },
                             [](BulletObject* b) { b->FixDiscontinuity(); },
                             [](BulletObject* b) { b->UpdateTransform(); }};
static LichHandoff handoff(RiggedObject* rig) {
    return {
        rig,
        rig->skeleton_.physics_bones.size(),
        rig->skeleton_.physics_joints.size(),
        bodyAt,
        [](BulletObject* b) { b->Activate(); },
        [](BulletObject* b, int period, int elapsed) {
            b->old_transform.SetTranslationPart(b->GetInterpPositionX(period, elapsed));
            b->old_transform.SetRotationPart(b->GetInterpRotationX(period, elapsed));
        },
        [](BulletObject* b, float amount) { b->SetDamping(amount); },
        [](BulletObject* b) { b->Sleep(); },
        [](RiggedObject* r) {
            for (auto& item : r->stuck_items.items)
                item.item->SleepPhysics();
        },
        [](RiggedObject* r, bool add) {
            for (auto& item : r->stuck_items.items) {
                if (add) {
                    item.item.ActivatePhysics();
                    item.item.AddConstraint(bodyAt(r, item.bone_id));
                } else
                    item.item.RemoveConstraint();
            }
        },
        [](RiggedObject* r, bool link) {
            if (link)
                r->skeleton_.LinkToBulletWorld();
            else
                r->skeleton_.UnlinkFromBulletWorld();
        },
        [](RiggedObject* r, size_t i) { r->skeleton_.SetGFStrength(r->skeleton_.physics_joints[i], 0.0f); },
        [](RiggedObject* r) { r->anim_client.Reset(); },
        [](RiggedObject* r, bool animated) {
            r->animated = animated;
            if (!animated)
                r->first_ragdoll_frame = true;
        },
        [](RiggedObject* r) { r->skeleton_.UpdateTwistBones(true); },
        []() { return rand(); }};
}
static void setPoseClock(RiggedObject* r, const LichPoseClock& c) {
    r->time_until_next_anim_update = c.until;
    r->curr_anim_update_time = c.current;
    r->prev_anim_update_time = c.previous;
    r->max_time_until_next_anim_update = c.period;
}
static BoneTransform applyPose(RiggedObject* r, float scale, bool animated) {
    auto& out = r->pose_output_;
    auto& frame = r->animation_frame_bone_matrices;
    BoneTransform world;
    lich_pose_frame(out.matrices.data(), frame.data(), std::min(frame.size(), out.matrices.size()), scale,
                    r->total_center_offset, r->total_rotation, out.delta_offset,
                    animated ? out.delta_rotation : 0.0f, animated, world);
    return world;
}
static void applyMorphs(RiggedObject* r, bool ragdoll, float strength) {
    std::map<std::string, MorphTarget*> targets;
    for (auto& m : r->morph_targets)
        targets[m.name] = &m;
    for (const auto& k : r->pose_output_.shape_keys) {
        auto it = targets.find(k.label);
        if (it != targets.end())
            lich_pose_key(it->second->anim_weight, k.weight, k.weight_weight, ragdoll, strength);
    }
}
} // namespace

void RiggedObject::RefreshRagdoll() {
    lich_pose_activate(handoff(this), animated, true, 0, 0);
}
void RiggedObject::Ragdoll(const vec3&) {
    lich_pose_activate(handoff(this), animated, false, GetTimeBetweenLastTwoAnimUpdates(),
                       GetTimeSinceLastAnimUpdate());
}
void RiggedObject::SetDamping(float amount) {
    lich_pose_damping(handoff(this), amount);
}
void RiggedObject::UnRagdoll() {
    time_until_next_anim_update =
        lich_pose_recover(handoff(this), animated, anim_update_period, time_until_next_anim_update);
}
