// Compare the roster permutation and the *next* draw, twice per case.
#include <algorithm>
#include <cassert>
#include <cstdio>
#include <numeric>
#include <random>
#include <vector>

extern "C" void shuffle(uint32_t, int*, size_t, uint32_t*);
extern "C" void draw_words(uint32_t, uint32_t*, size_t);
int main() {
    for (uint32_t seed : {0u, 1u, 5489u, 0x81234567u, UINT32_MAX}) {
        uint32_t words[8192];
        draw_words(seed, words, 8192);
        std::mt19937 original(seed);
        for (uint32_t word : words) assert(word == original());
    }
    std::puts("40,960 MT19937 words matched");
    std::mt19937 cases(621);
    size_t total=0;
    for (int n=0; n<=512; ++n) {
        for (int j=0; j<48; ++j) {
            auto size=n<508 ? n : 65535+(n-509);
            auto seed=j==0 ? 0U : j==1 ? UINT32_MAX : uint32_t(cases());
            std::mt19937 rng(seed);
            // Give the Rust slice a valid sentinel for an empty list.
            std::vector<int> rust(size+1), original(size+1);
            std::iota(rust.begin(),rust.end(),1);
            original=rust;
            uint32_t tail[17]={};
            shuffle(seed,rust.data(),size,tail);
            std::shuffle(original.begin(),original.end()-1,rng);
            for (int i=0;i<16;++i) assert(tail[i]==rng());
            std::shuffle(original.begin(),original.end()-1,rng);
            assert(original==rust && tail[16]==rng());
            ++total;
        }
    }
    std::printf("%zu pairs of team shuffles and %zu subsequent draws matched\n",total,total*17);
}
