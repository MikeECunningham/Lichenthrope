// Link the reference game instead of the Rust game crate for this comparison only.
// Wolfire Games LLC, Apache-2.0. Bind native handles and local C++ lifetimes.
#include <Main/engine.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Main/scenegraph.h>
#include <Sound/soundplayinfo.h>
#include <Sound/threaded_sound_wrapper.h>
#include <Online/online.h>
#include <new>

static_assert(sizeof(SoundPlayInfo)==136 && offsetof(SoundPlayInfo,path)==48 &&
              offsetof(SoundPlayInfo,filter_info)==88 && offsetof(SoundPlayInfo,play_past_tick)==128,
              "playback::Sound");
static_assert(sizeof(SoundGroupPlayInfo)==208 && SoundFlags::kRelative==2,"playback::Group");
extern "C" {
ThreadedSound* lich_mixer(){return Engine::Instance()->GetSound();}
void lich_sync_sound_group(void*,void*,const void*);
void lich_with_group(const std::string* name,const vec3* pos,const void* data,
                     void (*play)(const void*,SoundGroupPlayInfo*)){
    SoundGroupRef group;
    lich_sync_sound_group(&group,Engine::Instance()->GetAssetManager(),name);
    if (!group.valid()) return;
    SoundGroupPlayInfo info(*group,*pos);
    play(data,&info);
}
void lich_with_clip(const std::string* name,const void* data,
                    void (*play)(const void*,SoundPlayInfo*)){
    SoundPlayInfo info;
    info.path=*name;
    play(data,&info);
}
void lich_play_clip(ThreadedSound* mixer,unsigned long handle,const SoundPlayInfo* info) {
    mixer->Play(handle,*info);
}
Object* lich_sound_object(int id, bool item) {
    auto* graph=Engine::Instance()->GetSceneGraph();
    Object* obj=graph?graph->GetObjectFromID(id):nullptr;
    return obj && obj->GetType()==(item?_item_object:_movement_object)?obj:nullptr;
}
bool lich_proxy(MovementObject* actor){return actor->network_proxy;}
void lich_material_sound(MovementObject* actor,const std::string* name,const vec3* pos,float gain){
    actor->PlayNetworkMaterialEvent(*name,*pos,gain);
}
void lich_group_voice(MovementObject* actor,const std::string* path,float delay){
    actor->PlaySoundGroupVoice(*path,delay);
}
}
