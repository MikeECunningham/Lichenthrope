// Differential tests only. This file is never linked into the game.
#include <array>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <map>
#include <random>
#include <set>
#include <string>
#include <tuple>

extern "C" void* find(const void*, const void*, uint32_t);
extern "C" uint64_t count(const void*, const void*, uint32_t);
extern "C" bool stride(const void*, float*);
static size_t checks;
static std::mt19937 rng(44123);

template<class T, class K>
void check(const T& m, const K& key, uint32_t tag) {
    if (tag != 12) {
        auto expected = m.find(key);
        assert(::find(&m, &key, tag) == expected._M_node);
        ++checks;
    }
    if (tag <= 2 || tag == 4 || tag == 6 || tag == 7 || tag == 12) {
        assert(::count(&m, &key, tag) == m.count(key));
        ++checks;
    }
}
template<class K, class Make>
void maps(uint32_t tag, Make make) {
    std::map<K, std::string> table;
    std::set<K> members;
    for (int i = 0; i < 5000; ++i) {
        const K a = make(rng() % 809);
        const K b = make(rng() % 853);
        check(table, a, tag);
        check(members, b, tag);
        if (i % 4) {
            table[a] = "value";
            members.insert(b);
        } else {
            table.erase(a);
            members.erase(b);
        }
        check(table, a, tag);
        check(table, b, tag);
        check(members, a, tag);
        check(members, b, tag);
    }
}
std::string text(int i) {
    return std::string(i%28, static_cast<char>(i%227)) + std::to_string(i / 7) +
        std::string("\x00\xff", 2) + std::to_string(i % 7);
}
static void updates();
static void copies();
int main() {
    updates();
    copies();
    using S = std::string;
    using I = int32_t;
    using U = uint32_t;
    using Channel = std::tuple<I,I,S>;
    maps<I>(0, [](int i) {return i-400;});
    maps<U>(1, [](int i) {return U(i-405);});
    maps<uint8_t>(2, [](int i) {return uint8_t(i);});
    maps<uint64_t>(3, [](int i) {return uint64_t(i-128)*0x123412345678ULL;});
    maps<S>(4, text);
    maps<std::pair<I,I>>(6, [](int i) {return std::make_pair(i%17-8, i/17-8);});
    maps<std::pair<U,S>>(7, [](int i) {return std::make_pair(U(i%21-9), text(i/21));});
    maps<std::pair<S,I>>(8, [](int i) {return std::make_pair(text(i%37), i/37-4);});
    maps<std::pair<S,S>>(9, [](int i) {return std::make_pair(text(i%15), text(i/15));});
    maps<Channel>(10, [](int i) {return Channel(i%11-4, i%9-4, text(i/99));});
    maps<std::array<float,3>>(11, [](int i) {
        return std::array<float,3>{{(i%17-6)*0.25f, float(i%7), float(i/119)}};
    });
    // The stride rule reads by literal. A missing key is distinct from
    // a named zero and must never create an entry in a shared blend map.
    std::map<S, float> blend{{"direction", 1.0f}, {"velocity", 2.0f}};
    float ground = -7.0f;
    if (stride(&blend, &ground) || ground != -7.0f || blend.size() != 2) std::abort();
    for (const float speed : {0.0f, 2.25f, -0.5f}) {
        blend["ground_speed"] = speed;
        if (!stride(&blend, &ground) || ground != speed || blend.size() != 3) std::abort();
    }

    std::map<S, bool, std::less<>> strings;
    // Store owned strings, as in the game, and search with a non-owning
    // zero-terminated key. Exercise the set as well as the map above.
    std::set<S, std::less<>> paths;
    for (int i=0; i<500; ++i) strings.emplace(text(i),true);
    for (const auto& s: strings) paths.insert(s.first.c_str());
    for (int i=0; i<900; ++i) {
        const S sample = text(i);
        const char* c = sample.c_str();
        if (i%3) strings[c] = true;
        check(strings, c, 5);
        check(paths, c, 12);
    }
    std::printf("%zu ordered lookup results matched\n",checks);
}

#include "reference/tree_node.h"
#include <vector>
#include <algorithm>

extern "C" void* probe_access(const lc::TreeOps*,void*,void*);
extern "C" uint64_t remove_one(const lc::TreeOps*,void*,void*);
extern "C" void* erase(const lc::TreeOps*,void*,void*,void*);
extern "C" void clear(const lc::TreeOps*,void*);
extern "C" void swap_trees(void*,void*);
extern "C" bool place(const lc::TreeOps*,void*,void*,void*,bool);
extern "C" void* upper(void*,void*);

static std::vector<int> disposed;
struct Record {
    int i;
    std::string payload;
    Record():i(-1),payload(48,'x') {}
    explicit Record(int i):i(i),payload(text(i)) {}
    ~Record(){ disposed.push_back(i); }
};
using Table=std::map<int,Record>;
using Base=std::_Rb_tree_node_base;
using Node=std::_Rb_tree_node<Table::value_type>;
using Layout=lc::TreeLayout<Table>;

