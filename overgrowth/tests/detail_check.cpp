// Test original and generated methods against the same synthetic meshes.
#include <Math/enginemath.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <Math/quaternions.h>
#include <emmintrin.h>
#include <climits>
#include <cassert>
#include <cstring>
#include <cstdio>
#include <random>
#include <vector>
#include <map>

#define PROFILER_ZONE(...)
using GLfloat = float;
using GLuint = unsigned;
enum { kVBOFloat = 1, kVBOStatic = 2, kVBOElement = 4 };
struct Buffer {
    std::vector<unsigned char> data;
    void Fill(int, size_t bytes, void* src) {
        auto* base = static_cast<unsigned char*>(src);
        data.assign(base, base + bytes);
    }
};
#include "patches.inc"
DOPatch::DOPatch() : calculated(false), sphere_radius(0.f) {
}
TriInt::TriInt(int x, int y, int z) : val{x, y, z} {
}
bool TriInt::operator==(const TriInt& b) const {
    return !memcmp(val, b.val, sizeof(val));
}
bool TriInt::operator<(const TriInt& b) const {
    return memcmp(val, b.val, sizeof(val)) < 0;
}
struct Model {
    std::vector<float> vertices, normals, tex_coords, tex_coords2, tangents, bitangents;
    std::vector<unsigned> faces;
    vec3 bounding_sphere_origin{0.27f, 0.75f, -0.08f};
};
struct Models {
    static Models* Instance() {
        static Models models;
        return &models;
    }
    Model& GetModel(int) {
        static Model model;
        return model;
    }
};
bool g_detail_objects_reduced;

struct Image {
    struct byte4 {
        unsigned char entries[4];
        unsigned char& operator[](int i) { return entries[i]; }
    };
    int width_ = 19, height_ = 13;
    std::vector<byte4> pixels_;
};
struct Surface {
    bool window_valid_ = false;
    int detail_model_id = 0;
    const Model* base_model_ptr;
    float jitter_degrees = 15, density = 1, normal_conform = 0.8f;
    float min_scale = 0.45f, max_scale = 1.7f, min_embed = -0.4f, max_embed = 0.23f;
    std::vector<float> triangle_area;
    std::map<TriInt, DOPatch> patches;
    int bounding_box[6];
};

#define DECLARE_SURFACE                                                                                    \
    struct BatchModel {                                                                                    \
        bool created = false;                                                                              \
        float height = 0;                                                                                  \
        unsigned instance_num_faces = 0;                                                                   \
        Buffer vboc, vboc_el;                                                                              \
        void Create(const Model&);                                                                         \
    };                                                                                                     \
    struct ImageSampler : Image {                                                                          \
        vec4 GetInterpolatedColorUV(float, float) const;                                                   \
        vec4 GetInterpolatedColor(float, float) const;                                                     \
        byte4 GetPixel(int, int) const;                                                                    \
    };                                                                                                     \
    struct DetailObjectSurface : Surface {                                                                 \
        ImageSampler* weight_map;                                                                          \
        void AttachTo(const Model&, mat4);                                                                 \
        void GetTrisInPatches(mat4);                                                                       \
        TriInt GetTriInt(const vec3&);                                                                     \
        void CalcPatchInstances(const TriInt&, DOPatch&, mat4);                                            \
    };
namespace original {
DECLARE_SURFACE
#include "stock.inc"
} // namespace original
namespace port {
DECLARE_SURFACE
#include "rust.inc"
} // namespace port

