// SPDX-License-Identifier: Apache-2.0
#include <algorithm>
#include <cassert>
#include <cstdio>
#include <string>
#include <utility>
#include <vector>
#include <Utility/flat_hash_map.hpp>

using GLfloat = float;
struct vec2 { float v[2]; };
struct vec3 { float v[3]; };
struct mat4 { float v[16]; };
#include "patch.h"
#include "../abi/flat_storage.h"

DOPatch::DOPatch() : calculated(false), sphere_center{}, sphere_radius(0) {}
TriInt::TriInt(int x,int y,int z): val{x,y,z} {}
bool TriInt::operator==(const TriInt& r) const {
    return std::equal(val,val+3,r.val);
}
bool CalculatedPatch::operator==(const CalculatedPatch& r) const { return coords == r.coords; }

extern "C" void compare(void*,unsigned,void**,size_t,bool);
extern "C" void* query(void*,unsigned,const void*);
static unsigned probes;
template<class Map,class K>
void lookup(Map& map,unsigned tag,const K& key) {
    auto native = map.find(key);
    assert(query(&map,tag,&key)==native.current);
    ++probes;
}
template<class Map>
void visit(Map& map,unsigned tag,bool clear) {
    static_assert(sizeof(Map)==32);
    std::vector<void*> addresses;
    for(auto& x: map) addresses.push_back((void*)&x);
    compare(&map,tag,addresses.data(),addresses.size(),clear);
    if(clear) assert(map.empty() && map.begin()==map.end());
}

using Bones = ska::flat_hash_map<std::string,SimpleIKBone>;
using Labels = ska::flat_hash_map<std::string,int>;
using Patches = ska::flat_hash_map<TriInt,DOPatch>;
using Timed = ska::flat_hash_set<CalculatedPatch>;
using Numbers = ska::flat_hash_map<int,int>;
using Samples = ska::flat_hash_map<int,std::vector<float>>;
using Mods = ska::flat_hash_map<void*,bool>;
static void reads() {
    static_assert(sizeof(TriInt)==12 && sizeof(DOPatch)==264);
    Bones bones;
    Labels labels;
    Patches patches;
    Timed timed;
    Numbers numbers;
    Samples samples;
    Mods mods;
    int objects[401];
    for(int i=0;i<40000;++i) {
        int j = ((i*281)%401)-200;
        TriInt k(j, -13*j, int(18183403u*j));
        CalculatedPatch c{k, j*.125f};
        auto name = std::string((i%8)*6,'x') + '\0' + std::to_string(j);
        void* m = &objects[j+200];
        for(int phase=0;phase<2;++phase) {
            if(phase) {
                bones[name]={j,j+2};
                labels[name]=j;
                patches[k].verts.emplace_back();
                timed.insert(c);
                numbers[j]=j;
                samples[j].push_back(c.last_used_time);
                mods[m]=j<0;
            }
            lookup(bones,0,name);
            lookup(labels,1,name);
            lookup(patches,2,k);
            lookup(timed,3,c);
            lookup(numbers,4,j);
            lookup(samples,5,j);
            lookup(mods,6,m);
            if(i%27==0) {
                bool reset=phase && i%513==0;
                visit(bones,0,reset);
                visit(labels,1,reset);
                visit(patches,2,reset);
                visit(timed,3,reset);
                visit(numbers,4,reset);
                visit(samples,5,reset);
                visit(mods,6,reset);
            }
        }
    }
    printf("Matched %u flat table probes, iterator addresses and clears\n",probes);
}
#include <cstring>
extern "C" void* value(void*, unsigned, void*, bool);
extern "C" void update(void*, void*, void*, unsigned);
template<class Map,class Iter>
size_t index_of(Map& map,Iter it) {
    decltype(it.current) base;
    std::memcpy(&base, &map, sizeof(base));
    return it.current-base;
}
static size_t positions;
template<class Map,class Check>
void same(Map& a,Map& b,Check check) {
    assert(a.size()==b.size());
    assert(a.bucket_count()==b.bucket_count());
    auto x=a.begin(),y=b.begin();
    for(;x!=a.end();++x,++y){
        ++positions;
        assert(y!=b.end());
        assert(index_of(a,x)==index_of(b,y));
        assert(x.current->distance_from_desired==y.current->distance_from_desired);
        check(*x,*y);
    }
    assert(y==b.end());
}

