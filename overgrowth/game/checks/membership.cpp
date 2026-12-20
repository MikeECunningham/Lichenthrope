#include <algorithm>
#include <array>
#include <cassert>
#include <cstdio>
#include <cstdint>
#include <numeric>
#include <random>
#include <vector>
using EntityType = unsigned;
struct Object {
    EntityType type;
    EntityType GetType() const { return type; }
};
struct SceneGraph { using object_list = std::vector<Object*>; };
#include "original.h"

using Row = std::array<unsigned, 5>;
extern "C" bool detach(Object*, void*, void*, void*);

int main() {
    std::mt19937 rng(160416);
    std::array<Object, 256> objects{};
    for (auto& o : objects) o.type = rng() & 3;
    for (int path = 0; path < 4; ++path) {
        for (int trial = 0; trial < 2048; ++trial) {
            SceneGraph::object_list list;
            std::vector<Row> bounds;
            std::vector<uint16_t> order;
            int n = rng() % objects.size();
            for (int i = 0; i < n; ++i) {
                list.push_back(&objects[rng() % objects.size()]);
                bounds.push_back({{unsigned(i), unsigned(rng()), 1, 2, 3}});
                order.push_back(i);
            }
            std::shuffle(order.begin(), order.end(), rng);
            auto actual = list;
            auto rows = bounds;
            auto permutation = order;
            for (int i = 0; i < 16; ++i) {
                Object* o = list.empty() || (rng() % 3 == 0)
                    ? &objects[rng() % objects.size()] : list[rng() % list.size()];
                unsigned kind = rng() % 7 ? o->GetType() : o->GetType() ^ 1;
                bool removed = path == 0 ? RemoveObjFromList(o, &list)
                    : path == 1 ? RemoveDerivedObjFromList(kind, o, &list)
                    : path == 2 ? RemoveDerivedObjFromList(kind, o, &list, &bounds)
                    : RemoveDerivedObjFromListAndIndex(kind, o, &list, &bounds, &order);
                bool result = (path == 0 || o->GetType() == kind)
                    && detach(o, &actual, path >= 2 ? &rows : nullptr,
                              path == 3 ? &permutation : nullptr);
                assert(removed == result && actual == list && rows == bounds && order == permutation);
            }
        }
    }
    // The original assumes a complete draw order. Exercise a partial order
    // separately rather than invoking vector::erase(end()) on it.
    SceneGraph::object_list list{&objects[0], &objects[1], &objects[2]};
    std::vector<Row> bounds(3);
    std::vector<uint16_t> order{2, 0};
    bool removed = detach(list[1], &list, &bounds, &order);
    assert(removed && list[1] == &objects[2] && order == std::vector<uint16_t>({1, 0}));
    std::puts("131072 stable scene removals and partial draw order passed");
}
