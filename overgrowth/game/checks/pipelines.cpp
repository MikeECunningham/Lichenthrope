// Compare parsed state, FNV input order, and re-encoded stream, including
// legacy records that lack all eight color slots. No Vulkan library required.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <random>
#include <sstream>
#include <string>
#include <vector>

using GLuint = uint32_t;
using GLenum = uint32_t;
using GLint = int;
constexpr GLenum GL_FLOAT = 0x1406;
struct Target { static constexpr int kMaxColor = 8; };
namespace VkPrograms {
struct Info { std::string name; uint32_t flags; };
}
#include "pipeline.inc"

extern "C" size_t decode(const char*, size_t, int, uint32_t*, uint64_t*, uint32_t*, char*, size_t);
static_assert(sizeof(Key) == 88 && sizeof(VertexAttrib) == 24);
static size_t passed, rejected;
static void compare(const std::string& line, int fsaa) {
    alignas(8) uint32_t output[22];
    uint64_t hash = 0;
    uint32_t flags = 0;
    std::vector<char> text(15 * line.size() + 512);
    size_t length = decode(line.data(), line.size(), fsaa, output, &hash, &flags, text.data(), text.size());
    VkPrograms::Info info;
    Key key{};
    VertexInput input;
    if (!ParseRecord(line, fsaa, &info.name, &info.flags, &key, &input)) {
        assert(!length);
        ++rejected;
        return;
    }
    assert(length && length <= text.size());
    assert(flags == info.flags);
    assert(hash == VertexHash(input));
    assert(!std::memcmp(output, &key, sizeof(key)) && output[21] == 0);
    assert(RecordOf(key, info, input, fsaa) == std::string(text.data(), length));
    ++passed;
}

int main(int argc, char** argv) {
    std::mt19937 rng(1713);
    for (int i = 0; i < 16384; ++i) {
        VkPrograms::Info info{"model #NRD #PASS \xff", uint32_t(rng())};
        int fsaa = 1 << (i % 4);
        VertexInput input;
        Key k{};
        k.depth_format = rng();
        k.num_color = i % 9;
        for (auto& c : k.color_formats) c = rng();
        k.samples = (rng() & 1) ? fsaa : 1;
        k.topology = rng();
        k.polygon_mode = rng();
        k.blend = rng();
        k.blend_alpha_dst = rng();
        k.write_masks = rng();
        k.alpha_to_coverage = rng() & 1;
        for (auto& d : input.divisors) d = rng();
        for (int j = 0; j < i % 15; ++j) {
            VertexAttrib a;
            a.binding = j;
            a.location = rng();
            a.size = int(rng());
            a.type = rng();
            a.normalized = rng() & 1;
            a.offset = rng();
            input.attribs.push_back(a);
        }
        auto record = RecordOf(k, info, input, fsaa);
        compare(record, fsaa);
        compare(record, fsaa == 1 ? 8 : 1);
        record[rng() % record.size()] = "|;:+- \0"[rng() % 7];
        compare(record, fsaa);
    }
    for (const auto legacy : {"37", "37,55", " ,+3,-4", "1,2,3,4,5,6,7,8,9", ""}) {
        compare(std::string("2|1|18446744073709551616|effect|") + legacy +
                "|5|1|1|4|3|2|1|0|1||0,0,0,0,0,0,0,0,0,0,0,0,0,0,0", 1);
    }
    for (int i = 1; i < argc; ++i) {
        std::ifstream file(argv[i]);
        assert(file);
        for (std::string line; std::getline(file, line);)
            compare(line, line.rfind("2|M|", 0) == 0 ? 4 : 1);
    }
    std::printf("Vulkan pipeline records matched. %zu decoded, %zu rejected\n", passed, rejected);
}
