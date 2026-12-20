// SPDX-License-Identifier: Apache-2.0
#include <Utility/waveform_obj_serializer.h>
#include <cmath>
#include <cstring>
#include <limits>
#include <random>
extern "C" void write_mesh(const float*, size_t, const uint32_t*, size_t);

int main() {
    std::mt19937 rng(0x91a3e10);
    vector<float> vertices = {
        0.f, -0.f, .0001f, 999999.5f, 1.234565f, 1.234575f,
        std::numeric_limits<float>::denorm_min(), std::numeric_limits<float>::max(),
        std::numeric_limits<float>::min(),
    };
    for (int n = -44; n <= 38; ++n) {
        const float x = float(std::pow(10., n));
        vertices.insert(vertices.end(), {std::nextafter(x, 0.f), x, std::nextafter(x, INFINITY)});
    }
    while (vertices.size() < 3 * 32768) {
        uint32_t bits = rng();
        float x;
        std::memcpy(&x, &bits, sizeof(bits));
        if (std::isfinite(x)) vertices.push_back(x);
    }
    vector<uint32_t> faces;
    for (unsigned n = 0; n != 8192 * 3; ++n) faces.push_back(rng() % (vertices.size() / 3));
    SerializeToObj("reference.obj", vertices, faces);
    write_mesh(vertices.data(), vertices.size(), faces.data(), faces.size());
}
