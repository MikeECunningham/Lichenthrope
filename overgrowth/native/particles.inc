// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct LichParticleSample {
    vec3 pos;
    float size;
    vec4 color;
    float rotation;
};
struct LichParticleState {
    LichParticleSample current, previous;
    vec3 velocity;
    float age, spin, initial_size, initial_opacity;
    bool collided;
};
struct LichEmitter {
    float size[2], speed[2];
    vec4 low, high;
    float ramp;
    bool no_rotation;
};
struct LichDynamics {
    float inertia, gravity, wind, size_decay, opacity_decay, ramp, expansion, dispersion;
    bool expand, disperse, collision, characters, destroy;
};
struct LichParticleHit {
    vec3 point, normal;
    int character;
    unsigned char kind;
    bool first;
};
struct LichParticleView {
    vec3 pos, facing, up, light;
};
struct LichParticleStyle {
    float speed;
    bool velocity_axis, stretch, squash;
};
static_assert(sizeof(LichParticleSample) == 36 && sizeof(LichParticleState) == 104 &&
                  sizeof(LichEmitter) == 56 && sizeof(LichDynamics) == 40 &&
                  sizeof(LichParticleHit) == 32 && sizeof(LichParticleView) == 48 &&
                  sizeof(LichParticleStyle) == 8 && sizeof(mat4) == 64 && sizeof(quaternion) == 16,
              "Review particle ABI");
struct LichParticleDraw {
    int32_t asset;
    uint32_t id;
    float distance;
    Particle* ptr;
    Particle* operator->() const { return ptr; }
};
extern "C" {
void lich_particle_sort(LichParticleDraw*, size_t);
void lich_particle_emit(LichParticleState&, const LichEmitter&, const vec3&, const vec3&, const vec3&,
                        float (*)(float, float), int (*)());
void lich_particle_tint(vec4&, const vec3&);
void lich_particle_step(LichParticleState&, const LichDynamics&, const vec3&, float, float, bool,
                        LichParticleHit&, void*, void (*)(const vec3&, float, vec3&),
                        int (*)(void*, bool, const vec3&, const vec3&, vec3&, vec3&));
float lich_particle_interpolate(const LichParticleSample&, const LichParticleSample&, float, const vec3&,
                                LichParticleSample&);
bool lich_particle_expired(float, float);
float lich_particle_gain(const vec3&, float);
void lich_particle_normal(const vec3&, quaternion&);
void lich_particle_decal(const vec3&, const vec3&, const vec3&, float, float, vec3&, vec3&, quaternion&);
void lich_particle_spin(const quaternion&, float, quaternion&);
void lich_particle_instance(const LichParticleSample&, const vec3&, const LichParticleView&,
                            const LichParticleStyle&, mat4&);
bool lich_particle_quad(const LichParticleSample&, const vec3&, const LichParticleView&,
                        const LichParticleStyle&, bool, float*);
bool lich_particle_ribbon(const vec3&, const vec3&, float, const LichParticleView&, bool, float*);
}
LichParticleSample ParticleNow(const Particle& p) {
    return {p.position, p.size, p.color, p.rotation};
}
LichParticleSample ParticleDisplay(const Particle& p) {
    return {p.interp_position, p.interp_size, p.interp_color, p.interp_rotation};
}
LichParticleStyle ParticleStyle(const ParticleType& type) {
    return {type.speed_mult, type.velocity_axis, type.speed_stretch, type.min_squash};
}
LichParticleView ParticleView(Camera* cam, SceneGraph* scene) {
    return {cam->GetPos(), cam->GetFacing(), cam->GetUpVector(), scene->primary_light.pos};
}
void SetParticle(Particle& p, const LichParticleState& s) {
    p.position = s.current.pos;
    p.color = s.current.color;
    p.size = s.current.size;
    p.rotation = s.current.rotation;
    p.old_position = s.previous.pos;
    p.old_color = s.previous.color;
    p.old_size = s.previous.size;
    p.old_rotation = s.previous.rotation;
    p.velocity = s.velocity;
    p.alive_time = s.age;
    p.rotate_speed = s.spin;
    p.initial_size = s.initial_size;
    p.initial_opacity = s.initial_opacity;
    p.collided = s.collided;
}
void ParticleWind(const vec3& p, float time, vec3& out) {
    out = Physics::Instance()->GetWind(p, time, 1.f);
}
int ParticleRay(void* graph, bool characters, const vec3& start, const vec3& end, vec3& point,
                vec3& normal) {
    SceneGraph* scene = static_cast<SceneGraph*>(graph);
    if (characters)
        return scene->CheckRayCollisionCharacters(start, end, &point, &normal, nullptr);
    return scene->bullet_world_->CheckRayCollision(start, end, &point, &normal) ? 0 : -1;
}
} // namespace
