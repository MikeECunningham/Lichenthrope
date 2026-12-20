// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// The asset manager and Bullet retain ownership of the objects borrowed below.
#include <algorithm>
#include <cstddef>
#include <type_traits>

namespace {
struct LichShapeSource {
    vec3 scale, location;
    quaternion rotation;
};
struct LichShape {
    unsigned kind;
    float radius;
    vec3 scale, location;
    quaternion rotation;
};
struct LichChain {
    int tip, length;
};
struct LichRigAsset {
    const FZXAsset* file;
    const Skeleton* skeleton;
    const int *parents, *symmetry;
    size_t bones, pairs, objects;
    vec3 center;
    float scale;
    LichChain (*chain)(const Skeleton*, const char*);
    const char* (*object)(const FZXAsset*, size_t, LichShapeSource&);
};
struct LichRigBody {
    int points[2];
    vec3 start, end;
};
struct LichRigCreate {
    Skeleton* skeleton;
    BulletWorld* world;
    std::vector<btConvexShape*>* children;
    void (*bone)(const Skeleton*, size_t, LichRigBody&);
    void (*capsule)(const LichRigBody&, mat4&);
    void (*create)(LichRigCreate*, size_t, const LichRigBody&, bool, const mat4&, const LichShape*, size_t,
                   mat4&);
    void (*finish)(Skeleton*, size_t, const vec3&);
    void (*connect)(LichRigCreate*, size_t, size_t, int);
};

extern "C" void lich_rig_create(const LichRigAsset&, LichRigCreate*);
static_assert(sizeof(LichShapeSource) == 40 && sizeof(LichShape) == 48 && sizeof(LichRigBody) == 32,
              "Update Rust's FZX fields");
static btVector3 toBullet(const vec3& v) {
    return btVector3(v[0], v[1], v[2]);
}
static btConvexShape* makeShape(const LichShape& child) {
    if (child.kind == 3)
        return new btBoxShape(toBullet(child.scale));
    if (child.kind == 2) {
        const float radius[2] = {child.radius, child.radius};
        const btVector3 ends[2] = {btVector3(0, -child.scale[1], 0), btVector3(0, child.scale[1], 0)};
        return new btMultiSphereShape(ends, radius, 2);
    }
    btVector3 center(0, 0, 0);
    auto* shape = new btMultiSphereShape(&center, &child.radius, 1);
    shape->setLocalScaling(toBullet(child.scale));
    return shape;
}
static LichChain findChain(const Skeleton* s, const char* name) {
    auto it = s->simple_ik_bones.find(name);
    if (it == s->simple_ik_bones.end())
        return {-1, 0};
    return {it->second.bone_id, it->second.chain_length};
}
} // namespace

