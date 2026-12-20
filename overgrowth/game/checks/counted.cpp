// Exercise the ownership boundary in both directions with retained SDK copies.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <new>
#include <vector>
#include <Internal/referencecounter.h>

struct Item {
    int id;
    std::vector<int>& released;
    Item(int id, std::vector<int>& trace) : id(id), released(trace) {}
    virtual ~Item() { released.push_back(-id); }
};
struct Payload : Item {
    std::vector<int> members;
    Payload(int id, std::vector<int>& trace) : Item(id, trace), members(id % 25, id) {}
    ~Payload() override { released.push_back(id); }
};

extern "C" {
void adopt_owner(void*, Item*);
void copy_owner(void*, void*);
void* assign_owner(void*, void*);
void set_owner(void*, Item*);
void drop_owner(void*);
int reference_count(void*);
}

using Owner = ReferenceCounter<Item>;
struct Slot {
    alignas(Owner) unsigned char storage[sizeof(Owner)];
    Owner* ptr() { return reinterpret_cast<Owner*>(storage); }
};
static unsigned random_word() {
    static uint32_t seed = 63159;
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    return seed;
}

int main() {
    constexpr int n = 32;
    Slot expected[n], actual[n];
    std::vector<int> native, mixed;
    for (int i = 0; i < n; ++i) {
        new (expected[i].storage) Owner(nullptr);
        adopt_owner(actual[i].storage, nullptr);
    }
    for (int step = 1; step <= 131072; ++step) {
        const int i = random_word() % n, j = random_word() % n;
        auto a = expected[i].ptr(), b = actual[i].ptr();
        auto c = expected[j].ptr(), d = actual[j].ptr();
        const unsigned bits = random_word();
        const bool rust = bits & 4;
        if ((bits & 3) == 0) {
            const bool empty = bits & 8;
            a->Set(empty ? nullptr : new Payload(step, native));
            Item* p = empty ? nullptr : new Payload(step, mixed);
            if (rust) set_owner(b, p);
            else b->Set(p);
        } else if ((bits & 3) == 1 && i != j) {
            a->~Owner();
            new (a) Owner(*c);
            if (bits & 8) drop_owner(b);
            else b->~Owner();
            if (rust) copy_owner(b, d);
            else new (b) Owner(*d);
        } else {
            *a = *c;
            if (rust) { auto returned = assign_owner(b, d); assert(b == returned); }
            else *b = *d;
        }
        for (int k = 0; k < n; ++k) {
            auto x = expected[k].ptr(), y = actual[k].ptr();
            assert(x->GetReferenceCount() == reference_count(y));
            assert(x->Valid() == y->Valid());
            if (x->Valid()) assert(x->GetPtr()->id == y->GetPtr()->id);
        }
        assert(native.size() == mixed.size());
    }
    for (int i = n; i--;) {
        expected[i].ptr()->~Owner();
        if (i & 1) drop_owner(actual[i].ptr());
        else actual[i].ptr()->~Owner();
    }
    assert(native == mixed);
    std::printf("131072 shared counter operations, %zu releases matched\n", native.size() / 2);
}
