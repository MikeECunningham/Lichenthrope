// Differential fixture for Source/Graphics/particles.cpp. The included
// snippets come from the unmodified native unit at test time.
#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
using GLfloat = float;
struct ParticleType {
    float size_range[2], rotation_range[2];
    vec4 color_range[2];
    float opacity_ramp_time, gravity, inertia, wind, size_decay_rate, opacity_decay_rate, qe_speed, qd_mult;
    bool no_rotation, quadratic_expansion, quadratic_dispersion, collision, character_collide,
        collision_destroy;
    bool velocity_axis, speed_stretch, min_squash;
    float speed_mult, collision_decal_size_mult;
};
struct Physics {
    vec3 gravity = vec3(0, -9.81f, 0);
    static Physics* Instance() {
        static Physics instance;
        return &instance;
    }
    vec3 GetWind(vec3 p, float t, float rate);
};
#include "wind.inc"
struct Camera {
    vec3 GetPos() const { return vec3(0., 1., 5.); }
    vec3 GetUpVector() const { return vec3(0., 1., 0.); }
    vec3 GetFacing() const { return vec3(0., 0., -1.); }
};
struct SceneGraph {
    struct {
        vec3 pos = vec3(1., 1., 1.);
    } primary_light;
    SceneGraph* bullet_world_ = this;
    int flags;
    void* CheckRayCollision(const vec3& a, const vec3& b, vec3* p, vec3* n) {
        if (!(flags & 1))
            return nullptr;
        *p = (a + b) * 0.5f;
        *n = vec3(1., 0., 0.);
        return this;
    }
    int CheckRayCollisionCharacters(const vec3& a, const vec3& b, vec3* p, vec3* n, void*) {
        if (!(flags & 2))
            return -1;
        *p = (a + b) * 0.5f;
        *n = vec3(0., 1., 0.);
        return 41;
    }
};
struct Particle {
    vec3 position, old_position, interp_position, velocity;
    vec4 color, old_color, interp_color;
    float rotation, old_rotation, interp_rotation, size, old_size, interp_size;
    float initial_size, initial_opacity, alive_time, rotate_speed;
    bool collided;
    ParticleType* particle_type;
    struct {
        bool enabled;
        bool valid() const { return enabled; }
        void Update(float) {}
        // Playing video follows stock motion. End-of-stream is a separate
        // ECS retirement test because stock can revive the expired sprite.
        bool Done() const { return false; }
    } ae_reader;
    enum { kHitNone, kHitSurface, kHitCharacter };
    int hit_kind, hit_char;
    bool hit_first;
    vec3 hit_point, hit_normal;
    void update(SceneGraph* scenegraph, float timestep, float curr_game_time) {
        hit_kind = kHitNone;
#include "stock_step.inc"
    }
    enum { COLOR, DEPTH };
    void quad(Camera* cam, SceneGraph* scenegraph, int draw_type, float* dst) {
#include "stock_quad.inc"
        std::memcpy(dst, data, sizeof(data));
    }
    void ribbon(Camera* cam, SceneGraph* scenegraph, int draw_type, Particle* iter, float* dst) {
#include "stock_ribbon.inc"
        std::memcpy(dst, data, sizeof(data));
    }
};
#include "../native/particles.inc"

static int sample, count;
static bool exact;
static float max_error;
static void compare(float a, float b, const char* label) {
    ++count;
    if (!memcmp(&a, &b, sizeof(float)) || (std::isnan(a) && std::isnan(b)))
        return;
    float error = std::abs(a - b);
    if (exact || !(error < 1.e-4f)) {
        fprintf(stderr, "sample %d %s differs %.9g vs %.9g\n", sample, label, a, b);
        exit(1);
    }
    max_error = std::max(max_error, error);
}
template <class T> static void compare(const T& a, const T& b, const char* label) {
    for (size_t i = 0; i < sizeof(a.entries) / sizeof(float); ++i)
        compare(a.entries[i], b.entries[i], label);
}
static void frame(const LichParticleSample& a, const LichParticleSample& b) {
    compare(a.pos, b.pos, "position");
    compare(a.color, b.color, "color");
    compare(a.rotation, b.rotation, "rotation");
    compare(a.size, b.size, "size");
}
struct Object {
    vec3 center, scale;
    quaternion rotation;
    void SetTranslation(const vec3& c) { center = c; }
    void SetScale(const vec3& s) { scale = s; }
    void SetRotation(const quaternion& q) { rotation = q; }
};

