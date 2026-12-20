// Exercise both complete temporal passes using an in-memory render command recorder.
// Only the raw GPU/SDK operations and host environment are replaced.
#include <Math/enginemath.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <glm/glm.hpp>
#include <glm/gtc/type_ptr.hpp>
#include <cassert>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <algorithm>
#include <string>
#include <map>
#include <vector>

std::chrono::steady_clock::time_point render_time;
using GLuint = unsigned;
using GLfloat = float;
using GLsizei = int;
using GLintptr = intptr_t;
enum { GL_RGBA16F, GL_RGBA, GL_RG16F, GL_RG, GL_TRIANGLES, GL_UNSIGNED_INT, GL_R16F, GL_RED };

struct FakeDriver {
    bool vulkan, dlss, fsr, rr, success;
    unsigned next_tex = 30;
    std::vector<std::string> calls;
    std::vector<float> values;
    void event(const std::string& name) { calls.push_back(name); }
    template <class... T> void record(T... data) { (values.push_back(float(data)), ...); }
    void matrix(const float* entries) { values.insert(values.end(), entries, entries + 16); }
};
FakeDriver* gpu;
#define PROFILER_GPU_ZONE(ctx, name) gpu->event(name)

struct Setting {
    float value = 0;
    template <class T> T toNumber() const { return T(value); }
};
std::map<std::string, Setting> config;
bool UseVulkan() {
    return gpu->vulkan;
}
namespace vkgl {
void NextTextureWritable() {
    gpu->event("Writable");
}
} // namespace vkgl
namespace Raytrace {
bool Wanted() {
    return true;
}
} // namespace Raytrace
namespace VkNgx {
#include "ngx.inc"
bool DlssAvailable() {
    return gpu->dlss;
}
bool RrAvailable() {
    return gpu->rr;
}
bool EvaluateDlss(const DlssFrame& f) {
    gpu->record(f.color, f.depth, f.motion, f.output, f.render_width, f.render_height, f.output_width,
                f.output_height, f.jitter_x, f.jitter_y, f.motion_scale_x, f.motion_scale_y, f.reset,
                f.quality, f.preset, f.ray_reconstruction, f.diffuse_albedo, f.specular_albedo,
                f.normal_roughness, f.frame_ms, f.rr_preset);
    gpu->matrix(f.world_to_view);
    gpu->matrix(f.view_to_clip);
    return gpu->dlss && gpu->success;
}
} // namespace VkNgx
namespace VkFfx {
#include "ffx.inc"
bool Available() {
    return gpu->fsr;
}
bool EvaluateFsr(const FsrFrame& f) {
    gpu->record(f.color, f.depth, f.motion, f.output, f.reactive, f.render_width, f.render_height,
                f.output_width, f.output_height, f.jitter_x, f.jitter_y, f.motion_scale_x, f.motion_scale_y,
                f.reset, f.sharpness, f.frame_ms, f.camera_near, f.fov_vertical);
    return gpu->fsr && gpu->success;
}
} // namespace VkFfx