static bool same(Base* x, Base* y, Base* up) {
    if (!x || !y) return x==y;
    const auto& a=*static_cast<Node*>(x)->_M_valptr();
    const auto& b=*static_cast<Node*>(y)->_M_valptr();
    return a.first==b.first && a.second.i==b.second.i && a.second.payload==b.second.payload &&
        x->_M_color==y->_M_color && x->_M_parent==up &&
        same(x->_M_left,y->_M_left,x) && same(x->_M_right,y->_M_right,x);
}
static void validate(Table& a, Table& b) {
    auto* h=a.end()._M_node;
    auto* j=b.end()._M_node;
    assert(a.size()==b.size() && same(h->_M_parent,j->_M_parent,h));
    if (a.empty()) {
        assert(h->_M_left==h && h->_M_right==h);
    } else {
        assert(h->_M_left==Base::_S_minimum(h->_M_parent) && h->_M_right==Base::_S_maximum(h->_M_parent));
    }
}

static void updates() {
    Table m,ref,spare,other;
    const auto ops=Layout::access<const int&>();
    const auto emplace=Layout::get([](void* dst,void* a,void* b){
        ::new(dst) Table::value_type(*static_cast<int*>(a),*static_cast<int*>(b));
    });
    for(int i=0;i<160000;++i) {
        int k=int(rng()%729)-320;
        int op=int(rng()%313);
        auto check=[&](auto worker,auto reference){
            disposed.clear();
            worker();
            auto old=disposed;
            disposed.clear();
            reference();
            assert(disposed==old);
        };
        if(op<110) {
            auto* dst=static_cast<Record*>(::probe_access(&ops,&m,&k));
            dst->i=ref[k].i=i;
            assert(&m.find(k)->second==dst);
        } else if(op<164) {
            bool added=false;
            check([&]{added=::place(&emplace,&m,&k,&i,true);},
                  [&]{assert(ref.emplace(k,i).second==added);});
        } else if(op<255) {
            uint64_t n=0;
            check([&]{n=::remove_one(&ops,&m,&k);},[&]{assert(ref.erase(k)==n);});
        } else if(op<304 && !m.empty()) {
            auto a=m.lower_bound(k);
            if(a==m.end())a=m.begin();
            auto b=ref.find(a->first);
            auto next=std::next(a)._M_node;
            check([&]{assert(::erase(&ops,&m,a._M_node,nullptr)==next);},[&]{ref.erase(b);});
        } else if(op==304) {
            check([&]{::clear(&ops,&m);},[&]{ref.clear();});
        } else if(op<307) {
            ::swap_trees(&m,&spare);
            ref.swap(other);
            validate(spare,other);
        } else {
            int last=int(rng()%728)-320;
            if(last<k)std::swap(last,k);
            auto end=m.lower_bound(last)._M_node;
            check([&]{assert(::erase(&ops,&m,m.lower_bound(k)._M_node,end)==end);},
                  [&]{ref.erase(ref.lower_bound(k),ref.lower_bound(last));});
        }
        validate(m,ref);
        assert(::upper(&m,&k)==m.upper_bound(k)._M_node);
    }
    std::puts("160000 ordered mutations matched node links, colors and destruction order");
}

extern "C" void copy_tree(const lc::TreeOps*,void*,void*,uint32_t);
static void copies() {
    auto ops = Layout::copy();
    for(int i=0;i<20000;++i) {
        Table input,output;
        int src=(i%17) ? int(rng()%120) : 0;
        int dst=(i%7) ? int(rng()%120) : 0;
        for(int j=0;j<src;++j) input.emplace(rng()%302,j);
        for(int j=0;j<dst;++j) output.emplace(rng()%182,j+300);
        int op=i%6;
        if(op==0 || op==2)output.clear();
        Table a=input,b=output;
        disposed.clear();
        if(op>=4)copy_tree(&ops,&output,&output,op==4?1:3);
        else copy_tree(&ops,&output,&input,op);
        auto old=disposed;
        disposed.clear();
        if(op==4)b=*(&b);
        else if(op==5)b=std::move(*(&b));
        else if(op<2)b=a;
        else b=std::move(a);
        assert(disposed==old);
        validate(input,a);
        validate(output,b);
    }
    auto si=lc::TreeLayout<std::set<int>>::copy();
    std::initializer_list<int> numbers={-1,2,8,0,-3,7,8,-1,34};
    std::set<int> set;
    copy_tree(&si,&set,&numbers,4);
    assert(set==std::set<int>(numbers));
    using Map=std::map<std::string,unsigned>;
    auto mi=lc::TreeLayout<Map>::copy();
    std::initializer_list<Map::value_type> strings={{"x",1},{"z",3},{"x",4},{text(56),5}};
    Map map;
    copy_tree(&mi,&map,&strings,5);
    assert(map==Map(strings));
    disposed.clear();
    std::puts("20000 ordered copies, moves and assignments matched");
}
