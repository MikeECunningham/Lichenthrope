// SPDX-License-Identifier: Apache-2.0
#include <GUI/IMUI/im_tween.h>
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <random>
extern "C" IMTween* lich_im_tween_at(uint32_t);

int main() {
    std::mt19937 rng(0x74c546);
    if (lich_im_tween_at(outInBounceTween + 1) || lich_im_tween_at(UINT32_MAX)) return 2;
    unsigned count = 0, errors = 0;
    for (int k = 0; k <= outInBounceTween; ++k) {
        auto* original = getTweenInstance(static_cast<IMTweenType>(k));
        auto* rust = lich_im_tween_at(k);
        if (!rust || rust != lich_im_tween_at(k) || rust->refCount != 0) return 3;
        if (k && rust == lich_im_tween_at(k-1)) return 4;
        unsigned differences = 0;
        for (int i = 0; i < 16384; ++i) {
            const float d = (1 + rng()%50000) / 100.f;
            const float t = i < 3 ? d * (i*.5f) : (rng() % 100001) / 100000.f * d;
            const float b = (int(rng()%20000) - 10000) / 10.f;
            const float c = (int(rng()%20000) - 10000) / 7.f;
            const float expected = original->compute(t, b, c, d);
            const float result = rust->compute(t, b, c, d);
            if (std::memcmp(&result, &expected, sizeof(float))) {
                if (!differences++)
                    std::fprintf(stderr, "curve %d at %g / %g, %g + %g got %a expected %a\n",
                                 k,t,d,b,c,result,expected);
                ++errors;
            }
            ++count;
        }
    }
    std::printf("IMUI easing compared %u samples, %u differences\n", count, errors);
    return errors != 0;
}
