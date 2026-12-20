// Link the reference game instead of the Rust game crate for this comparison only.
// Copyright 2022 Wolfire Games LLC, Overgrowth Online contributors. Apache-2.0.
// Nontrivial C++ values, containers, editor and graphics interface.
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>
#include <Online/online.h>
#include <Objects/envobject.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Objects/riggedobject.h>
extern Timer game_timer;
static_assert(_env_object==20 && _movement_object==21 && _item_object==32,
              "wire entity type IDs");
static_assert(sizeof(mat4)==64 && sizeof(quaternion)==16,"transform ABI");
static_assert(sizeof(MorphTargetStateStorage)==48 && offsetof(MorphTargetStateStorage,name)==16,"morph layout");
extern "C" {
float lich_network_time(){return game_timer.GetWallTime();}
int lich_world_id(Object* obj){return obj->GetID();}
bool lich_host_started(Online* net){return net->host_started_level;}
void lich_env_matrix(EnvObject* obj,float* out){auto m=obj->GetTransform(); std::memcpy(out,m.entries,64);}
void lich_item_matrix(ItemObject* obj,float* out){auto m=obj->GetNetworkTransform();std::memcpy(out,m.entries,64);}
void lich_env_queue(EnvObject* obj,const OnlineMessageRef* msg){obj->incoming_online_env_update.push_back(*msg);}
void lich_item_pose(ItemObject* obj,float time,const float* entries){
    mat4 m; std::memcpy(m.entries,entries,64);
    obj->ReceiveNetworkTransform(time,m);
}
void lich_queue_morph(MovementObject* actor,const char* name,float display,float modifier){
    MorphTargetStateStorage m{};
    m.disp_weight=display;
    m.mod_weight=modifier;
    m.name=name;
    actor->rigged_object()->incoming_network_morphs[m.name]=m;
}
size_t lich_palette_count(MovementObject* actor){return actor->GetPalette()->size();}
void lich_paint_avatar(MovementObject* actor,size_t channel,const vec3* color){
    OGPalette palette(*actor->GetPalette());
    palette.at(channel).color=*color;
    actor->ApplyPalette(palette,true);
}
void lich_edit_pose(Object* obj,const vec3* pos,const vec3* scale,const quaternion* q){
    obj->SetTranslation(*pos);
    obj->SetRotation(*q);
    obj->SetScale(*scale);
}
void lich_env_bounds(EnvObject* obj){obj->UpdateBoundingSphere();obj->UpdatePhysicsTransform();}
Object* lich_parent(Object* obj){return obj->parent;}
void lich_note_preview(Online* net,int id){net->edit_sync.NotePreview(id);}
bool lich_create_entity(SceneGraph* graph,const std::string* path,const vec3* pos,int id,bool stripped){
    return graph->map_editor->CreateObjectFromHost(*path,*pos,id,stripped);
}
void lich_sync_physics(ItemObject* obj){obj->SetPhysicsTransform(obj->GetPhysicsTransform());}
}
