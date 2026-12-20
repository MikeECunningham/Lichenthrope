// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
// Test-only caller. The reference implementation is extracted by mesh_cost.py.
#include <Graphics/halfedge.h>
#include <cstdint>
#include <random>
#include <algorithm>
#include <numeric>
#include <cmath>
#include "collapse.inc"

using Change = void (*)(void*,void*,void*);
using Collapse = void (*)(void*,void*);

namespace {
int index(const HalfEdge* edge) { return edge ? edge->id : -1; }
struct Operand {
    std::vector<HalfEdge> edges;
    HalfEdgeNodeHeap costs;
    explicit Operand(int n) : edges(n) {
        for (int i=0;i<n;++i) {
            auto& e=edges[i];
            e.id=i;
            e.valid=false;
            int tri=i-i%3;
            e.next=&edges[tri+(i+1)%3];
            e.prev=&edges[tri+(i+2)%3];
            e.twin=&edges[(i+n/2)%n];
        }
    }
    // Overdone inserts the new handle before erasing the old one.
    void price(int i,float err,bool first,Change insert,Change erase) {
        auto& e=edges[i];
        auto old=e.handle; e.valid=true;
        e.err=err;
        HalfEdgeNode node{&e};
        if (insert) {
            insert(&e.handle,&costs,&node);
            if (!first) {
                HalfEdgeNodeHeap::iterator unused;
                erase(&unused,&costs,&old);
            }
        } else {
            e.handle=costs.insert(node);
            if (!first) costs.erase(old);
        }
    }
    bool matches(const Operand& other) const {
        if (costs.size()!=other.costs.size()) return false;
        auto next=other.costs.begin();
        for (const auto& item : costs) {
            if (item.edge->id != next->edge->id || item.edge->err != next->edge->err) return false;
            ++next;
        }
        for (const auto& edge : edges) {
            auto& test=other.edges[edge.id];
            if (edge.valid!=test.valid || index(edge.twin)!=index(test.twin)) return false;
            if (edge.valid && (edge.handle->edge!=&edge || test.handle->edge!=&test)) return false;
        }
        return true;
    }
};
}
extern "C" unsigned compare_edges(Change insert,Change erase,Collapse collapse,unsigned seed) {
    std::mt19937 random(seed);
    const int n=6*(1+random()%25);
    std::vector<int> order(n);
    std::iota(order.begin(),order.end(),0);
    std::shuffle(order.begin(),order.end(),random);
    Operand native(n),rust(n);
    unsigned iteration=0;
    auto price=[&](int i,bool first) {
        int bucket=random()%8;
        float cost=bucket==0 ? -0.f : float(bucket-1)/4;
        native.price(i,cost,first,nullptr,nullptr);
        rust.price(i,cost,first,insert,erase);
        ++iteration;
        return native.matches(rust);
    };
    for (int i:order) if (!price(i,true)) return iteration;
    for (int i=0;i<2*n;++i) if (!price(random()%n,false)) return iteration;
    while (!native.costs.empty()) {
        auto i=native.costs.begin()->edge->id;
        CollapseHalfEdge(native.costs,&native.edges[i]);
        collapse(&rust.costs,&rust.edges[i]);
        ++iteration;
        if (!native.matches(rust)) return iteration;
    }
    return 0;
}