void Skeleton::CreatePhysicsSkeleton(float scale, const FZXAssetRef& fzx_ref) {
    const auto& data = skeleton_asset_ref->GetData();
    const FZXAsset* file = fzx_ref.valid() ? &*fzx_ref : nullptr;
    LichRigAsset asset{file,
                       this,
                       parents.data(),
                       data.symmetry.data(),
                       std::min(bones.size(), parents.size()),
                       data.symmetry.size(),
                       file ? file->objects.size() : 0,
                       data.old_model_center,
                       scale,
                       findChain,
                       [](const FZXAsset* f, size_t i, LichShapeSource& shape) {
                           const auto& o = f->objects[i];
                           shape = {o.scale, o.location, o.rotation};
                           return o.label.c_str();
                       }};
    physics_joints.clear();
    LichRigCreate create{
        this,
        bullet_world,
        &child_shapes,
        [](const Skeleton* s, size_t i, LichRigBody& bone) {
            const auto* p = s->bones[i].points;
            bone = {{p[0], p[1]}, s->points.at(p[0]), s->points.at(p[1])};
        },
        [](const LichRigBody& b, mat4& m) { m = BulletWorld::GetCapsuleTransform(b.start, b.end); },
        [](LichRigCreate* ctx, size_t i, const LichRigBody& b, bool custom, const mat4& pose,
           const LichShape* parts, size_t count, mat4& in_world) {
            auto& bone = ctx->skeleton->physics_bones[i];
            auto& body = bone.bullet_object;
            if (count == 0) {
                const int flags = custom ? BW_NO_DYNAMIC_COLLISIONS | BW_NO_STATIC_COLLISIONS : 0;
                body = ctx->world->CreateCapsule(b.start, b.end, 0.05f, bone.physics_mass, flags);
            } else {
                auto* compound = new btCompoundShape();
                SharedShapePtr shape(compound);
                for (size_t j = 0; j < count; ++j) {
                    const auto& part = parts[j];
                    auto* child = makeShape(part);
                    ctx->children->push_back(child);
                    const auto& q = part.rotation;
                    btTransform trans(btQuaternion(q[0], q[1], q[2], q[3]), toBullet(part.location));
                    compound->addChildShape(trans, child);
                }
                body = ctx->world->CreateRigidBody(shape, bone.physics_mass);
                body->SetTransform(pose);
            }
            if (custom)
                body->SetVisibility(true);
            body->SetGravity(false);
            body->color = vec3(0.8f);
            in_world = body->GetTransform();
        },
        [](Skeleton* s, size_t i, const vec3& offset) {
            auto& bone = s->physics_bones[i];
            bone.bullet_object->com_offset = offset;
            bone.bone = int(i);
            bone.initial_position = bone.bullet_object->GetPosition();
            bone.initial_rotation = bone.bullet_object->GetRotation();
        },
        [](LichRigCreate* ctx, size_t a, size_t b, int point) {
            auto& s = *ctx->skeleton;
            auto* left = s.physics_bones[a].bullet_object;
            auto* right = s.physics_bones[b].bullet_object;
            auto* joint = ctx->world->AddBallJoint(left, right, s.points[point]);
            s.physics_joints.emplace_back();
            auto& link = s.physics_joints.back();
            link.type = BALL_JOINT;
            link.bt_joint = joint;
            link.bt_bone[0] = left;
            link.bt_bone[1] = right;
        }};
    lich_rig_create(asset, &create);
}

namespace {
struct LichRigNode {
    BulletObject* object;
    int parent;
    short group, flags;
    bool fixed, visible;
};
struct LichRigJoint {
    BulletObject* bones[2];
    btTypedConstraint *main, *fixed;
    bool enabled, rotational;
};
struct LichRigView {
    Skeleton* rig;
    BulletWorld* world;
    size_t bones, joints, nulls;
    LichRigNode (*bone)(Skeleton*, size_t);
    LichRigJoint (*joint)(Skeleton*, size_t);
    btTypedConstraint* (*missing)(Skeleton*, size_t);
    void (*link_body)(BulletWorld*, BulletObject*, bool);
    void (*link_joint)(BulletWorld*, btTypedConstraint*, bool);
};
static LichRigView rigView(Skeleton* r, BulletWorld* w) {
    return {r,
            w,
            r->physics_bones.size(),
            r->physics_joints.size(),
            r->null_constraints.size(),
            [](Skeleton* s, size_t i) {
                auto* b = s->physics_bones[i].bullet_object;
                return LichRigNode{b,
                                   i < s->parents.size() ? s->parents[i] : -1,
                                   short(b ? b->collision_group : 0),
                                   short(b ? b->collision_flags : 0),
                                   i < s->fixed_obj.size() && s->fixed_obj[i],
                                   i < s->has_verts_assigned.size() && s->has_verts_assigned[i]};
            },
            [](Skeleton* s, size_t i) {
                const auto& j = s->physics_joints[i];
                return LichRigJoint{{j.bt_bone[0], j.bt_bone[1]},
                                    j.bt_joint,
                                    j.fixed_joint,
                                    j.fixed_joint_enabled,
                                    j.type == ROTATION_JOINT};
            },
            [](Skeleton* s, size_t i) { return s->null_constraints[i]; },
            [](BulletWorld* world, BulletObject* obj, bool link) {
                if (link)
                    world->LinkObject(obj);
                else
                    world->UnlinkObject(obj);
            },
            [](BulletWorld* world, btTypedConstraint* c, bool link) {
                if (link)
                    world->LinkConstraint(c);
                else
                    world->UnlinkConstraint(c);
            }};
}
extern "C" {
void lich_rig_link(const LichRigView&, bool);
void lich_rig_gravity(const LichRigView&, bool, void (*)(BulletObject*, bool));
void lich_rig_com(const LichRigView&, float (*)(BulletObject*, vec3&), vec3&);
void lich_rig_strength(const LichRigView&, btTypedConstraint*, bool&, float,
                       void (*)(BulletWorld*, btTypedConstraint*, float));
void lich_rig_nulls(const LichRigView&, bool (*)(BulletWorld*, BulletObject*, BulletObject*),
                    void (*)(BulletWorld*, Skeleton*, size_t, size_t));
void lich_rig_reduce(const LichRigView&, float, LichChain, void (*)(Skeleton*, size_t, float*),
                     void (*)(Skeleton*, size_t, const float*));
void lich_rig_limits(bool, float, const float*, const float*, const float*, vec3&, vec3&);
void lich_rig_refresh(const LichRigView&, const BoneTransform*, size_t,
                      size_t (*)(Skeleton*, BulletObject*, vec3&),
                      void (*)(btTypedConstraint*, const mat4&, const mat4&));
void lich_rig_twist(const LichRigView&, bool, void (*)(Skeleton*, size_t, mat4&),
                    void (*)(BulletObject*, mat4&, mat4&),
                    void (*)(BulletObject*, const mat4&, const vec3&, bool));
}
} // namespace

