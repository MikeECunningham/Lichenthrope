// Copyright 2022 Wolfire Games LLC. Apache-2.0. Lichenthrope Bullet adapter.
#include <cstddef>
#include <type_traits>

static_assert(std::is_same<btScalar, float>::value && sizeof(float) == 4 && sizeof(int) == 4,
              "Body interpolation requires single-precision Bullet");
static_assert(std::is_standard_layout<mat4>::value && offsetof(mat4, entries) == 0 &&
              sizeof(mat4) == 16 * sizeof(float), "Unexpected history matrix layout");

extern "C" {
void lich_body_point(const float *, const float *, float *);
void lich_body_apply(const float *, const float *, float *);
void lich_body_origin(const float *, const float *, const float *, float *);
void lich_body_position(const float *, const float *, float *);
void lich_body_display(float *, const float *, const float *);
void lich_body_target_velocity(const float *, const float *, float, int, float *);
float lich_bt_diff_angle(const btTransform *,const btTransform *,btVector3 *);
void lich_body_angular_velocity(const float *, float, float, int, float *);
void lich_body_local_velocity(const float *, const float *, const float *, float *);
void lich_body_add_velocity(const float *, const float *, float *);
float lich_body_inertia(const float *, const float *, const float *, const float *, const float *);
void lich_body_mix_velocity(const float *, const float *, const float *, const float *, float, float *, float *);
int lich_body_mix_origin(const float *, const float *, float, float, float *);
void lich_body_interp_position(const float *, const float *, float, float *);
void lich_body_interp_rotation(const float *, const float *, float, float *);
std::size_t lich_body_history_weight(float, int, int, float, float *);
void lich_body_record(const float *, float *, float *, mat4 *, std::size_t);
}

extern "C" {
void lich_game_from_gl(const float*,const btVector3*,btTransform*);
void lich_game_from_quat(const float*,const btVector3*,btTransform*);
void lich_bt_orientation(const btMatrix3x3*,float*);
void lich_game_restore_inertia(const btVector3*,btVector3*);
int lich_game_awake(int);
}
static btVector3 BodyOrigin(const BulletObject &obj, const float *position) {
    vec3 result;
    lich_body_origin(obj.GetTransform().entries, position, obj.com_offset.entries, result.entries);
    return btVector3(result[0], result[1], result[2]);
}

void BulletObject::SetPosition(const vec3 &position) {
    btTransform world = body->getWorldTransform();
    world.setOrigin(BodyOrigin(*this, position.entries));
    ValidateTransform(world);
    body->setWorldTransform(world);
}

void BulletObject::SetTransform(const vec4 &position, const mat4 &rotation, const vec4 &scale) {
    btTransform world;
    lich_game_from_gl(rotation.entries,nullptr,&world);
    world.setOrigin(BodyOrigin(*this, position.entries));
    shape->setLocalScaling(btVector3(scale[0], scale[1], scale[2]));
    ValidateTransform(world);
    body->setWorldTransform(world);
}

vec3 BulletObject::GetPosition() const {
    vec3 result;
    lich_body_position(GetTransform().entries, com_offset.entries, result.entries);
    return result;
}

void BulletObject::ApplyTransform(const mat4 &transform) {
    mat4 result;
    lich_body_apply(transform.entries, GetTransform().entries, result.entries);
    SetTransform(result);
}

vec3 BulletObject::ObjectToWorld(const vec3 &point) {
    transform = GetTransform();
    vec3 result;
    lich_body_point(transform.entries, point.entries, result.entries);
    return result;
}

vec3 BulletObject::WorldToObject(const vec3 &world_point) {
    transform = GetTransform();
    vec3 result;
    lich_body_point(invert(transform).entries, world_point.entries, result.entries);
    return result;
}

void BulletObject::SetPositionAndVel(const vec3 &position, int frames) {
    vec3 velocity;
    lich_body_target_velocity(GetPosition().entries, position.entries, game_timer.timestep, frames, velocity.entries);
    SetLinearVelocity(velocity);
}

static void SetBodyRotationTarget(BulletObject &obj, btTransform &target, int frames) {
    const auto &current = obj.body->getWorldTransform();
    target.setOrigin(current.getOrigin());
    btVector3 axis;
    btScalar angle = lich_bt_diff_angle(&current, &target, &axis);
    vec3 velocity;
    lich_body_angular_velocity(&axis[0], angle, game_timer.timestep, frames, velocity.entries);
    obj.SetAngularVelocity(velocity);
}

void BulletObject::SetRotationAndVel(const mat4 &rotation, int frames) {
    btTransform target;
    lich_game_from_gl(rotation.entries,nullptr,&target);
    SetBodyRotationTarget(*this, target, frames);
}

void BulletObject::SetRotationAndVel(const quaternion &rotation, int frames) {
    btTransform target;
    lich_game_from_quat(rotation.entries,&body->getWorldTransform().getOrigin(),&target);
    SetBodyRotationTarget(*this, target, frames);
}

vec3 BulletObject::GetVelocityAtLocalPoint(const vec3 &point) {
    vec3 velocity;
    lich_body_local_velocity(&body->getLinearVelocity()[0], &body->getAngularVelocity()[0],
                             point.entries, velocity.entries);
    return velocity;
}

void BulletObject::AddAngularVelocity(const vec3 &vel) {
    vec3 result;
    lich_body_add_velocity(&body->getAngularVelocity()[0], vel.entries, result.entries);
    SetAngularVelocity(result);
}

void BulletObject::AddLinearVelocity(const vec3 &vel) {
    vec3 result;
    lich_body_add_velocity(&body->getLinearVelocity()[0], vel.entries, result.entries);
    SetLinearVelocity(result);
}

