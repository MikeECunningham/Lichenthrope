#include <Graphics/modelsurfacewalker.h>
#include <Math/enginemath.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <iostream>
#include <list>
#include <cstdio>
#include <cstdlib>
#include <cstring>
using GLuint = unsigned;
using GLfloat = float;
#define PROFILER_ZONE(...)
#define LOG_ASSERT_LT(...)
#define LOGE                                                                                               \
    if (false)                                                                                             \
    std::cerr
template <class T> static void emit(const T& value) {
    std::fwrite(&value, sizeof(value), 1, stdout);
}
struct Model {
    std::vector<float> vertices, tex_coords;
    std::vector<unsigned> faces;
};
struct BloodSurface {
    struct TransformedVertexGetter {
        Model* mesh;
        vec3 GetTransformedVertex(int i) {
            auto* p = mesh->vertices.data() + 3 * i;
            return vec3(p[0] + p[2] * 0.1f, p[1] - p[0] * .03f, p[2] + p[1] * .16f);
        }
    };
};
struct SceneGraph {
    SceneGraph* particle_system = this;
    void MakeParticle(SceneGraph*, const char* type, vec3 p, vec3, vec3) {
        emit(type[15]);
        emit(p);
    }
};
struct Graphics {
    struct {
        vec3 blood_color() { return vec3(1.f); }
    } config_;
    static Graphics* Instance() {
        static Graphics g;
        return &g;
    }
};
#include "../native/blood.inc"

struct tri_data {
    vec3 p[3];
    vec2 decal_coord[3];
};
struct Cut {
    vec2 start, end;
};
struct Fixture {
    Model* model;
    LichGetter* transformed_vertex_getter_;
    ModelSurfaceWalker model_surface_walker;
    using SurfaceWalkerList = std::list<SurfaceWalker>;
    SurfaceWalkerList surface_walkers;
    int drip_update_delay = 0;
    static constexpr int DRIP_DELAY = 4;
    void step(SceneGraph* scenegraph, float timestep, bool stock) {
        std::vector<WalkLine> trace[3];
        if (stock) {
#include "stock_step.inc"
        } else {
#include "converted_step.inc"
        }
        emit(drip_update_delay);
        emit(surface_walkers.size());
        for (auto& w : surface_walkers) {
            emit(w.tri);
            emit(w.last_tri);
            emit(w.on_edge);
            emit(w.pos);
            emit(w.amount);
            emit(w.delay);
        }
        float ts = 1.f / 512.f;
        std::vector<float> blood_points;
        std::vector<Cut> cut_lines{{vec2(.1f, .2f), vec2(.3f, .4f)}};
        for (int i = 0; i < 3; ++i) {
            if (stock) {
#include "stock_lines.inc"
            } else {
                size_t base = blood_points.size();
                blood_points.resize(base + 40 * (trace[i].size() + cut_lines.size()));
                const auto written =
                    lich_blood_lines(SurfaceMesh(model), trace[i].data(), trace[i].size(), cut_lines.data(),
                                     cut_lines.size(), ts, RangedRandomFloat, blood_points.data() + base);
                blood_points.resize(base + written);
                cut_lines.clear();
            }
            emit(blood_points.size());
            for (auto x : blood_points)
                emit(x);
        }
    }
    int direction(vec3 bone_pos, vec3 direction) {
#include "stock_direction.inc"
        return closest_tri;
    }
    int nearest(vec3 bone_pos) {
#include "stock_nearest.inc"
        return closest_tri;
    }
    vec2 tex(int tri, vec3 weights) {
#include "stock_tex.inc"
    }
    void decal(const std::vector<int>& hit_list, vec3 pos, vec3 dir, float size, bool stock) {
        if (stock) {
#include "stock_decal.inc"
            for (auto x : data)
                emit(x);
        } else {
            std::vector<float> out(hit_list.size() * 12);
            auto count = lich_blood_decal(SurfaceMesh(model, transformed_vertex_getter_), hit_list.data(),
                                          hit_list.size(), pos, dir, size, RangedRandomFloat, out.data());
            if (count != hit_list.size())
                exit(4);
            for (auto x : out)
                emit(x);
        }
    }
};
int main(int argc, char** argv) {
    bool stock = argc == 2 && !std::strcmp(argv[1], "stock");
    SceneGraph scene;
    for (int trial = 0; trial < 48; ++trial) {
        srand(401 + trial);
        Model model;
        LichGetter getter{&model};
        Fixture f;
        f.model = &model;
        f.transformed_vertex_getter_ = &getter;
        auto random = []() { return RangedRandomFloat(-1.f, 1.f); };
        for (unsigned i = 0; i < 25; i++) {
            float x = float(i % 5), y = float(i / 5);
            model.vertices.insert(model.vertices.end(), {x * .02f, y * .02f, random() * .003f});
            model.tex_coords.insert(model.tex_coords.end(), {x * .25f, y * .25f});
            if (i < 20 && i % 5 < 4)
                model.faces.insert(model.faces.end(), {i, i + 1, i + 5, i + 5, i + 1, i + 6});
        }
        f.model_surface_walker.AttachTo(model.vertices, model.faces);
        auto mesh = SurfaceMesh(&model, &getter);
        for (int i = 0; i < 32; i++) {
            // Preserve the Linux GCC order in the generated *inputs* as
            // well. Do not let the caller's compiler pick which sample is X.
            auto sample = [&]() {
                const float z = random();
                const float y = random();
                const float x = random();
                return vec3(x, y, z);
            };
            const vec3 pos = sample();
            const vec3 dir = sample();
            emit(stock ? f.direction(pos, dir) : lich_blood_nearest(mesh, pos, dir, false));
            emit(stock ? f.nearest(pos) : lich_blood_nearest(mesh, pos, dir, true));
            vec2 uv;
            if (stock)
                uv = f.tex(i, dir);
            else
                lich_blood_uv(mesh, i, dir, uv);
            emit(uv);
            f.decal({i, (i + 1) % 32, (i + 2) % 32}, pos, dir, .12f, stock);
            SurfaceWalker w;
            w.tri = i;
            w.last_tri = -1;
            w.pos = vec3(.2f, .25f, .55f);
            w.amount = 0.035f + (i % 4) * .02f;
            w.delay = (i % 3) * .02f;
            w.can_drip = i % 5 != 0;
            w.type = SurfaceWalker::Type(i % 3);
            f.surface_walkers.push_back(w);
        }
        for (int tick = 0; tick < 56; ++tick)
            f.step(&scene, 1.f / 120.f, stock);
    }
}