static unsigned state = 17345;
unsigned draw() {
    state ^= state << 13;
    state ^= state >> 17;
    return state ^= state << 5;
}
extern "C" void reset_rig(void*);
extern "C" void clone_bones(void*,void*);
static void copies() {
    Bones native,port,source;
    for (int i=0;i<500;++i) {
        if (i%3==0) source.clear();
        else {
            source.reserve(i%5 ? 0 : 400);
            for (int j=0;j<i%88;++j)
                source[std::string(3*j,'a')+std::to_string(i)]={j,i};
        }
        native=source;
        clone_bones(&port,&source);
        clone_bones(&port,&port);
        source["separate"]={-3,-6};
        same(native,port,[](auto& l,auto& r){
            assert(l.first==r.first && l.second.bone_id==r.second.bone_id);
            assert(l.second.chain_length==r.second.chain_length);
        });
        native["after"]={3,6};
        port["after"]={3,6};
        assert(native.size()==port.size());
        if (i%4==1) {
            native= Bones();
            reset_rig(&port);
            reset_rig(&port);
            assert(port.empty() && port.bucket_count()==native.bucket_count());
            assert(port.max_load_factor()==native.max_load_factor());
            native["left_leg"]={1,3};
            port["left_leg"]={1,3};
            assert(port.bucket_count()==native.bucket_count());
        }
    }
}
static void writes() {
    Bones a,b;
    Labels c,d;
    Patches e,f;
    Timed g,h;
    Numbers m,n;
    Samples x,y;
    Mods p,q;
    int objects[128];
    for(int i=0;i<24000;++i) {
        int j = int(draw()%179)-90;
        auto name = std::string(draw()%5*10,'q')+'\0'+std::to_string(j);
        auto copy = name;
        bool take = draw()%2;
        auto& first = take ? a[std::move(copy)] : a[copy];
        auto& second = *static_cast<SimpleIKBone*>(value(&b,0,&name,take));
        assert(copy==name);
        assert(first.bone_id==second.bone_id && first.chain_length==second.chain_length);
        first=second={j,i};
        auto edge = take ? std::to_string(j) : copy;
        auto edge2 = edge;
        auto& left = take ? c[std::move(edge)] : c[edge];
        auto& right = *static_cast<int*>(value(&d,1,&edge2,take));
        assert(edge==edge2 && left==right);
        left=right=i;
        auto& na = m[j]; auto& nb = *static_cast<int*>(value(&n,4,&j,false));
        assert(na==nb); na=nb=i;
        auto& xa = x[j]; auto& xb = *static_cast<std::vector<float>*>(value(&y,5,&j,false));
        assert(xa==xb);
        xa.push_back(j); xb.push_back(j);
        TriInt k(j,-j*71,int(1834575u*j));
        auto& ea = e[k]; auto& eb = *static_cast<DOPatch*>(value(&f,2,&k,false));
        assert(ea.tris==eb.tris && ea.calculated==eb.calculated);
        ea.tris.push_back(i); eb.tris.push_back(i);
        ea.calculated=eb.calculated=true;
        ea.sphere_radius=eb.sphere_radius=i;
        CalculatedPatch patch{k,j*.5f};
        auto ga=g.insert(patch);
        std::pair<Timed::iterator,bool> ha;
        update(&ha,&h,&patch,0);
        assert(ga.second==ha.second && index_of(g,ga.first)==index_of(h,ha.first));
        if(i%5==4){
            auto native=g.erase(ga.first);
            Timed::iterator rust;
            update(&rust,&h,&ha.first,1);
            assert(index_of(g,Timed::iterator{native.it})==index_of(h,rust));
        }
        std::pair<void*,bool> pair {&objects[draw()%128],bool(draw()%2)};
        auto pa=p.insert(p.end(),pair);
        Mods::iterator qa;
        update(&qa,&q,&pair,2);
        assert(*pa==*qa && index_of(p,pa)==index_of(q,qa));
        if(i%31==0) {
            same(a,b,[](auto& l,auto& r){
                assert(l.first==r.first && l.second.bone_id==r.second.bone_id);
                assert(l.second.chain_length==r.second.chain_length);
            });
            auto equal=[](auto& l,auto& r){assert(l==r);};
            same(c,d,equal); same(m,n,equal); same(p,q,equal); same(x,y,equal);
            same(e,f,[](auto& l,auto& r){
                assert(l.first==r.first && l.second.tris==r.second.tris);
                assert(l.second.sphere_radius==r.second.sphere_radius);
            });
            same(g,h,[](auto& l,auto& r){assert(l==r && l.last_used_time==r.last_used_time);});
        }
        if(i%800==799) {
            a=Bones(); b=Bones(); c=Labels(); d=Labels();
            e=Patches(); f=Patches(); g=Timed(); h=Timed();
            m=Numbers(); n=Numbers(); x=Samples(); y=Samples(); p=Mods(); q=Mods();
        }
    }
    printf("Matched %zu bucket positions and values across swaps, grows and erases\n",positions);
}
int main() {
    reads();
    copies();
    writes();
}
