#pragma once
#include <Physics/bulletworld.h>
#include <type_traits>
#include <utility>

// Build-time type contracts. The exported arrays contain two integers per
// member. There is no executable scene visitor or container callback here.
struct LichMember { size_t offset, width; };

template<class T> constexpr size_t ck_scalar() {
    static_assert(std::is_arithmetic<T>::value || std::is_enum<T>::value ||
        std::is_same<T,vec3>::value || std::is_same<T,vec4>::value ||
        std::is_same<T,mat4>::value || std::is_same<T,quaternion>::value ||
        std::is_same<T,btVector3>::value || std::is_same<T,btTransform>::value ||
        std::is_same<T,btMatrix3x3>::value || std::is_same<T,BoneTransform>::value,
        "unexpected checkpoint field");
    return sizeof(T);
}
template<class T, class Expected> constexpr size_t ck_expect() {
    static_assert(std::is_same<T, Expected>::value, "checkpoint member type changed");
    return sizeof(T);
}
template<class T> constexpr size_t ck_pointer() {
    static_assert(std::is_pointer<T>::value, "expected pointer");
    return sizeof(T);
}
template<class T> constexpr size_t ck_unique() {
    static_assert(sizeof(T)==sizeof(void*) &&
                  std::is_same<T,std::unique_ptr<typename T::element_type>>::value,
                  "expected default unique pointer");
    return sizeof(T);
}
template<class V, class T> constexpr size_t ck_vector() {
    static_assert(sizeof(V)==3*sizeof(void*) && std::is_same<V,std::vector<T>>::value &&
                  !std::is_same<T,bool>::value,"unexpected checkpoint vector");
    return sizeof(T);
}
template<class V> constexpr size_t ck_flat() {
    using T=typename V::value_type;
    static_assert(std::is_arithmetic<T>::value || std::is_enum<T>::value ||
        std::is_same<T,vec3>::value || std::is_same<T,vec4>::value ||
        std::is_same<T,mat4>::value || std::is_same<T,quaternion>::value ||
        std::is_same<T,BoneTransform>::value,"checkpoint vector needs a visitor");
    return ck_vector<V,T>();
}

static_assert(sizeof(SoftIKBone)==104 && offsetof(SoftIKBone,bone_label)==0 &&
    offsetof(SoftIKBone,position)==32 && offsetof(SoftIKBone,velocity)==44 &&
    offsetof(SoftIKBone,wind)==56 && offsetof(SoftIKBone,joint_strength)==60 &&
    offsetof(SoftIKBone,blend)==64 && offsetof(SoftIKBone,default_blend)==68 &&
    offsetof(SoftIKBone,angular_damping)==72 && offsetof(SoftIKBone,extra)==80 &&
    std::is_same<decltype(SoftIKBone::extra),std::vector<int>>::value,"secondary motion");
static_assert(std::is_trivially_copyable<TimedSlowMotionLayer>::value,"clock data");
using Revival = Online::PendingRevive;
using Vitals = Online::SavedVitals;
static_assert(std::is_trivially_destructible<Revival>::value && sizeof(Revival)==64 &&
    offsetof(Revival,id)==0 && offsetof(Revival,pos)==4 && offsetof(Revival,facing)==16 &&
    offsetof(Revival,queued_ms)==32 && offsetof(Revival,course_anchor)==40 &&
    offsetof(Revival,vitals)==44 && sizeof(Vitals)==16 && offsetof(Vitals,knocked_out)==0 &&
    offsetof(Vitals,temp_health)==4 && offsetof(Vitals,blood_health)==8 &&
    offsetof(Vitals,permanent_health)==12,"revive record");
static_assert(_max_animated_items==4,"animation slot count changed");
static_assert(sizeof(WeapAnimInfo)==104 && offsetof(WeapAnimInfo,relative_id)==0 &&
    offsetof(WeapAnimInfo,relative_weight)==4 && offsetof(WeapAnimInfo,weight)==8 &&
    offsetof(WeapAnimInfo,bone_transform)==12 && offsetof(WeapAnimInfo,matrix)==40,"weapon poses");
using CutsceneLayout = Online::CutscenePlayerState;
static_assert(sizeof(CutsceneLayout)==56 && offsetof(CutsceneLayout,visible)==0 &&
    offsetof(CutsceneLayout,dialogue_control)==1 && offsetof(CutsceneLayout,hold)==2 &&
    offsetof(CutsceneLayout,position)==4 && offsetof(CutsceneLayout,dialogue_position)==16 &&
    offsetof(CutsceneLayout,dialogue_rotation)==28 && offsetof(CutsceneLayout,bones)==32 &&
    std::is_same<decltype(CutsceneLayout::bones),std::vector<mat4>>::value,"cutscene state");
using GroundCache = std::unordered_map<int,vec3>;
static_assert(sizeof(GroundCache)==56 && offsetof(GroundCache::value_type,second)==4 &&
    sizeof(std::__detail::_Hash_node<GroundCache::value_type,false>)==24,"co-op positions");

#include "checkpoint_views.h"
