// Test-only. The driver supplies the original definitions of AnimOutput,
// WeapAnimInfo, ShapeKeyBlend and StatusKeyBlend.
#include <Graphics/ikbone.h>
#include <cstring>
#include <map>
#include <new>
#include <random>
#include <string>
#include <vector>
using std::map;
using std::string;
using std::vector;
#include "values.inc"
static_assert(sizeof(AnimOutput)==376 && alignof(AnimOutput)==8);

#define API extern "C" __attribute__((visibility("default")))
static void fill(AnimOutput& row, unsigned seed) {
    row.rotation = row.delta_rotation = 0;
    if (!seed) return;
    std::mt19937 random(seed);
    auto number=[&](){return (int(random()%20000)-10000)/128.f;};
    auto vector3=[&](vec3& v){for(int i=0;i<3;++i) v[i]=number();};
    auto bone=[&](BoneTransform& v) {
        for(int i=0;i<4;++i) v.rotation[i]=number();
        vector3(v.origin);
    };
    auto label=[&](){
        string s(random()%46, 'a'+random()%18);
        if(s.size()>10) s[10]=0;
        return s;
    };
    auto channel=[&](auto& ch, auto set) {
        ch.resize(random()%15);
        for(auto& v:ch) set(v);
    };
    auto key=[&](auto& k){k.label=label();k.weight=number();k.weight_weight=number();};
    auto weight=[&](float& v){v=number();};
    channel(row.weapon_matrices,bone);
    channel(row.weapon_weight_weights,weight);
    channel(row.weapon_weights,weight);
    channel(row.weapon_relative_weights,weight);
    channel(row.weapon_relative_ids,[&](int& i){i=int(random()%30)-1;});
    channel(row.matrices,bone);
    channel(row.physics_weights,weight);
    channel(row.ik_bones,[&](BlendedBonePath& p){
        channel(p.ik_bone.bone_path,[&](int& i){i=random()%250;});
        p.ik_bone.label=label();
        p.weight=number();
        bone(p.transform);
        bone(p.unmodified_transform);
    });
    channel(row.shape_keys,key);
    channel(row.status_keys,key);
    row.old_path=label();
    vector3(row.center_offset);
    row.rotation=number();
    for(unsigned n=random()%16; n>0; --n) {
        auto& v=row.weap_anim_info_map[int(random()%29)-13];
        v.relative_id=int(random()%17)-1;
        v.relative_weight=number();
        v.weight=number();
        bone(v.bone_transform);
        for(int i=0;i<16;++i) v.matrix[i]=number();
    }
    channel(row.unmodified_matrices,bone);
    vector3(row.delta_offset);
    row.delta_rotation=number();
}

template<class T> static bool raw(const T& a,const T& b) {
    return !std::memcmp(&a,&b,sizeof(T));
}
template<class T> static bool same(const vector<T>& a,const vector<T>& b) {
    return a.size()==b.size() && (a.empty() || !std::memcmp(a.data(),b.data(),a.size()*sizeof(T)));
}
template<class T> static bool labels(const vector<T>& a,const vector<T>& b) {
    if(a.size()!=b.size()) return false;
    for(size_t i=0;i<a.size();++i)
        if(a[i].label!=b[i].label || a[i].weight!=b[i].weight ||
           a[i].weight_weight!=b[i].weight_weight) return false;
    return true;
}
static bool paths(const vector<BlendedBonePath>& a,const vector<BlendedBonePath>& b) {
    if(a.size()!=b.size()) return false;
    for(size_t i=0;i<a.size();++i) {
        const auto& x=a[i]; const auto& y=b[i];
        if(x.weight!=y.weight || x.ik_bone.label!=y.ik_bone.label ||
           x.ik_bone.bone_path!=y.ik_bone.bone_path || !raw(x.transform,y.transform) ||
           !raw(x.unmodified_transform,y.unmodified_transform)) return false;
    }
    return true;
}
API void sample_init(AnimOutput* p,unsigned seed) {
    fill(*::new(p) AnimOutput(),seed);
}
API void sample_drop(AnimOutput* p) {p->~AnimOutput();}
API unsigned sample_read(const AnimOutput& a,unsigned seed) {
    AnimOutput original;
    fill(original,seed);
    // Also read the result through the native copy and move operators.
    auto temp=original;
    AnimOutput b=std::move(temp);
    if(!same(a.weapon_matrices,b.weapon_matrices)||a.weapon_weights!=b.weapon_weights||
       a.weapon_weight_weights!=b.weapon_weight_weights||
       a.weapon_relative_weights!=b.weapon_relative_weights||a.weapon_relative_ids!=b.weapon_relative_ids) return 1;
    if(!same(a.matrices,b.matrices)||a.physics_weights!=b.physics_weights) return 2;
    if(!paths(a.ik_bones,b.ik_bones)) return 3;
    if(!labels(a.shape_keys,b.shape_keys)||!labels(a.status_keys,b.status_keys)) return 4;
    if(a.old_path!=b.old_path || !raw(a.center_offset,b.center_offset) || a.rotation!=b.rotation) return 5;
    if(a.weap_anim_info_map.size()!=b.weap_anim_info_map.size()) return 6;
    for(auto& [id,row]:b.weap_anim_info_map) {
        auto it=a.weap_anim_info_map.find(id);
        if(it==a.weap_anim_info_map.end() || !raw(it->second,row)) return 7;
    }
    if(!same(a.unmodified_matrices,b.unmodified_matrices)) return 8;
    if(!raw(a.delta_offset,b.delta_offset) || a.delta_rotation!=b.delta_rotation) return 9;
    AnimOutput check;
    check=a;
    return paths(check.ik_bones,b.ik_bones)?0:10;
}