int main(int argc, char** argv) {
    exact = argc > 1 && !strcmp(argv[1], "native");
    Camera camera;
    Camera* cam = &camera;
    SceneGraph scene;
    // ABI and ownership check for the independent draw list. Reordering it
    // cannot change the simulation order or its particle references.
    Particle records[4];
    LichParticleDraw descriptors[4]{{9, 0, 2.f, &records[0]},
                                    {5, 1, 4.f, &records[1]},
                                    {5, 2, 4.f, &records[2]},
                                    {5, 3, 10.f, &records[3]}};
    lich_particle_sort(descriptors, 4);
    int order[4] = {3, 1, 2, 0};
    for (int i = 0; i < 4; i++) {
        if (descriptors[i].ptr != &records[order[i]] || descriptors[i].id != unsigned(order[i]))
            return 7;
    }
    for (sample = 0; sample < 2048; sample++) {
        auto f = []() { return RangedRandomFloat(-1., 1.); };
        auto vector = [&]() { return vec3(f(), f(), f()); };
        srand(sample + 43);
        ParticleType type;
        auto* particle_type = &type;
        auto* particle_type_ref = &type;
        type.size_range[0] = 0.5f;
        type.size_range[1] = 2.f;
        type.rotation_range[0] = -240;
        type.rotation_range[1] = 240;
        type.color_range[0] = vec4(.15f, .2f, .3f, .7f);
        type.color_range[1] = vec4(1.f);
        type.opacity_ramp_time = sample & 1 ? 0.1f : 0.f;
        type.no_rotation = sample % 5 == 0;
        type.gravity = f();
        type.inertia = 0.9f + f() * 0.1f;
        type.wind = f();
        type.opacity_decay_rate = f();
        type.size_decay_rate = f();
        type.qe_speed = 1.1f + f();
        type.qd_mult = 1.f + f();
        type.quadratic_expansion = sample & 2;
        type.quadratic_dispersion = sample & 4;
        type.collision = sample % 3;
        type.character_collide = sample & 8;
        type.collision_destroy = sample & 16;
        type.velocity_axis = sample & 32;
        type.speed_stretch = sample & 64;
        type.min_squash = sample & 128;
        type.speed_mult = 1.2f + f();
        type.collision_decal_size_mult = 1.5f + f();
        vec3 pos = vector(), vel = vector() * 10.f, tint = vector();
        Particle p;
        auto* particle = &p;
        p.ae_reader.enabled = sample % 13 == 0;
        srand(sample + 124);
#include "stock_spawn.inc"
        auto next = rand();
        srand(sample + 124);
        const auto& a = type;
        LichEmitter emitter{{a.size_range[0], a.size_range[1]},
                            {a.rotation_range[0], a.rotation_range[1]},
                            a.color_range[0],
                            a.color_range[1],
                            a.opacity_ramp_time,
                            a.no_rotation};
        auto state = LichParticleState();
        lich_particle_emit(state, emitter, pos, vel, tint, RangedRandomFloat, []() { return rand(); });
        if (next != rand())
            return 2;
        frame(ParticleNow(p), state.current);
        const LichDynamics dynamics{a.inertia,
                                    a.gravity,
                                    a.wind,
                                    a.size_decay_rate,
                                    a.opacity_decay_rate,
                                    a.opacity_ramp_time,
                                    a.qe_speed,
                                    a.qd_mult,
                                    a.quadratic_expansion,
                                    a.quadratic_dispersion,
                                    a.collision,
                                    a.character_collide,
                                    a.collision_destroy};
        const float dt = 1.f / 120.f;
        for (int tick = 0; tick < 4; tick++) {
            scene.flags = (sample + tick) % 4;
            p.update(&scene, dt, dt * tick);
            auto hit = LichParticleHit();
            lich_particle_step(state, dynamics, Physics::Instance()->gravity, dt, dt * tick,
                               p.ae_reader.Done(), hit, &scene, ParticleWind, ParticleRay);
            frame(ParticleNow(p), state.current);
            frame({p.old_position, p.old_size, p.old_color, p.old_rotation}, state.previous);
            compare(p.velocity, state.velocity, "velocity");
            compare(p.alive_time, state.age, "age");
            if (hit.kind != p.hit_kind || p.collided != state.collided)
                return 3;
            if (hit.kind) {
                compare(hit.point, p.hit_point, "contact");
                compare(hit.normal, p.hit_normal, "normal");
                if (hit.first != p.hit_first || (hit.kind == 2 && hit.character != p.hit_char))
                    return 4;
            }
            float interp = RangedRandomFloat(0., 1.);
#include "stock_interp.inc"
            auto display = LichParticleSample();
            auto dist =
                lich_particle_interpolate(state.previous, state.current, interp, cam->GetPos(), display);
            frame(ParticleDisplay(p), display);
            compare(dist, distance_squared(p.interp_position, cam->GetPos()), "distance");
        }
        const auto view = ParticleView(cam, &scene);
        const auto style = ParticleStyle(a);
        {
#include "stock_instance.inc"
            mat4 actual;
            lich_particle_instance(ParticleDisplay(p), p.velocity, view, style, actual);
            compare(transform, actual, "instance");
        }
        Particle other;
        other.interp_position = vector();
        for (int draw = 0; draw < 2; draw++) {
            float expected[44]{}, converted[44]{};
            p.quad(cam, &scene, draw, expected);
            lich_particle_quad(ParticleDisplay(p), p.velocity, view, style, draw == Particle::COLOR,
                               converted);
            for (int i = 0; i < 44; i++)
                compare(expected[i], converted[i], "quad");
            p.ribbon(cam, &scene, draw, &other, expected);
            lich_particle_ribbon(p.interp_position, other.interp_position, p.interp_size, view,
                                 draw == Particle::COLOR, converted);
            for (int i = 0; i < 44; i++)
                compare(expected[i], converted[i], "ribbon");
        }
        vec3 normal = normalize(vector()), velocity = p.velocity, position = p.position;
        vec3 last_connected_pos = sample % 5 == 0 ? position : other.interp_position;
        float size = p.size;
        Object decal;
        auto* obj = &decal;
#include "stock_normal.inc"
        quaternion q;
        lich_particle_normal(normal, q);
        compare(rot, q, "surface normal");
#include "stock_decal.inc"
        vec3 center, scale;
        lich_particle_decal(position, last_connected_pos, normal, size, a.collision_decal_size_mult, center,
                            scale, q);
        compare(decal.center, center, "center");
        compare(decal.scale, scale, "scale");
        compare(decal.rotation, q, "orientation");
        float angle = RangedRandomFloat(0.f, PI_f * 2.f);
        lich_particle_spin(rot, angle, q);
        compare(rot * quaternion(vec4(0.f, 1.f, 0.f, angle)), q, "single decal spin");
        compare(min(1.f, length_squared(velocity) * 0.2f * size), lich_particle_gain(velocity, size),
                "sound gain");
        auto tinted = p.color;
        lich_particle_tint(tinted, tint);
        for (int i = 0; i < 3; i++)
            p.color[i] *= tint[i];
        compare(p.color, tinted, "tint");
    }
    printf("%s math passed %d comparisons, max absolute error %.9g\n", argv[1], count, max_error);
}
