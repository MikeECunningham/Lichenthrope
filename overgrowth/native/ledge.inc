// AngelScript stores character state. Copy temporary arrays and sweep results
// at the call boundary. No pointer into a script array survives a callback.
#include <Scripting/angelscript/ascollisions.h>
namespace {
using LedgeCast = const CollisionPoint* (*)(ASCollisions*, int, const vec3&, const vec3&, float, vec3&,
                                            size_t&);
struct LedgeQuery {
    ASCollisions* scene;
    LedgeCast cast;
};
struct LedgeCandidate {
    vec3 direction, closest;
    bool down;
};
struct LedgeMotion {
    vec3 position, velocity;
    float leg;
};
struct LedgeShimmy {
    vec3 target[4], grip[4], arc[4];
    float weight[4];
    vec3 pos, velocity, dir, lag, origin;
    float leg, ik, height, transition;
    vec3 last[2], old[2], shift, body;
};
static_assert(sizeof(LedgeShimmy) == 308 && sizeof(LedgeCandidate) == 28 && sizeof(LedgeMotion) == 28 &&
              sizeof(CollisionPoint) == 44);
extern "C" {
bool lich_ledge_probe(LedgeQuery&, const vec3&, float, LedgeCandidate&);
bool lich_ledge_height(LedgeQuery&, const vec3&, const vec3&, float, float&);
int lich_ledge_depth(LedgeQuery&, const vec3&, const vec3&, float, float, float);
void lich_grip_lead(const vec3&, const vec3&, vec3&);
bool lich_grip_clock(float&, float, float, float);
float lich_grip_weight(float, float, float, float);
void lich_grip_sample(const vec3&, const vec3&, float, float, float, float, const vec3*, vec3&);
float lich_grip_speed(const vec3&, vec3&, int);
void lich_ledge_ik(LedgeQuery&, LedgeShimmy&);
float lich_ledge_spring(LedgeMotion&, const vec3&, float, float, bool, bool, float, int);
void lich_ledge_steer(vec3&, const vec3&, const vec3&, float, float, float, float, int, bool);
int lich_ledge_finish(float, float, float, bool, int);
float lich_ledge_inertia(const vec3&, const vec3&, int);
}
const CollisionPoint* castLedge(ASCollisions* col, int mode, const vec3& a, const vec3& b, float radius,
                                vec3& result, size_t& count) {
    switch (mode) {
    case 0:
        col->ASGetSlidingSphereCollision(a, radius);
        break;
    case 1:
        col->ASGetSweptCylinderCollision(a, b, radius, 1.0f);
        break;
    case 2:
        col->ASGetCylinderCollisionDoubleSided(a, radius, 1.0f);
        break;
    case 3:
        col->ASGetSweptSphereCollision(a, b, radius);
        break;
    }
    count = col->as_col.contacts.size();
    if (count && (mode == 1 || mode == 3))
        result = col->as_col.position;
    return col->as_col.contacts.data();
}
bool ledgeProbe(ASCollisions& col, const vec3& pos, float radius, vec3& direction, vec3& closest,
                bool& down) {
    LedgeQuery q{&col, castLedge};
    LedgeCandidate candidate{vec3(), vec3(), false};
    if (!lich_ledge_probe(q, vec3(pos), radius, candidate))
        return false;
    direction = candidate.direction;
    closest = candidate.closest;
    down = candidate.down;
    return true;
}
bool ledgeHeight(ASCollisions& col, const vec3& pos, const vec3& dir, float radius, float& height) {
    LedgeQuery q{&col, castLedge};
    float y = 0;
    const bool result = lich_ledge_height(q, vec3(pos), vec3(dir), radius, y);
    height = y;
    return result;
}
int ledgeDepth(ASCollisions& col, const vec3& pos, const vec3& dir, float radius, float height, float vy) {
    LedgeQuery q{&col, castLedge};
    return lich_ledge_depth(q, vec3(pos), vec3(dir), radius, height, vy);
}
void gripLead(const vec3& pos, const vec3& velocity, vec3& out) {
    vec3 result;
    lich_grip_lead(pos, velocity, result);
    out = result;
}
void gripSample(const vec3& a, const vec3& b, float time, float start, float end, float duration,
                const vec3& axis, bool arc, vec3& out) {
    vec3 result;
    lich_grip_sample(a, b, time, start, end, duration, arc ? &axis : nullptr, result);
    out = result;
}
float gripSpeed(const vec3& velocity, vec3& lag, int frames) {
    vec3 result = lag;
    float speed = lich_grip_speed(velocity, result, frames);
    lag = result;
    return speed;
}
void ledgeIK(ASCollisions& col, const CScriptArray& samples, const CScriptArray& weights, const vec3& pos,
             const vec3& velocity, const vec3& dir, const vec3& lag, const vec3& origin, float leg,
             float ik, float height, float transition, vec3& last0, vec3& last1, vec3& old0, vec3& old1,
             vec3& shift, vec3& body, vec3& lh, vec3& rh, vec3& lf, vec3& rf) {
    if (samples.GetSize() != 12 || weights.GetSize() != 4)
        return;
    LedgeQuery q{&col, castLedge};
    LedgeShimmy s{{vec3(), vec3(), vec3(), vec3()}, {vec3(), vec3(), vec3(), vec3()},
                  {vec3(), vec3(), vec3(), vec3()}, {}, pos, velocity, dir,
                  lag,          origin, leg,   ik, height, transition, {last0, last1},
                  {old0, old1}, shift,  vec3()};
    for (unsigned i = 0; i < 4; ++i) {
        s.target[i] = *static_cast<const vec3*>(samples.At(i));
        s.grip[i] = *static_cast<const vec3*>(samples.At(4 + i));
        s.arc[i] = *static_cast<const vec3*>(samples.At(8 + i));
        s.weight[i] = *static_cast<const float*>(weights.At(i));
    }
    lich_ledge_ik(q, s);
    last0 = s.last[0];
    last1 = s.last[1];
    old0 = s.old[0];
    old1 = s.old[1];
    shift = s.shift;
    body = s.body;
    lh = s.grip[0];
    rh = s.grip[1];
    lf = s.grip[2];
    rf = s.grip[3];
}
float ledgeSpring(vec3& pos, vec3& velocity, float& leg, const vec3& dir, float edge, float under,
                  bool pull, bool playing, float dt, int frames) {
    LedgeMotion m{pos, velocity, leg};
    float y = lich_ledge_spring(m, dir, edge, under, pull, playing, dt, frames);
    pos = m.position;
    velocity = m.velocity;
    leg = m.leg;
    return y;
}
void ledgeSteer(vec3& velocity, const vec3& input, const vec3& dir, float step, float dt, float speed,
                float damp, int frames, bool playing) {
    vec3 result = velocity;
    lich_ledge_steer(result, input, dir, step, dt, speed, damp, frames, playing);
    velocity = result;
}
void AttachLedge(ASContext* ctx) {
#define LEDGE(decl, fn) ctx->RegisterGlobalFunction(decl, asFUNCTION(fn), asCALL_CDECL)
    LEDGE("bool LichLedgeProbe(ASCollisions &inout,const vec3 &in,float,vec3 &out,vec3 &inout,bool &out)",
          ledgeProbe);
    LEDGE("bool LichLedgeHeight(ASCollisions &inout,const vec3 &in,const vec3 &in,float,float &out)",
          ledgeHeight);
    LEDGE("int LichLedgeDepth(ASCollisions &inout,const vec3 &in,const vec3 &in,float,float,float)",
          ledgeDepth);
    LEDGE("void LichGripLead(const vec3 &in,const vec3 &in,vec3 &out)", gripLead);
    LEDGE("bool LichGripClock(float &inout,float,float,float)", lich_grip_clock);
    LEDGE("float LichGripWeight(float,float,float,float)", lich_grip_weight);
    LEDGE("void LichGripSample(const vec3 &in,const vec3 &in,float,float,float,float,const vec3 "
          "&in,bool,vec3 &out)",
          gripSample);
    LEDGE("float LichGripSpeed(const vec3 &in,vec3 &inout,int)", gripSpeed);
    LEDGE("void LichLedgeIK(ASCollisions &inout,const array<vec3> &in,const array<float> &in,"
          "const vec3 &in,const vec3 &in,const vec3 &in,const vec3 &in,const vec3 "
          "&in,float,float,float,float,"
          "vec3 &inout,vec3 &inout,vec3 &inout,vec3 &inout,vec3 &inout,vec3 &out,vec3 &out,vec3 &out,vec3 "
          "&out,vec3 &out)",
          ledgeIK);
    LEDGE("float LichLedgeSpring(vec3 &inout,vec3 &inout,float &inout,const vec3 "
          "&in,float,float,bool,bool,float,int)",
          ledgeSpring);
    LEDGE("void LichLedgeSteer(vec3 &inout,const vec3 &in,const vec3 &in,float,float,float,float,int,bool)",
          ledgeSteer);
    LEDGE("int LichLedgeFinish(float,float,float,bool,int)", lich_ledge_finish);
    LEDGE("float LichLedgeInertia(const vec3 &in,const vec3 &in,int)", lich_ledge_inertia);
#undef LEDGE
}
} // namespace
