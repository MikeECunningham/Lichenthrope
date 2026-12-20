#include "Version/version.h"
#include <cstdio>
#include <cstdint>

extern const int phoenix_build_id = -1;
const char *phoenix_platform = "", *phoenix_arch = "";
const char *phoenix_git_version_string = "", *phoenix_build_timestamp = "";

extern "C" int compare(const char *, size_t, const char *, size_t);

static uint32_t state = 0x491b64d;
static unsigned draw(unsigned n) {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    return state % n;
}

static std::string make() {
    static const std::string part[] = {
        "00", "01", "01b", "0", "12", "999", "-", "a", "a-", "A", "_",
        std::string(180, '4'), std::string("\x00\x80", 2), "", "RC"
    };
    std::string text = "0.42.0";
    if (!draw(4)) text = std::to_string(draw(4)) + ".42." + part[draw(15)];
    if (draw(2)) {
        text += "-" + part[draw(15)];
        for (unsigned i = draw(6); i; --i) text += "." + part[draw(15)];
    }
    if (draw(2)) text += "+" + part[draw(15)];
    if (!draw(6)) text.resize(draw(text.size() + 1));
    return text;
}

int main() {
    for (int i = 0; i < 200000; ++i) {
        const auto a = make();
        const auto b = i % 3 ? make() : a + "." + std::to_string(draw(999));
        const int expected = CompareSemanticVersions(a, b);
        if (expected != compare(a.c_str(), a.size(), b.c_str(), b.size())) {
            std::fprintf(stderr, "release precedence differs at pair %d\n", i);
            return 1;
        }
    }
    std::puts("200000 semantic version comparisons matched");
}