struct Camera {
    mat4 view, proj;
    float near_plane;
    void SetJitter(float x, float y) { gpu->record(x, y); }
    mat4 GetViewMatrix() const { return view; }
    mat4 GetUnjitteredProjMatrix() const { return proj; }
    float GetNearPlane() const { return near_plane; }
};
struct TextureRef {
    GLuint id = 0;
    bool valid() const { return id != 0; }
    void clear() { id = 0; }
};
struct Textures {
    static Textures* Instance() {
        static Textures t;
        return &t;
    }
    TextureRef makeRectangularTexture(int w, int h, int internal, int format) {
        gpu->record(w, h, internal, format);
        return {gpu->next_tex++};
    }
    void SetTextureName(TextureRef t, const char* name) {
        gpu->event(name);
        gpu->record(t.id);
    }
    void SetSceneLodBias(float bias) { gpu->record(bias); }
    void bindTexture(TextureRef t, int slot) { gpu->record(t.id, slot); }
    GLuint returnTexture(TextureRef t) { return t.id; }
};
struct Shaders {
    static Shaders* Instance() {
        static Shaders s;
        return &s;
    }
    void setProgram(int) {}
    int returnProgram(const char* name) {
        gpu->event(name);
        return 1;
    }
    void SetUniformInt(const char* name, int value) {
        gpu->event(name);
        gpu->record(value);
    }
    void SetUniformFloat(const char* name, float value) {
        gpu->event(name);
        gpu->record(value);
    }
    void SetUniformMat4(const char* name, const mat4& m) {
        gpu->event(name);
        gpu->matrix(m.entries);
    }
    void SetUniformVec2(const char* name, const vec2& v) {
        gpu->event(name);
        gpu->record(v[0], v[1]);
    }
};
struct VBOContainer {
    GLuint id() const { return 1; }
    bool valid() const { return true; }
};
struct PixelRect {
    int w, h;
    PixelRect(int, int, int w, int h) : w(w), h(h) {}
};
struct RenderTarget {
    GLuint id;
    RenderTarget Color(TextureRef t) { return {t.id}; }
};
struct GLState {
    bool blend, cull_face, depth_test, depth_write;
};
struct VertexLayout {
    int Count() { return 0; }
    void Add(const char*, int, int) {}
};
struct Graphics {
    static Graphics* Instance() {
        static Graphics g;
        return &g;
    }
    struct {
        int mode;
        int temporal_aa() const { return mode; }
    } config_;
    Graphics& features() { return *this; }
    bool hdr, upscale, rr_guides;
    int render_dims[2];
    TextureRef screen_color_tex{1}, screen_depth_tex{2}, screen_mv_tex{3}, screen_rr_albedo_tex{4},
        screen_rr_specular_tex{5}, screen_rr_normal_tex{6}, post_tex{7};
    bool HDR_enable() const { return hdr; }
    bool Upscaling() const { return upscale; }
    TextureRef PostColor() const { return post_tex; }
    void BeginVertexLayout(VertexLayout, int, GLuint, const GLuint*, const GLintptr*, const GLsizei*,
                           GLuint) {}
    void EndVertexLayout() {}
    void DrawElements(int, int, int, int) { gpu->event("Draw"); }
    void PushRenderTarget() {}
    void PopRenderTarget() {}
    void PushViewport() {}
    void PopViewport() {}
    void ResetVertexAttribArrays() {}
    void setViewport(int, int, int w, int h) { gpu->record(w, h); }
    void setGLState(GLState) {}
    void BindRenderTarget(TextureRef t) { gpu->record(t.id); }
    void BlitRenderTarget(RenderTarget a, int, PixelRect src, RenderTarget b, int, PixelRect dst,
                          bool = false, bool scale = false) {
        gpu->record(a.id, b.id, src.w, src.h, dst.w, dst.h, scale);
    }
};

#include "original.inc"
#include "rust.inc"

#define RUN(pass)                                                                                          \
    do {                                                                                                   \
        gpu->record(pass::Enabled(), pass::RenderScale(), pass::RayReconstructionWanted());                \
        if (i % 79 == 0)                                                                                   \
            pass::Reset();                                                                                 \
        gpu->record(pass::BeginScene(&camera, w, h, ow, oh), pass::Frame());                               \
        gpu->record(pass::RayReconstruction(), pass::InScene(), pass::JitterPixels()[0],                   \
                    pass::JitterPixels()[1]);                                                              \
        if (i % 11 != 0)                                                                                   \
            pass::OpaqueDrawn();                                                                           \
        gpu->matrix(pass::ViewProj().entries);                                                             \
        gpu->matrix(pass::PrevViewProj().entries);                                                         \
        pass::EndScene(&camera);                                                                           \
        if (i % 131 != 0) {                                                                                \
            const bool resolved = pass::Resolve(quad, quad);                                               \
            assert(!pass::Resolve(quad, quad));                                                            \
            gpu->record(resolved);                                                                         \
        }                                                                                                  \
        const auto& state = pass::s;                                                                       \
        gpu->record(state.width, state.height, state.out_width, state.out_height, state.phases,            \
                    state.current, state.resolver, state.frame, state.pending, state.in_scene,             \
                    state.have_prev, state.history_valid, state.opaque_drawn, state.frame_ms,              \
                    state.camera_near, state.fov_vertical);                                                \
        gpu->matrix(state.prev_view_proj.entries);                                                         \
    } while (0)

