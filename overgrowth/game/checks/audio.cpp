// Use the definitions from the pinned engine. Only the constructors that
// query the asset manager and timer are replaced, with deterministic inputs.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <string>
#include <utility>
#include <new>
using vec3 = float[3];
struct SoundGroup {};
struct pcg32_random_t;
#include "play.h"
SoundPlayInfo::SoundPlayInfo() : position{}, occlusion_position{}, pitch(1), volume(1),
    volume_mult(1), max_gain(1), max_distance(0), looping(false), flags(0),
    priority(3), created_by_id(-1), play_past_tick(0) {filter_info.type=_simple_filter;}
SoundGroupPlayInfo::SoundGroupPlayInfo(const SoundGroup&, const vec3&) :
    position{}, occlusion_position{}, gain(1), max_gain(1), volume_mult(1),
    pitch_shift(0), previous_sound_id(-1), created_by_id(-1), flags(0),
    priority(3), volume(1), max_distance(0), play_past_tick(0), num_variants(0) {
    filter_info.type=_simple_filter;
}
extern "C" void* operation(size_t);
extern "C" void inspect_clip(const SoundPlayInfo*, void*, void(*)(void*, void*));
extern "C" void inspect_group(const SoundGroupPlayInfo*, void*, void(*)(void*, void*));
static std::string label(unsigned i) {
    static const unsigned lengths[]={0,1,7,14,15,16,17,31,32,97,261};
    std::string v(lengths[i%11],char(i));
    if(v.size()>2) v[v.size()/2]=0;
    return v;
}
static void same(const FilterInfo& a, const FilterInfo& b) {
    assert(a.path==b.path && a.type==b.type && a.wet==b.wet);
    assert(a.path.data()!=b.path.data());
}
static void same(const SoundPlayInfo& a, const SoundPlayInfo& b) {
    assert(a.path==b.path && a.path.data()!=b.path.data());
    assert(a.position[1]==b.position[1] && a.priority==b.priority);
    assert(a.play_past_tick==b.play_past_tick && a.created_by_id==b.created_by_id);
    same(a.filter_info,b.filter_info);
}
extern "C" void sound_play(void* sound, void* handle, void* moved) {
    auto& arg=*static_cast<SoundPlayInfo*>(moved);
    same(arg,*static_cast<SoundPlayInfo*>(sound));
    auto& caller=*static_cast<SoundPlayInfo*>(handle);
    assert(caller.path.empty() && caller.filter_info.path.empty());
    arg.path=label(31);
}
int main() {
    static_assert(sizeof(SoundPlayInfo)==136 && sizeof(SoundGroupPlayInfo)==208, "descriptor layout");
    auto copy=(void(*)(void*,void*))operation(0);
    auto assign=(void*(*)(void*,void*))operation(1);
    auto clear=(void(*)(void*))operation(2);
    auto send=(void(*)(void*,void*,void*))operation(3);
    auto filter=(void*(*)(void*,void*))operation(4);
    SoundPlayInfo a,b;
    SoundGroupPlayInfo c(SoundGroup{},vec3{});
    for(unsigned i=0;i<65536;++i){
        a.position[1]=float(i); a.priority=i%5; a.play_past_tick=i*41; a.created_by_id=i;
        a.path=label(i); a.filter_info.path=label(i/11);
        a.filter_info.wet=0.25f*(i%5);
        a.filter_info.type=FilterType(i%2);
        SoundPlayInfo ref=a;
        alignas(SoundPlayInfo) unsigned char local[sizeof(SoundPlayInfo)];
        auto check=[&](SoundPlayInfo* p){
            copy(local,p);
            assert(assign(p,p)==p && assign(&b,p)==&b);
            same(*p,ref);
        };
        inspect_clip(&a,&check,[](void* ctx,void* p){
            (*static_cast<decltype(check)*>(ctx))(static_cast<SoundPlayInfo*>(p));
        });
        same(b,ref);
        same(*(SoundPlayInfo*)local,ref);
        send(&ref,local,local);
        clear(local);
        c.path=label(i*7); c.previous_sound_id=i;
        c.specific_path=label(i/5); c.sound_base_path=label(i/31); c.num_variants=i%8;
        assert(filter(&c.filter_info,&a.filter_info)==&c.filter_info);
        SoundGroupPlayInfo original=c;
        auto check_group=[&](SoundGroupPlayInfo* d){
            c.path.clear(); c.specific_path.clear(); c.sound_base_path.clear(); c.filter_info.path.clear();
            assert(original.path==d->path && original.previous_sound_id==d->previous_sound_id);
            assert(original.specific_path==d->specific_path && original.sound_base_path==d->sound_base_path);
            assert(original.num_variants==d->num_variants);
            same(original.filter_info,d->filter_info);
        };
        inspect_group(&c,&check_group,[](void* ctx,void* p){
            (*static_cast<decltype(check_group)*>(ctx))(static_cast<SoundGroupPlayInfo*>(p));
        });
    }
    std::puts("65536 queued, copied and moved sound and group descriptions matched");
}