void Skeleton::SetGravity(bool enable) {
    lich_rig_gravity(rigView(this, bullet_world), enable,
                     [](BulletObject* body, bool value) { body->SetGravity(value); });
}
void Skeleton::LinkToBulletWorld() {
    lich_rig_link(rigView(this, bullet_world), true);
}
void Skeleton::UnlinkFromBulletWorld() {
    lich_rig_link(rigView(this, bullet_world), false);
}

void Skeleton::SetGFStrength(PhysicsJoint& joint, float strength) {
    lich_rig_strength(
        rigView(this, bullet_world), joint.fixed_joint, joint.fixed_joint_enabled, strength,
        [](BulletWorld* w, btTypedConstraint* c, float amount) { w->SetJointStrength(c, amount); });
}

vec3 Skeleton::GetCenterOfMass() {
    vec3 result;
    lich_rig_com(
        rigView(this, bullet_world),
        [](BulletObject* body, vec3& pos) {
            pos = body->GetPosition();
            return body->GetMass();
        },
        result);
    return result;
}
void Skeleton::AddNullConstraints() {
    lich_rig_nulls(
        rigView(this, bullet_world),
        [](BulletWorld* w, BulletObject* a, BulletObject* b) { return bool(w->CheckCollision(a, b)); },
        [](BulletWorld* w, Skeleton* s, size_t i, size_t j) {
            auto &a = s->physics_bones[i], &b = s->physics_bones[j];
            s->null_constraints.push_back(w->AddNullConstraint(a.bullet_object, b.bullet_object));
            LOGD << "Creating null constraint between "
                 << LabelFromBone(a.bone, s->simple_ik_bones, s->parents) << " and "
                 << LabelFromBone(b.bone, s->simple_ik_bones, s->parents) << std::endl;
        });
    LOGD << null_constraints.size() << " null constraints." << std::endl;
}
void Skeleton::ApplyJointRange(PhysicsJoint* j) {
    if (!j->bt_joint || (j->type != HINGE_JOINT && j->type != ROTATION_JOINT))
        return;
    const bool hinge = j->type == HINGE_JOINT;
    vec3 low, high;
    lich_rig_limits(hinge, hinge ? j->initial_angle : 0, j->stop_angle, hinge ? nullptr : j->stop_angle + 2,
                    hinge ? nullptr : j->stop_angle + 4, low, high);
    if (hinge)
        static_cast<btHingeConstraint*>(j->bt_joint)->setLimit(low[0], high[0]);
    else {
        auto* c = static_cast<btGeneric6DofConstraint*>(j->bt_joint);
        c->setAngularLowerLimit(toBullet(low));
        c->setAngularUpperLimit(toBullet(high));
    }
}
void Skeleton::ReduceROM(float amount) {
    lich_rig_reduce(
        rigView(this, bullet_world), amount, findChain(this, "tail"),
        [](Skeleton* s, size_t i, float* values) {
            std::copy_n(s->physics_joints[i].stop_angle, 6, values);
        },
        [](Skeleton* s, size_t i, const float* values) {
            auto& j = s->physics_joints[i];
            std::copy_n(values, 6, j.stop_angle);
            ApplyJointRange(&j);
        });
}
void Skeleton::RefreshFixedJoints(const std::vector<BoneTransform>& mats) {
    lich_rig_refresh(
        rigView(this, bullet_world), mats.data(), mats.size(),
        [](Skeleton* s, BulletObject* obj, vec3& offset) {
            offset = obj->com_offset;
            return size_t(s->phys_id[obj]);
        },
        BulletWorld::UpdateFixedJoint);
}
void Skeleton::UpdateTwistBones(bool update) {
    lich_rig_twist(
        rigView(this, bullet_world), update,
        [](Skeleton* s, size_t i, mat4& bind) {
            auto& bone = s->physics_bones[i];
            bind = bone.initial_rotation;
            bind.SetTranslationPart(bone.initial_position);
        },
        [](BulletObject* b, mat4& raw, mat4& display) {
            raw = b->GetTransform();
            display = b->GetRotation();
            display.SetTranslationPart(b->GetPosition());
        },
        [](BulletObject* b, const mat4& rotation, const vec3& position, bool advance) {
            b->SetRotation(rotation);
            b->SetPosition(position);
            if (advance)
                b->UpdateTransform();
        });
}