int main(int argc, char** argv) {
    const float tolerance = !strcmp(argv[1], "native") ? 0.f : 0.000001f;
    float max_error = 0;
    FakeDriver a{}, b{};
    Camera camera;
    VBOContainer quad;
    auto& graphics = *Graphics::Instance();
    int tally[4] = {}, rr = 0;
    for (int i = 0; i < 12000; i++) {
        graphics.config_.mode = (i / 13) % 12;
        graphics.hdr = i % 101 != 0;
        graphics.screen_mv_tex.id = (i % 91 != 0) ? 3 : 0;
        graphics.rr_guides = i % 3 != 0;
        graphics.upscale = i % 9 != 0;
        a.vulkan = i % 7 != 0;
        a.dlss = i % 17 != 0;
        a.fsr = i % 19 != 0;
        a.rr = i % 4 != 0;
        a.success = i % 5 != 0;
        a.calls.clear();
        a.values.clear();
        b = a;
        config["upscaler_lod_bias"].value = 1.0f;
        config["rt_rr"].value = 1.0f;
        config["rr_debug_guide"].value = i % 5;
        config["dlss_render_scale"].value = i % 6 ? 0.f : (i % 11) * 0.13f;
        config["dlss_motion_sign"].value = i % 2 ? 1.f : -1.f;
        config["dlss_jitter_sign"].value = i % 3 ? 1.f : -1.f;
        config["dlss_sharpness"].value = (i % 5) * 0.3f;
        config["fsr_sharpness"].value = (i % 10) * 0.2f;
        config["fsr_reactive"].value = i % 3 ? 1 : -1;
        config["temporal_aa_sharpness"].value = (i % 4) * 0.5f - 0.25f;

        const int w = i % 37 == 0 ? 0 : ((i / 29) % 2 ? 1132 : 1780);
        const int h = (i / 19) % 2 ? 608 : 850;
        const int ow = graphics.render_dims[0] = (i / 33) % 2 ? 1920 : 1632;
        const int oh = graphics.render_dims[1] = (i / 47) % 2 ? 1080 : 975;
        render_time += std::chrono::microseconds(i % 201 ? i % 21 * 1541 : 400000);
        camera.near_plane = 0.01f * (1 + i % 14);
        camera.proj.entries[0] = 1.25f;
        camera.proj.entries[5] = 0.6f + (i % 30) * 0.04f;
        camera.proj.entries[10] = 0.f;
        camera.proj.entries[11] = -1.f;
        camera.proj.entries[14] = camera.near_plane;
        camera.proj.entries[15] = 0.f;
        // Cover near-axis views far from the origin and arbitrary pitch/yaw/roll
        // with off-axis projections. The 51-frame jumps are intentional camera cuts.
        camera.proj.entries[8] = i < 6000 ? 0.f : 0.027f;
        camera.proj.entries[9] = i < 6000 ? 0.f : -0.012f;
        if (i < 6000) {
            camera.view.SetRotationY(i % 51 == 0 ? 120.f : (i % 8) * 0.00001f);
        } else {
            camera.view.SetRotationEuler(36.23, 53.12 + i % 31 * 0.0005, -79.34);
        }
        camera.view.SetTranslationPart(
            vec3(11054.f + (i % 41 == 0 ? 4.f : 0.f), 0.7f, 7.2f + (i % 22) * 0.01f));
        gpu = &a;
        RUN(original);
        gpu = &b;
        RUN(rust);

        assert(a.calls == b.calls);
        assert(a.values.size() == b.values.size());
        if (std::find(a.calls.begin(), a.calls.end(), "DLSS") != a.calls.end() && graphics.rr_guides &&
            a.rr)
            rr++;
        if (!original::s.pending && original::s.history_valid)
            ++tally[original::s.resolver];
        for (size_t j = 0; j < a.values.size(); j++) {
            const float error = std::abs(a.values[j] - b.values[j]);
            if (!(error <= tolerance)) {
                fprintf(stderr, "Mismatch at frame %d value %zu: %.9g vs %.9g\n", i, j, a.values[j],
                        b.values[j]);
                return 1;
            }
            max_error = std::max(error, max_error);
        }
    }
    assert(tally[1] > 0 && tally[2] > 0 && tally[3] > 0 && rr > 0);
    printf("%s: 12000 scene attempts, %d TAA, %d DLSS, %d FSR, %d RR requests, max error %g\n", argv[1],
           tally[1], tally[2], tally[3], rr, max_error);
}
