// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
#include <cstddef>
namespace {
using LichGetter = BloodSurface::TransformedVertexGetter;
struct LichBloodMesh {
    const float* vertices;
    size_t count;
    const unsigned* faces;
    size_t triangles;
    const float* texture;
    size_t coords;
    void* getter;
    void (*vertex)(void*, int, vec3&);
};
struct LichBloodContext {
    ModelSurfaceWalker* walker;
    std::vector<WalkLine>* traces;
};
struct LichCrossing {
    float fraction;
    int vertex;
};
using LichMove = LichCrossing (*)(void*, SurfaceWalker&, vec3*, const vec3&, float);
using LichRange = float (*)(float, float);
static_assert(sizeof(SurfaceWalker) == 40 && offsetof(SurfaceWalker, pos) == 12 &&
                  offsetof(SurfaceWalker, amount) == 24 && offsetof(SurfaceWalker, can_drip) == 32 &&
                  offsetof(SurfaceWalker, type) == 36 && sizeof(WalkLine) == 28 && sizeof(vec2) == 8 &&
                  sizeof(vec3) == 12 && SurfaceWalker::BLOOD == 0 && SurfaceWalker::WATER == 1 &&
                  SurfaceWalker::FIRE == 2,
              "Review surface layout");
extern "C" {
bool lich_blood_due(int&);
int lich_blood_advance(const LichBloodMesh&, SurfaceWalker&, float, void*, LichMove, vec3&);
unsigned lich_blood_pass(bool, bool, bool, int&, int&);
void lich_blood_uv(const LichBloodMesh&, int, const vec3&, vec2&);
int lich_blood_nearest(const LichBloodMesh&, const vec3&, const vec3&, bool);
size_t lich_blood_lines(const LichBloodMesh&, const WalkLine*, size_t, const void*, size_t, float,
                        LichRange, float*);
size_t lich_blood_decal(const LichBloodMesh&, const int*, size_t, const vec3&, const vec3&, float,
                        LichRange, float*);
}
LichBloodMesh SurfaceMesh(const Model* model, LichGetter* getter = nullptr) {
    return {
        model->vertices.data(),
        model->vertices.size() / 3,
        model->faces.data(),
        model->faces.size() / 3,
        model->tex_coords.data(),
        model->tex_coords.size() / 2,
        getter,
        [](void* ctx, int i, vec3& out) { out = static_cast<LichGetter*>(ctx)->GetTransformedVertex(i); }};
}
LichCrossing CrossTriangle(void* ctx, SurfaceWalker& w, vec3* points, const vec3& dir, float dist) {
    auto& context = *static_cast<LichBloodContext*>(ctx);
    SWresults result = context.walker->Move(w, points, dir, dist, &context.traces[w.type]);
    return {result.dist_moved, result.at_point};
}
} // namespace
