// Test only. The runner extracts the three functions and both records
// directly from the reference revision's Graphics/model.cpp.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <string>
#include <vector>

using GLfloat = float;
using GLuint = unsigned;
static constexpr int kAnyPath = 0, kDataPaths = 1, kModPaths = 2, kPathSize = 4096;
static void FindFilePath(const char *path, char *out, int size, int, bool = true) {
    if (std::snprintf(out, size, "%s", path) >= size) std::abort();
}
static FILE *my_fopen(const char *p, const char *m) { return std::fopen(p, m); }
static void FatalError(const char *, const char *, const char *) { std::abort(); }
#define LOGE std::cerr
#include "model_reader.inc"

static_assert(sizeof(ObjFileStats) == 20 && sizeof(TempModel) == 256);
extern "C" size_t compare_mesh(const char *, const int *, unsigned, const void *const *);
int main() {
    std::string name;
    size_t files = 0, values = 0, triangles = 0;
    while (std::getline(std::cin, name, '\0')) {
        ObjFileStats stats{};
        TempModel m{};
        if (!GetObjFileStats(name, stats, true)) return 2;
        LoadTempModel(name, m, stats);
        if (stats.num_tex) LoadSecondUVs(name, m, stats);
        const int counts[] = {stats.num_vert, stats.num_normal, stats.num_tex, stats.num_face, stats.objects};
        const void *buffers[] = {m.vertices.data(), m.normals.data(), m.tex_coords.data(),
            m.vert_indices.data(), m.norm_indices.data(), m.tex_indices.data(),
            m.tex_coords2.data(), m.tex_indices2.data()};
        values += compare_mesh(name.c_str(), counts, m.fc, buffers);
        ++files;
        triangles += m.fc;
    }
    if (!files || !triangles) return 3;
    std::cout << files << " OBJ inputs, " << triangles << " triangles, " << values
              << " positions, normals, UV components and indices identical" << std::endl;
}
