// Development-only reference. preview.inc comes directly from Overdone.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <list>
#include <vector>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/enginemath.h>

using namespace std;
static vector<float> coordinates;
static vector<unsigned> indices;
static void DisplayError(const char*, const char*) { abort(); }
#include "preview.inc"

extern "C" void compare_mesh(const float*, size_t, const unsigned*, size_t,
                             const float*, size_t, const unsigned*, size_t);
static uint32_t seed = 0x81f6e185;
static uint32_t next_int() {
    seed = seed * 1664525u + 1013904223u;
    return seed >> 8;
}

int main() {
    size_t values = 0;
    const int scenes = 2048;
    for (int n = 0; n < scenes; ++n) {
        int points = 3 + next_int() % 17;
        vector<float> vertices(3 * points);
        vector<unsigned> faces(3 * (1 + next_int() % 15));
        for (auto& c : vertices) {
            // Mix half-unit voxel boundaries with unsnapped coordinates.
            c = n % 2 ? (int(next_int() % 17) - 8) * .5f
                      : (int(next_int() % 9001) - 4500) * .001f;
        }
        if (n % 5 == 0) {
            for (int i = n % 3; i < int(vertices.size()); i += 3) vertices[i] = -0.f;
        }
        for (auto& index : faces) index = next_int() % points;
        coordinates.clear();
        indices.clear();
        VoxellizeMesh(faces, vertices);
        compare_mesh(vertices.data(), vertices.size(), faces.data(), faces.size(),
                     coordinates.data(), coordinates.size(), indices.data(), indices.size());
        values += coordinates.size() + indices.size();
    }
    if (!values) return 1;
    printf("Editor voxel preview matched %zu values over %d meshes.\n", values, scenes);
}