namespace {
struct LichRigLayout {
    size_t bones, vertices, joints;
    const int* parents;
    const vec4 *ids, *weights;
    int toes[2], hands[2];
    const SkeletonFileData* source;
    bool (*pair)(const SkeletonFileData*, size_t, int*);
    float (*mass)(Skeleton*, size_t);
    void (*store)(Skeleton*, size_t, float, bool, bool);
};
struct LichRigPrune {
    void (*remove_joint)(Skeleton*, size_t);
    void (*shift_joint)(Skeleton*, size_t, size_t, size_t);
    void (*color)(BulletObject*, BulletObject*);
    void (*remove_bone)(BulletWorld*, Skeleton*, size_t, bool);
    void (*parent)(Skeleton*, size_t, int);
};
extern "C" void lich_rig_layout(Skeleton*, const LichRigLayout&);
extern "C" void lich_rig_prune(const LichRigView&, const LichRigPrune&);
static_assert(sizeof(vec4) == 4 * sizeof(float));
void loadRigLayout(Skeleton* s, const SkeletonFileData& data) {
    s->has_verts_assigned.assign(s->bones.size(), false);
    s->fixed_obj.assign(s->bones.size(), false);
    s->parents = data.hier_parents;
    s->parents.resize(s->bones.size(), -1);
    const LichRigLayout layout{s->bones.size(),
                               std::min(data.model_bone_ids.size(), data.model_bone_weights.size()),
                               data.joints.size(),
                               s->parents.data(),
                               data.model_bone_ids.data(),
                               data.model_bone_weights.data(),
                               {findChain(s, "left_leg").tip, findChain(s, "right_leg").tip},
                               {findChain(s, "leftarm").tip, findChain(s, "rightarm").tip},
                               &data,
                               [](const SkeletonFileData* d, size_t i, int* pair) {
                                   const auto& joint = d->joints[i];
                                   if (joint.type != _fixed_joint)
                                       return false;
                                   std::copy_n(joint.bone_id, 2, pair);
                                   return true;
                               },
                               [](Skeleton* s, size_t i) { return s->bones[i].mass; },
                               [](Skeleton* s, size_t i, float mass, bool fixed, bool visible) {
                                   s->physics_bones[i].physics_mass = mass;
                                   s->fixed_obj[i] = fixed;
                                   s->has_verts_assigned[i] = visible;
                               }};
    lich_rig_layout(s, layout);
}
void pruneRig(Skeleton* rig, BulletWorld* world) {
    static const LichRigPrune actions{[](Skeleton* s, size_t j) { s->DeleteJoint(&s->physics_joints[j]); },
                                      [](Skeleton* s, size_t j, size_t a, size_t b) {
                                          s->ShiftJoint(s->physics_joints[j], int(a), int(b));
                                      },
                                      [](BulletObject* parent, BulletObject* child) {
                                          parent->color = vec3(1.0f, 0.0f, 0.0f);
                                          child->color = vec3(0.5f);
                                      },
                                      [](BulletWorld* w, Skeleton* s, size_t i, bool destroy) {
                                          auto& body = s->physics_bones[i].bullet_object;
                                          if (destroy)
                                              w->RemoveObject(&body);
                                          else
                                              w->UnlinkObjectPermanent(body);
                                      },
                                      [](Skeleton* s, size_t i, int parent) { s->parents.at(i) = parent; }};
    lich_rig_prune(rigView(rig, world), actions);
}
} // namespace
