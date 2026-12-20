// AngelScript call boundary for traversal.rs. Only copy values here. Output
// parameters may be aliases of inputs in calls originating in mod scripts.
#include <Scripting/angelscript/ascollisions.h>
namespace {
struct LichShape { vec3 offset, scale; float radius; };
struct LichImpact { vec3 velocity; float fuel; bool ragdoll, death; };
struct LichSupport { vec3 point, normal; bool landing, wall_run; };
static_assert(sizeof(CollisionPoint)==44 && offsetof(CollisionPoint, normal)==12 &&
              offsetof(CollisionPoint, custom_normal)==24 && offsetof(CollisionPoint, id)==36 &&
              sizeof(LichShape)==28 && sizeof(LichImpact)==20 && sizeof(LichSupport)==28);
struct LichSteering { vec3 target, position; bool feet_moving; };
struct LichStride {
    float max_speed, limit, slope_cost, acceleration, phase, crouch_multiplier, duck, plant, step;
    bool controlled, wolf, cat;
};
static_assert(sizeof(LichStride)==40 && sizeof(LichSteering)==28);
struct AirThrust { float vertical, fuel, down; };
struct AirPhase { float progress; bool active, flipped; };
struct AirPair { float first, second; };
struct RollDuck { float target, velocity, amount; };
static_assert(sizeof(AirThrust)==12 && sizeof(AirPhase)==8 && sizeof(AirPair)==8 && sizeof(RollDuck)==12);
extern "C" {
    void lich_collision_shape(bool, float, float, float, float, LichShape*);
    void lich_air_impact(LichImpact*, const CollisionPoint*, size_t, const vec3*, float);
    void lich_air_support(LichSupport*, const CollisionPoint*, size_t, const vec3*, float, float, float);
    float lich_air_flail(const vec3*);
    AirPair lich_air_pose(const vec3*, float, float, float);
    void lich_ground_steer(LichSteering*, const vec3*, const vec3*, bool, bool, float);
    float lich_ground_stride(vec3*, const vec3*, const LichStride*);
    void lich_takeoff(const vec3*, const vec3*, float, vec3*);
    AirThrust lich_jump_thrust(float, float, float, bool, float, float);
    void lich_jump_velocity(const vec3*, const vec3*, float, float, vec3*);
    void lich_ground_space(const vec3*, const vec3*, bool, vec3*);
    void lich_add_acceleration(vec3*, const vec3*, float, float);
    float lich_ground_friction(vec3*, bool, float, float, float, float, int);
    float lich_flip_start(float);
    AirPhase lich_flip_progress(float, bool, bool, bool, float, float);
    AirPair lich_flip_tuck(float, float, bool, float, float);
    AirPair lich_flip_angle(float, float, float, float, int, float, float);
    AirPair lich_roll_angle(float, float, float, int);
    void lich_roll_motion(vec3*, const vec3*, float, int);
    RollDuck lich_roll_duck(float, float, float, float);
    bool lich_flip_landing(float);
}
void CharacterShape(bool grounded, float duck, float tuck, float bumper, float leg,
                    vec3& offset, vec3& scale, float& radius) {
    LichShape shape;
    lich_collision_shape(grounded, duck, tuck, bumper, leg, &shape);
    offset = shape.offset;
    scale = shape.scale;
    radius = shape.radius;
}
void AirImpact(SphereCollision& sphere, const vec3& correction, float step, vec3& velocity,
               float& fuel, bool& ragdoll, bool& death) {
    LichImpact impact = {velocity, fuel, false, false};
    lich_air_impact(&impact, sphere.contacts.data(), sphere.contacts.size(), &correction, step);
    velocity = impact.velocity;
    fuel = impact.fuel;
    ragdoll = impact.ragdoll;
    death = impact.death;
}
bool AirSupport(SphereCollision& sphere, const vec3& position, float threshold, float vertical,
                float air_time, bool& landed, vec3& normal, vec3& point) {
    LichSupport support;
    lich_air_support(&support, sphere.contacts.data(), sphere.contacts.size(),
                     &position, threshold, vertical, air_time);
    point = support.point;
    if (!landed && support.landing) {
        landed = true;
        normal = support.normal;
    }
    return support.wall_run;
}
void AirPose(const vec3& velocity, float lift, float launch, float time, float& up, float& flail) {
    const auto result = lich_air_pose(&velocity, lift, launch, time);
    up = result.first;
    flail = result.second;
}
void GroundSteer(vec3& target, vec3& position, bool& feet, const vec3& normal,
                 const vec3& velocity, bool controlled, bool sliding, float step) {
    LichSteering state = {target, position, feet};
    lich_ground_steer(&state, &normal, &velocity, controlled, sliding, step);
    target = state.target;
    position = state.position;
    feet = state.feet_moving;
}
float GroundStride(vec3& velocity, const vec3& tangent, float speed, float limit,
                   float cost, float acceleration, float phase, float crouch, float duck,
                   float plant, float step, bool controlled, bool wolf, bool cat) {
    const LichStride input = {speed,limit,cost,acceleration,phase,crouch,duck,plant,step,controlled,wolf,cat};
    vec3 value = velocity;
    const float new_limit = lich_ground_stride(&value, &tangent, &input);
    velocity = value;
    return new_limit;
}
void Takeoff(const vec3& input, const vec3& velocity, float limit, vec3& out) {
    vec3 result;
    lich_takeoff(&input, &velocity, limit, &result);
    out = result;
}
void JumpThrust(float& vertical, float& fuel, float& down, bool held, float burn, float dt) {
    const auto result = lich_jump_thrust(vertical, fuel, down, held, burn, dt);
    vertical = result.vertical;
    fuel = result.fuel;
    down = result.down;
}
void JumpVelocity(const vec3& target, const vec3& normal, float speed, float lift, vec3& out) {
    vec3 result;
    lich_jump_velocity(&target, &normal, speed, lift, &result);
    out = result;
}
void GroundSpace(const vec3& world, const vec3& normal, bool controlled, vec3& out) {
    vec3 result;
    lich_ground_space(&world, &normal, controlled, &result);
    out = result;
}
void AddAcceleration(vec3& velocity, const vec3& direction, float first, float second) {
    vec3 result = velocity;
    lich_add_acceleration(&result, &direction, first, second);
    velocity = result;
}
void FlipProgress(float& progress, bool& active, bool& flipped, bool roll, float speed, float dt) {
    const auto result = lich_flip_progress(progress, active, flipped, roll, speed, dt);
    progress = result.progress;
    active = result.active;
    flipped = result.flipped;
}
void FlipTuck(float velocity, float progress, bool active, float& tuck, float& target, float inertia) {
    const auto result = lich_flip_tuck(velocity, progress, active, tuck, inertia);
    target = result.first;
    tuck = result.second;
}
void FlipAngle(float& angle, float& velocity, float target, float dt, int frames, float accel, float inertia) {
    const auto result = lich_flip_angle(angle, velocity, target, dt, frames, accel, inertia);
    angle = result.first;
    velocity = result.second;
}
void RollAngle(float& angle, float& velocity, float target, float dt, int frames) {
    const auto result = lich_roll_angle(angle, target, dt, frames);
    angle = result.first;
    velocity = result.second;
}
void RollMotion(vec3& velocity, const vec3& direction, float speed, int frames) {
    vec3 result = velocity;
    lich_roll_motion(&result, &direction, speed, frames);
    velocity = result;
}
void UpdateRollDuck(float progress, float& target, float& velocity, float& amount) {
    const auto result = lich_roll_duck(progress, target, velocity, amount);
    target = result.target;
    velocity = result.velocity;
    amount = result.amount;
}
void AttachTraversal(ASContext* context) {
    #define ATTACH_AIR(decl, fn) context->RegisterGlobalFunction(decl, asFUNCTION(fn), asCALL_CDECL)
    ATTACH_AIR("void LichShape(bool, float, float, float, float, vec3 &out, vec3 &out, float &out)", CharacterShape);
    ATTACH_AIR("void LichAirImpact(SphereCollision &inout, const vec3 &in, float, vec3 &inout, float &inout, bool &out, bool &out)", AirImpact);
    ATTACH_AIR("bool LichAirSupport(SphereCollision &inout, const vec3 &in, float, float, float, bool &inout, vec3 &inout, vec3 &out)", AirSupport);
    ATTACH_AIR("float LichAirFlail(const vec3 &in)", lich_air_flail);
    ATTACH_AIR("void LichAirPose(const vec3 &in, float, float, float, float &out, float &out)", AirPose);
    ATTACH_AIR("void LichSteer(vec3 &inout, vec3 &inout, bool &inout, const vec3 &in, const vec3 &in, bool, bool, float)", GroundSteer);
    ATTACH_AIR("float LichStride(vec3 &inout, const vec3 &in, float, float, float, float, float, float, float, float, float, bool, bool, bool)", GroundStride);
    ATTACH_AIR("void LichTakeoff(const vec3 &in, const vec3 &in, float, vec3 &out)", Takeoff);
    ATTACH_AIR("void LichJumpThrust(float &inout, float &inout, float &inout, bool, float, float)", JumpThrust);
    ATTACH_AIR("void LichJumpVelocity(const vec3 &in, const vec3 &in, float, float, vec3 &out)", JumpVelocity);
    ATTACH_AIR("void LichGroundSpace(const vec3 &in, const vec3 &in, bool, vec3 &out)", GroundSpace);
    ATTACH_AIR("void LichAcceleration(vec3 &inout, const vec3 &in, float, float)", AddAcceleration);
    ATTACH_AIR("float LichFriction(vec3 &inout, bool, float, float, float, float, int)", lich_ground_friction);
    ATTACH_AIR("float LichFlipStart(float)", lich_flip_start);
    ATTACH_AIR("void LichFlipProgress(float &inout, bool &inout, bool &inout, bool, float, float)", FlipProgress);
    ATTACH_AIR("void LichFlipTuck(float, float, bool, float &inout, float &out, float)", FlipTuck);
    ATTACH_AIR("void LichFlipAngle(float &inout, float &inout, float, float, int, float, float)", FlipAngle);
    ATTACH_AIR("void LichRollAngle(float &inout, float &out, float, float, int)", RollAngle);
    ATTACH_AIR("void LichRollMotion(vec3 &inout, const vec3 &in, float, int)", RollMotion);
    ATTACH_AIR("void LichRollDuck(float, float &inout, float &inout, float &inout)", UpdateRollDuck);
    ATTACH_AIR("bool LichBadLanding(float)", lich_flip_landing);
    #undef ATTACH_AIR
}
}  // namespace
