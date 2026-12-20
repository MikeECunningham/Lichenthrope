// Test only. Compile the original classes in their own namespace, beside
// the Rust symbols, logging each texture-manager call in order.
#include <array>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>
#include <vector>
#include <random>
using Calls = std::vector<std::pair<uint32_t, int>>;
static Calls recorded[2];
static int totals[2][9];

extern "C" void report(bool reference, uint32_t id, int delta) {
    recorded[reference].emplace_back(id, delta);
    if (id != UINT32_MAX) {
        assert(id < 9);
        totals[reference][id] += delta;
        assert(totals[reference][id] >= 0);
    }
}
extern "C" bool step(uint32_t, void*, void*, uint32_t, int, int);
namespace oracle {
constexpr uint32_t INVALID_ID = UINT32_MAX;
struct TextureDummyRef {};
struct Textures {
    static Textures* Instance() { static Textures instance; return &instance; }
    void IncrementRefCount(uint32_t id) {report(true, id, 1);}
    void DecrementRefCount(uint32_t id) {report(true, id, -1);}
};
#include "upstream.h"
}

int main() {
    using namespace oracle;
    static_assert(sizeof(RenderTarget)==112 && alignof(RenderTarget)==4, "target size");
    constexpr unsigned slots=13;
    RenderTarget a[slots];
    alignas(16) uint8_t b[slots][112]{};
    for (auto& slot:b) assert(step(0,slot,nullptr,0,0,0));
    std::mt19937 rng(37);
    uint64_t count=0;
    for (unsigned n=0; n<131072; ++n) {
        unsigned i=rng()%slots,j=rng()%slots;
        unsigned op=1+rng()%5;
        if(op==1 && a[i].num_color==RenderTarget::kMaxColor) op=5;
        if(op==4 && i==j) j=(j+1)%slots;
        int id=rng()%9,level=rng()%7,layer=int(rng()%9)-1;
        // Borrow an existing reference for the duration of each pass.
        // Its caller-owned lifetime sits outside the recorded operations.
        TextureRef t;
        t.id=id;
        switch(op) {
            case 1: a[i].Color(t,level,layer); break;
            case 2: a[i].Depth(t,level); break;
            case 3: a[i]=a[j]; break;
            case 4: a[i].~RenderTarget(); new(a+i) RenderTarget(a[j]); break;
            case 5: a[i].~RenderTarget(); new(a+i) RenderTarget(); break;
        }
        t.id=-1;
        assert(step(op,b[i],b[j],id,level,layer)==a[i].IsWindow());
        assert(std::memcmp(b[i],a+i,112)==0);
        if ((n & 3) == 0) {
            static_assert(sizeof(RenderTargetState)==116, "frame layout");
            RenderTargetState first{};
            first.target=a[i];
            first.draw_count=static_cast<int>(n);
            RenderTargetState second(first);
            first.draw_count=0;
            first=second;
            assert(first.draw_count==static_cast<int>(n));
            assert(step(7,nullptr,b[i],n,0,0));
        }
        assert(recorded[0]==recorded[1]);
        count+=recorded[0].size();
        for(auto& calls:recorded) calls.clear();
    }
    for(unsigned i=0; i<slots; ++i) {
        step(6,b[i],nullptr,0,0,0);
        a[i].~RenderTarget();
        new(a+i) RenderTarget();
    }
    assert(recorded[0]==recorded[1]);
    for(const auto& table:totals)
        for(int total:table) assert(total==0);
    std::printf("Matched 131072 render target operations and %llu lifetime events\n",
                static_cast<unsigned long long>(count+recorded[0].size()));
}
