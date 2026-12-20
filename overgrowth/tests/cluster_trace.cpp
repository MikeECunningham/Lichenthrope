// SPDX-License-Identifier: Apache-2.0
// The reference inline methods here use the upstream mat4.cpp. The Rust
// functions linked into this executable use their own matrix implementation.
#include <Graphics/decal_cluster_bounds.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>

using namespace DecalClusterBounds;
extern "C" {
bool lich_cluster_invertible(const mat4&);
Result lich_cluster_view(const vec3&, const vec3&, const mat4&, float, Bounds&);
Result lich_cluster_project(const Box&, const mat4&, const mat4&, const mat4&, float, Bounds&);
Result lich_cluster_grid(Bounds&, const vec3&, const vec3&, unsigned, unsigned, unsigned, float, float, Grid&);
}

namespace {
void require(bool ok, const char* stage, int n) {
    if (!ok) {
        std::fprintf(stderr, "Cluster mismatch at %s, trial %d\n", stage, n);
        std::exit(1);
    }
}
bool same(const Bounds& a, const Bounds& b) {
    return std::memcmp(&a, &b, sizeof(a)) == 0;
}
}

int main() {
    std::mt19937 rng(9274161);
    auto sample = [&]() { return float(rng() >> 8) / 2097152.f - 4.f; };
    auto point = [&]() { return vec3{sample(), sample(), sample()}; };
    int visible = 0;
    constexpr int count = 65536;
    for (int n = 0; n < count; ++n) {
        mat4 world, view, projection;
        for (int i = 0; i < 16; ++i) {
            world.entries[i] = sample();
            view.entries[i] = sample();
            projection.entries[i] = sample();
        }
        if (n & 1) {
            world.entries[3] = world.entries[7] = world.entries[11] = 0.f;
            world.entries[15] = 1.f;
        }
        if (n & 2) {
            view.entries[3] = view.entries[7] = view.entries[11] = 0.f;
            view.entries[15] = 1.f;
            view.entries[14] = -32.f;
        }
        if (n & 4) {
            projection.entries[3] = projection.entries[7] = 0.f;
            projection.entries[11] = -1.f;
            projection.entries[15] = 0.f;
        }
        Box volume;
        volume.center = point();
        volume.dims = point() + vec3(5.f);
        float near = 0.125f;
        switch ((n >> 3) % 19) {
            case 0: world.entries[n % 16] = NAN; break;
            case 1: volume.dims[0] = 0; break;
            case 2: view.entries[n % 16] = INFINITY; break;
            case 3: volume.center[1] = -INFINITY; break;
            case 4: near = kMinimumW; break;
            case 5: projection.entries[n % 16] = NAN; break;
            case 6: world.entries[0] = world.entries[1] = world.entries[2] = 0.f; break;
            case 7: world.entries[0] = std::numeric_limits<float>::max(); break;
            case 8: std::copy(world.entries, world.entries + 4, world.entries + 4); break;
        }
        require(Invertible(world) == lich_cluster_invertible(world), "inverse", n);
        Bounds a, b;
        const auto first = Project(volume, world, view, projection, near, a);
        const auto second = lich_cluster_project(volume, world, view, projection, near, b);
        require(first == second && same(a,b), "volume", n);
        const vec3 lower = point() - vec3(2.f), upper = point() + vec3(2.f);
        const auto av = ProjectViewBounds(lower, upper, projection, near, a);
        const auto bv = lich_cluster_view(lower, upper, projection, near, b);
        require(av == bv && same(a,b), "near clip", n);

        a.minimum = vec3{sample(), sample(), -100.f + sample()};
        a.maximum = vec3{14.f + sample(), 9.f + sample(), -3.f + sample()};
        const vec3 lo(0.f,0.f,-120.f), hi(16.f,10.f,-.125f);
        unsigned depth = 32;
        float scale = 4.f + sample();
        switch (n % 13) {
            case 0: depth = 0; break;
            case 1: a.minimum[0] = -0.f; break;
            case 2: a.maximum[1] = NAN; break;
            case 3: a.maximum[2] = a.minimum[2]; break;
            case 4: scale = -1.f; break;
            case 5: a.maximum[2] = -.125f; break;
        }
        b = a;
        Grid ag{}, bg{};
        const auto ar = ClipToGrid(a, lo, hi, 16, 10, depth, near, scale, ag);
        const auto br = lich_cluster_grid(b, lo, hi, 16, 10, depth, near, scale, bg);
        require(ar == br && same(a,b) && !std::memcmp(&ag,&bg,sizeof(ag)), "grid", n);
        visible += ar == Result::Visible;
    }
    require(visible > count/4, "grid coverage", visible);
    std::printf("Cluster bounds matched %d cases, %d visible grids.\n", count, visible);
}