static float max_error;
static void compare(float a, float b, float tolerance = 0) {
    const float error = std::abs(a - b);
    if (!(error <= tolerance)) {
        fprintf(stderr, "detail comparison failed: %.9g vs %.9g (tolerance %.9g)\n", a, b, tolerance);
        std::abort();
    }
    max_error = std::max(max_error, error);
}
int main(int argc, char** argv) {
    const float tolerance = !strcmp(argv[1], "native") ? 0.f : 0.000004f;
    std::minstd_rand rng(2245);
    auto random = [&]() { return float(rng() % 10000) * 0.0001f; };
    original::ImageSampler native_image;
    port::ImageSampler rust_image;
    for (int i = 0; i < native_image.width_ * native_image.height_; ++i) {
        Image::byte4 pixel;
        for (auto& channel : pixel.entries)
            channel = rng() % 256;
        native_image.pixels_.push_back(pixel);
        rust_image.pixels_.push_back(pixel);
    }
    for (int i = 0; i < 10000; i++) {
        float x = random() * 1.5f - 0.25f, y = random() * 1.5f - 0.25f;
        auto a = native_image.GetInterpolatedColorUV(x, y);
        auto b = rust_image.GetInterpolatedColorUV(x, y);
        for (int k = 0; k < 4; k++)
            compare(a[k], b[k]);
    }

    Model model;
    for (unsigned i = 0; i < 120; i++) {
        model.faces.push_back(i);
        model.vertices.insert(model.vertices.end(), {random() * 13, random() * 3, random() * 13});
        model.normals.insert(model.normals.end(), {random() - 0.5f, 1, random() - 0.5f});
        model.tex_coords.insert(model.tex_coords.end(), {random(), random()});
    }
    model.tex_coords2 = model.tex_coords;
    model.tangents = model.normals;
    model.bitangents = model.vertices;
    original::BatchModel original_batch;
    port::BatchModel rust_batch;
    original_batch.Create(model);
    rust_batch.Create(model);
    compare(original_batch.height, rust_batch.height);
    assert(original_batch.instance_num_faces == rust_batch.instance_num_faces);
    assert(original_batch.vboc.data == rust_batch.vboc.data);
    assert(original_batch.vboc_el.data == rust_batch.vboc_el.data);
    size_t patches = 0, instances = 0;
    for (int i = 0; i < 40; i++) {
        mat4 transform;
        transform.SetTranslationPart(vec3(random() * 40 - 20, random() * 20 - 10, random() * 40 - 20));
        original::DetailObjectSurface a;
        port::DetailObjectSurface b;
        a.weight_map = &native_image;
        b.weight_map = &rust_image;
        a.normal_conform = b.normal_conform = (i % 3) * 0.5f;
        a.density = b.density = random() * 7;
        g_detail_objects_reduced = i % 2;
        if (i % 5 == 0)
            a.jitter_degrees = b.jitter_degrees = 0.f;
        a.AttachTo(model, transform);
        b.AttachTo(model, transform);
        assert(a.triangle_area == b.triangle_area);
        a.GetTrisInPatches(transform);
        b.GetTrisInPatches(transform);
        assert(!memcmp(a.bounding_box, b.bounding_box, sizeof(a.bounding_box)));
        assert(a.patches.size() == b.patches.size());
        for (auto& [key, p] : a.patches) {
            auto& q = b.patches.at(key);
            patches++;
            assert(p.tris == q.tris);
            a.CalcPatchInstances(key, p, transform);
            b.CalcPatchInstances(key, q, transform);
            compare(p.sphere_radius, q.sphere_radius);
            for (int k = 0; k < 3; k++)
                compare(p.sphere_center[k], q.sphere_center[k]);
            assert(p.detail_instances.size() == q.detail_instances.size());
            for (size_t j = 0; j < p.detail_instances.size(); ++j) {
                instances++;
                assert(!memcmp(&p.detail_instances[j], &q.detail_instances[j], sizeof(DetailInstance)));
                for (int k = 0; k < 16; k++)
                    compare(p.detail_instance_transforms[j].entries[k],
                            q.detail_instance_transforms[j].entries[k], tolerance);
                compare(p.detail_instance_origins_x[j], q.detail_instance_origins_x[j], tolerance);
                compare(p.detail_instance_origins_y[j], q.detail_instance_origins_y[j], tolerance);
                compare(p.detail_instance_origins_z[j], q.detail_instance_origins_z[j], tolerance);
            }
        }
    }
    assert(instances > 5000);
    printf("%s: 10000 samples, %zu patches, %zu instances, max error %g\n", argv[1], patches, instances,
           max_error);
}