void BulletObject::MixObjectVel(const BulletObject *other, float how_much) {
    vec3 linear, angular;
    lich_body_mix_velocity(&body->getLinearVelocity()[0], &body->getAngularVelocity()[0],
                           &other->body->getLinearVelocity()[0], &other->body->getAngularVelocity()[0],
                           how_much, linear.entries, angular.entries);
    SetLinearVelocity(linear);
    SetAngularVelocity(angular);
}

void BulletObject::MixObjectTransform(const BulletObject *other, float how_much) {
    btTransform current = body->getWorldTransform();
    const auto &target = other->body->getWorldTransform();
    const auto result = slerp(current.getRotation(), target.getRotation(), how_much);
    vec3 position;
    if (!lich_body_mix_origin(&current.getOrigin()[0], &target.getOrigin()[0],
                              how_much, result[0], position.entries)) return;
    current.setRotation(result);
    current.setOrigin(btVector3(position[0], position[1], position[2]));
    ValidateTransform(current);
    body->setWorldTransform(current);
}

float BulletObject::GetMomentOfInertia(const vec3 &axis) {
    const auto &inv = body->getInvInertiaTensorWorld();
    return lich_body_inertia(&inv[0][0], &inv[1][0], &inv[2][0], &body->getAngularFactor()[0], axis.entries);
}

static mat4 BodyDisplayMatrix(const BulletObject &obj) {
    mat4 matrix = obj.GetTransform();
    const auto &scale = obj.shape->getLocalScaling();
    lich_body_display(matrix.entries, obj.com_offset.entries, &scale[0]);
    return matrix;
}

void BulletObject::GetDisplayTransform(btTransform *display_transform) {
    lich_game_from_gl(BodyDisplayMatrix(*this).entries,nullptr,display_transform);
}

void BulletObject::FixDiscontinuity() {
    transform = BodyDisplayMatrix(*this);
    old_transform = transform;
}

void BulletObject::UpdateTransform() {
    if (keep_history && transform_history.empty()) transform_history.resize(1);
    lich_body_record(BodyDisplayMatrix(*this).entries, transform.entries, old_transform.entries,
                     transform_history.data(), keep_history ? transform_history.size() : 0);
}

vec3 BulletObject::GetInterpWeightPosition(float weight) {
    vec3 result;
    lich_body_interp_position(old_transform.entries, transform.entries, weight, result.entries);
    return result;
}

mat4 BulletObject::GetInterpWeightRotation(float weight) {
    mat4 result;
    lich_body_interp_rotation(old_transform.entries, transform.entries, weight, result.entries);
    return result;
}

vec3 BulletObject::GetInterpPosition() {
    return GetInterpWeightPosition(game_timer.GetInterpWeight());
}

mat4 BulletObject::GetInterpRotation() {
    return GetInterpWeightRotation(game_timer.GetInterpWeight());
}

vec3 BulletObject::GetInterpPositionX(int num, int progress) {
    return GetInterpWeightPosition(game_timer.GetInterpWeightX(num, progress));
}

mat4 BulletObject::GetInterpRotationX(int num, int progress) {
    return GetInterpWeightRotation(game_timer.GetInterpWeightX(num, progress));
}

static std::size_t BodyHistoryWindow(BulletObject &obj, int num, int progress, float offset, float *weight) {
    const auto base = lich_body_history_weight(game_timer.timestep_error, num, progress, offset, weight);
    auto &history = obj.transform_history;
    // Before the first recorded frame, use the current display transform.
    if (history.empty()) history.push_back(obj.transform);
    if (history.size() < base + 2) history.resize(base + 2, history.back());
    return base;
}

vec3 BulletObject::GetHistoryInterpPositionX(int num, int progress, float offset) {
    float weight;
    const auto base = BodyHistoryWindow(*this, num, progress, offset, &weight);
    vec3 result;
    lich_body_interp_position(transform_history[base + 1].entries, transform_history[base].entries,
                              weight, result.entries);
    return result;
}

mat4 BulletObject::GetHistoryInterpRotationX(int num, int progress, float offset) {
    float weight;
    const auto base = BodyHistoryWindow(*this, num, progress, offset, &weight);
    mat4 result;
    lich_body_interp_rotation(transform_history[base + 1].entries, transform_history[base].entries,
                              weight, result.entries);
    return result;
}

void BulletObject::SetRotation(const mat4 &rotation) {
    btTransform out;
    lich_game_from_gl(rotation.entries,&body->getWorldTransform().getOrigin(),&out);
    ValidateTransform(out);
    body->setWorldTransform(out);
}

void BulletObject::SetRotation(const quaternion &rotation) {
    btTransform out;
    lich_game_from_quat(rotation.entries,&body->getWorldTransform().getOrigin(),&out);
    ValidateTransform(out);
    body->setWorldTransform(out);
}

void BulletObject::SetTransform(const mat4 &transform) {
    btTransform out;
    lich_game_from_gl(transform.entries,nullptr,&out);
    ValidateTransform(out);
    body->setWorldTransform(out);
}

quaternion BulletObject::GetQuatRotation() {
    vec4 q;
    lich_bt_orientation(&body->getWorldTransform().getBasis(),q.entries);
    return quaternion(q);
}

void BulletObject::SetMass(float mass) {
    btVector3 inertia;
    lich_game_restore_inertia(&body->getInvInertiaDiagLocal(),&inertia);
    body->setMassProps(mass,inertia);
    SetGravity(true);
}

bool BulletObject::IsActive() {
    static_assert(ACTIVE_TAG==1 && DISABLE_DEACTIVATION==4,"Review body activation states");
    return lich_game_awake(body->getActivationState())!=0;
}
