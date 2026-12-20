// Source/Objects/itemobject.cpp differential fixture. Keep the stock C++
// quaternion implementation linked so it cannot share the Rust path.
#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include "../native/item_motion.inc"

struct Body {
    bool active;
    mat4 rotation;
    vec3 position, velocity, spin;
    float mass, margin;
    mat4 GetTransform() const {
        mat4 result(rotation);
        result.SetTranslationPart(position);
        return result;
    }
    bool IsActive() const { return active; }
    vec3 GetLinearVelocity() const { return velocity; }
    vec3 GetAngularVelocity() const { return spin; }
    float GetMass() const { return mass; }
    mat4 GetRotation() const { return rotation; }
    void SetRotation(const mat4& m) { rotation = m; }
    void SetAngularVelocity(const vec3& a) { spin = a; }
    void SetLinearVelocity(const vec3& v) { velocity = v; }
    void SetMargin(float m) { margin = m; }
};
struct ActiveCameras {
    vec3 position, velocity;
    static ActiveCameras* Get() {
        static ActiveCameras camera;
        return &camera;
    }
    vec3 GetPos() const { return position; }
    vec3 GetVelocity() const { return velocity; }
};
struct Engine {
    vec3 pos, vel;
    static Engine* Instance() {
        static Engine e;
        return &e;
    }
    Engine* GetSound() { return this; }
    void SetPosition(int, vec3 v) { pos = v; }
    void SetOcclusionPosition(int, vec3) {}
    void SetVelocity(int, vec3 v) { vel = v; }
    void SetPitch(int, float) {}
    void SetVolume(int, float) {}
};
struct Asset {
    vec3 start, end;
    vec3 GetLineStart(int) const { return start; }
    vec3 GetLineEnd(int) const { return end; }
};
struct Model {
    vec3 min_coords, max_coords;
};
struct Flare {
    vec3 position;
    float size_mult, visible_mult;
};
enum Thrown { kSafe, kThrown, kThrownStraight, kBounced };
static std::mt19937 rng;
static int embedded;
static int StuckInWhom() {
    return embedded;
}
float RangedRandomFloat(float lo, float hi) {
    return (rng() % 100001) * 0.00001f * (hi - lo) + lo;
}
static float max_error;
static int count, sample;
static bool exact;
static void compare(float a, float b, const char* label) {
    ++count;
    if (std::memcmp(&a, &b, 4) == 0)
        return;
    float error = std::abs(a - b);
    if (exact || !(error <= 0.0001f)) {
        fprintf(stderr, "Item %d %s mismatch %.9g vs %.9g\n", sample, label, a, b);
        exit(1);
    }
    max_error = std::max(max_error, error);
}
template <class T> static void compare(const T& a, const T& b, const char* label) {
    for (size_t i = 0; i < sizeof(a.entries) / sizeof(float); ++i)
        compare(a.entries[i], b.entries[i], label);
}
int main(int argc, char** argv) {
    exact = argc > 1 && !strcmp(argv[1], "native");
    auto f = []() { return RangedRandomFloat(-1., 1.); };
    auto v = [&]() { return vec3(f(), f(), f()); };
    for (sample = 0; sample < 4096; ++sample) {
        rng.seed(13000 + sample);
        Body body{sample % 7 != 0,
                  Mat4FromQuaternion(normalize(quaternion(f(), f(), f(), f()))),
                  v() * 5.f,
                  v() * 10.f,
                  v() * 30.f,
                  1.1f + f(),
                  0.f};
        Body rust = body;
        auto* bullet_object_ = &body;
        auto* camera = ActiveCameras::Get();
        camera->position = v() * 3.f;
        camera->velocity = v() * 10.f;
        Asset item{v(), v()};
        auto* item_ref_ = &item;
        embedded = sample % 3 == 0 ? 0 : -1;
        auto thrown_ = Thrown(sample % 4);
        Model model{v() - vec3(1.f), v() + vec3(1.f)};
        const auto display_phys_offset_ = v();
        float impact_sound_delay_ = f(), whoosh_sound_delay_ = f(), active_time_ = f();
        float whoosh_pitch_ = f(), whoosh_volume_ = f(), char_impact_delay_ = 0.;
        int whoosh_sound_handle_ = 1;
        float impact = impact_sound_delay_, wind = whoosh_sound_delay_, age = active_time_;
        float pitch = whoosh_pitch_, volume = whoosh_volume_, delay = 0.;
        const float timestep = 1.f / 120.f;
        auto random_state = rng;
        {
#include "original.inc"
        }
        auto after = rng;
        rng = random_state;
        vec3 limited;
        if (lich_item_tick(timestep, rust.active, embedded != -1,
                           thrown_ == kThrown || thrown_ == kThrownStraight, rust.velocity, rust.spin,
                           impact, wind, age, rust.margin, limited))
            rust.spin = limited;
        if (rust.active && thrown_ == kThrownStraight) {
            mat4 aligned;
            if (lich_item_align(rust.rotation, rust.velocity, item.start, item.end, aligned)) {
                rust.rotation = aligned;
                rust.spin = vec3(0.f);
            }
        }
        compare(age, active_time_, "age");
        compare(impact, impact_sound_delay_, "impact");
        compare(wind, whoosh_sound_delay_, "wind");
        compare(body.margin, rust.margin, "margin");
        compare(body.rotation, rust.rotation, "alignment");
        compare(body.spin, rust.spin, "spin");
        vec3 p, vv;
        lich_item_wind(model.min_coords, model.max_coords, display_phys_offset_, rust.rotation,
                       rust.GetTransform(), rust.velocity, rust.spin, camera->velocity, rust.mass,
                       rust.active, pitch, volume, p, vv);
        compare(Engine::Instance()->pos, p, "position");
        compare(Engine::Instance()->vel, vv, "velocity");
        compare(whoosh_pitch_, pitch, "pitch");
        compare(whoosh_volume_, volume, "volume");
        lich_item_rebound(rust.velocity, RangedRandomFloat, vv, delay);
        compare(body.velocity, vv, "rebound");
        compare(char_impact_delay_, delay, "delay");
        if (after != rng)
            return 3;
        Flare flare;
        auto* flare_ = &flare;
        float flash_progress_ = RangedRandomFloat(0., 1.);
#include "glint.inc"
        float brightness = lich_item_glint(model.min_coords, model.max_coords, display_phys_offset_,
                                           body.GetTransform(), camera->position, flash_progress_, p);
        compare(flare.position, p, "glint");
        compare(flare.visible_mult, brightness, "brightness");
        auto transform = body.GetTransform();
        auto phys_offset_ = v();
        auto model_matrix = transform;
        model_matrix.AddTranslation(transform.GetRotatedvec3(display_phys_offset_) * -1.0f);
        compare(model_matrix, ItemOffset(transform, display_phys_offset_, false), "display offset");
        auto body_matrix = model_matrix;
        body_matrix.SetTranslationPart(model_matrix.GetTranslationPart() +
                                       model_matrix.GetRotatedvec3(phys_offset_));
        compare(body_matrix, ItemOffset(model_matrix, phys_offset_, true), "editor offset");
        lich_item_space(transform, display_phys_offset_, item.start, true, p);
        compare(invert(transform) * item.start + display_phys_offset_, p, "local point");
        lich_item_space(transform, display_phys_offset_, item.end, false, p);
        compare(transform * (item.end - display_phys_offset_), p, "world point");

        uint32_t stamp = 0;
        quaternion q;
        float time = 10.51f + RangedRandomFloat(-0.5f, 0.5f);
        if (!lich_item_snapshot(time, model_matrix, true, 10000, camera->position, stamp, p, vv, q))
            return 5;
        uint32_t ms = static_cast<uint32_t>(time * 1000.0);
        if (ms != stamp)
            return 6;
        compare(model_matrix.GetTranslationPart(), p, "network position");
        compare(normalize(QuaternionFromMat4(model_matrix.GetRotationPart())), q, "network rotation");
        vec3 estimated;
        const double seconds = (ms - 10000) / 1000.0;
        if (seconds < 1.0) {
            estimated =
                (model_matrix.GetTranslationPart() - camera->position) / static_cast<float>(seconds);
            if (length_squared(estimated) > 120.f * 120.f)
                estimated = vec3(0.f);
        }
        compare(estimated, vv, "network velocity");

        auto normal_to_surface = normalize(v());
        auto world = v();
        auto center_of_body = v();
        auto toward_vertex = normalize(world - center_of_body);
        auto sharpness = f();
        const bool embed = sharpness > 0.3f && dot(toward_vertex, normalize(body.velocity)) > 0.7f &&
                           dot(toward_vertex, normal_to_surface) < -0.5f;
        if (embed != lich_item_embed(sharpness, world, center_of_body, body.velocity, normal_to_surface))
            return 7;
        const bool metal = sample % 5 != 0;
        const bool straight = sample % 6 == 0;
        int expected = 0;
        if (sharpness > 0.3f && metal)
            expected =
                straight || fabs(dot(normalize(item.end - item.start), normal_to_surface)) > 0.4f ? 2 : 1;
        mat4 attachment;
        if (lich_item_hit(sharpness, metal, straight, item.start, item.end, world, normal_to_surface,
                          phys_offset_, body_matrix, transform, p, vv, attachment) != expected)
            return 8;
        auto event_position = v() * (sample % 2 == 0 ? 1000.f : 10.f);
        uint32_t play_delay = 0;
        const float filter =
            lich_item_spatial(event_position, normal_to_surface, camera->position, play_delay, p);
        const float dist = distance(event_position, camera->position);
        if (play_delay != 1000 * (unsigned int)(dist / 340.29f))
            return 9;
        compare(min(1.f, max(0.f, dist * 0.1f - 0.4f)), filter, "filter");
        compare(event_position + normal_to_surface * 0.3f, p, "occlusion");
        auto start = item.start, end = item.end, point = v();
#include "hit.inc"
        mat4 attached;
        vec3 direction, decal;
        if (lich_item_hit(1.f, true, true, start, end, point, v(), phys_offset_, transform, transform,
                          direction, decal, attached) != 2)
            return 4;
        compare(stick_transform, attached, "attach");
        compare(transform * invert(transform) * point, decal, "decal");
        compare(normalize(end - start), direction, "direction");
        vec3 center = v(), normal = v();
        lich_item_anchor(point, start, center, normal, body.mass, p);
        compare(point - (start - center) - normal * 0.15f * pow(body.mass, 0.5f), p, "anchor");
    }
    printf("%s math passed %d comparisons, max absolute error %.9g\n", argv[1], count, max_error);
}
