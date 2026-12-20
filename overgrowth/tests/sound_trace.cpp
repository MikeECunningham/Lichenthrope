#include <Online/Message/edit_messages.h>
#include <Online/Message/pcs_file_transfer_metadata_message.h>
#include <Online/Message/pcs_session_parameters_message.h>
#include <Online/Message/pcs_client_parameters_message.h>
#include <Online/Message/set_player_state.h>
#include <Online/Message/cut_line.h>
#include <Online/Message/angelscript_object_data.h>
#include <Online/Message/angelscript_data.h>
#include <Online/Message/sp_union_message.h>
#include <Online/Message/sp_string_message.h>
#include <Online/Message/sp_rename_message.h>
#include <Online/Message/sp_remove_message.h>
#include <Online/Message/env_object_update.h>
#include <Online/Message/item_update.h>
#include <Online/Message/morph_target_update.h>
#include <Online/Message/editor_transform_change.h>
#include <Online/Message/set_avatar_palette.h>
#include <Online/Message/create_entity.h>
#include <Online/Message/audio_play_group_priority_message.h>
#include <Online/Message/audio_play_sound_group_gain_message.h>
#include <Online/Message/audio_play_sound_group_message.h>
#include <Online/Message/audio_play_sound_group_relative_gain_message.h>
#include <Online/Message/audio_play_sound_group_relative_message.h>
#include <Online/Message/audio_play_sound_group_voice_message.h>
#include <Online/Message/audio_play_sound_impact_item_message.h>
#include <Online/Message/audio_play_sound_location_message.h>
#include <Online/Message/audio_play_sound_loop_at_location_message.h>
#include <Online/Message/audio_play_sound_loop_message.h>
#include <Online/Message/audio_play_sound_message.h>
#include <Online/Message/whoosh_sound_message.h>
#include <Online/Message/material_sound_event.h>
#include <Online/Message/test_message.h>
#include <Online/Message/chat_entry_message.h>
#include <Online/Message/send_level_message.h>
#include <Online/Message/remove_player_state.h>
#include <Online/Message/remove_object.h>
#include <Online/Message/set_object_enabled_message.h>
#include <Online/Message/script_message.h>
#include <Online/Message/campaign_scale.h>
#include <Online/Message/pcs_build_version_request_message.h>
#include <Online/Message/pcs_build_version_message.h>
#include <Online/Message/pcs_loading_completed_message.h>
#include <Sound/soundplayinfo.h>
#include <cassert>
#include <cstdio>
#include <cstring>

extern "C" float __wrap__ZNK10SoundGroup14GetMaxDistanceEv(const void*){return 75.25f;}
extern "C" int __wrap__ZNK10SoundGroup14GetNumVariantsEv(const void*){return 8;}
extern "C" float __wrap__ZNK10SoundGroup8GetDelayEv(const void*){return 5.7f;}
extern "C" float __wrap__ZNK10SoundGroup9GetVolumeEv(const void*){return 0.35f;}
extern "C" unsigned __wrap__Z15SDL_TS_GetTicksv(){return 0xfffff001u;}

template<class T> static void emit(const T& v){assert(fwrite(&v,1,sizeof(v),stdout)==sizeof(v));}
static void blob(binn* b){
    int len=binn_size(b);
    emit(len);
    assert(fwrite(binn_ptr(b),1,len,stdout)==(size_t)len);
}
template<class T> static void packet(T&& src){
    emit(src.reliable_delivery);
    emit(src.cat);
    binn* b=T::Serialize(&src);
    blob(b);
    alignas(T) unsigned char storage[sizeof(T)]{};
    void* obj=T::Construct(storage);
    assert(obj==storage);
    T::Deserialize(obj,b);
    binn* b2=T::Serialize(obj);
    blob(b2);
    binn_free(b2);
    T::Destroy(obj);
    binn_free(b);
}
extern "C" int __wrap_main(int,char**){
    using namespace OnlineMessages;
    puts("\nBEGIN TRACE");
    for(int i=0;i<360;++i){
        std::string path=(i%3==0?"Data/Sounds/stone/slab":"s")+std::to_string(i);
        if(i%9==0)path+=std::string(212,'r');
        const vec3 p(i*1.23f,-i*5.76f,i-42.0f);
        const vec3 n(p[1],p[0],p[2]-1.0f);
        const float g=i*0.077f;
        packet(AudioPlayGroupPriorityMessage(path,p,i-5));
        packet(AudioPlaySoundGroupGainMessage(path,p,g));
        packet(AudioPlaySoundGroupMessage(path,p));
        packet(AudioPlaySoundGroupRelativeGainMessage(path,g));
        packet(AudioPlaySoundGroupRelativeMessage(path));
        packet(AudioPlaySoundGroupVoiceMessage(path,i-1,g));
        packet(AudioPlaySoundImpactItemMessage(i+1,p,n,g));
        packet(AudioPlaySoundLocationMessage(path,p));
        packet(AudioPlaySoundLoopAtLocationMessage(path,g,p));
        packet(AudioPlaySoundLoopMessage(path,g));
        packet(AudioPlaySoundMessage(path));
        packet(WhooshSoundMessage(g,1.0f-g));
        packet(MaterialSoundEvent(i-1,path,p,g));

        packet(TestMessage(path));
        packet(ChatEntryMessage(path));
        packet(SendLevelMessage(path));
        packet(RemovePlayerState(i*19));
        packet(RemoveObject(i-7,EntityType(i%12)));
        packet(SetObjectEnabledMessage(i*23, (i%3)==0));
        packet(ScriptMessage(i-1,i+11,path,path+" text"));
        packet(CampaignScale(i-1,g,1.3f-g,-g,g*8,i%7-1,1.75f,(uint8_t)i));
        packet(PCSBuildVersionRequestMessage());
        packet(PCSBuildVersionMessage(i*3,path));
        packet(PCSLoadingCompletedMessage());
        packet(EnvObjectUpdate());
        packet(ItemUpdate());
        MorphTargetStateStorage target{};
        target.name=path.substr(0,126);
        target.mod_weight=g;
        target.disp_weight=-g;
        packet(MorphTargetUpdate(i-42,target));
        packet(EditorTransformChange(i,p,n,quaternion(i,0.1f,0.2f,0.75f)));
        packet(SetAvatarPalette(i,p,(uint8_t)i));
        packet(CreateEntity(path,p,i,(i%2)==1,(i%3)==1));
        packet(SPRemoveMessage(i,path));
        packet(SPRenameMessage(i,path,path+" alias"));
        const auto editor=ScriptParamEditorType::Type(i%8);
        packet(SPStringMessage(i,path,path+" value",editor,path+" details"));
        packet(SPUnionMessage(i,path,i-180,ScriptParam::INT,editor,path+" int"));
        packet(SPUnionMessage(i,path,g-1.03f,ScriptParam::FLOAT,editor,path+" real"));
        packet(AngelscriptData(i+30,std::vector<char>(i,i%256),i%2==0));
        packet(AngelscriptObjectData(i,i-17,{0u,UINT32_MAX,(uint32_t)i}));
        const vec3 points[3]={p,n,vec3(g)};
        packet(CutLine(i,points,n,n,p,i%5,i%3,4,{-1,i,0,i-15}));
        PlayerState state;
        state.player_id=i; state.peer_id=(PeerID)i; state.is_bot=i%3==1; state.team=i%5;
        state.controller_id=i+20;state.camera_id=i+2;state.local_index=i%4;
        state.ping=(uint16_t)i;state.screen=i%3;state.playername=path;
        state.object_id=i-12;
        packet(SetPlayerState(i+2,&state));
        PCSClientParametersMessage hello(path,path+"-mods");
        hello.local_names={"Guest","Bøt","A \"\\\t",path};
        hello.local_screens={1,2,3,4};
        hello.migration_token=path;
        hello.migration_origin_peer=(PeerID)i;
        packet(std::move(hello));
        packet(PCSSessionParametersMessage({{path,(uint8_t)i},{"up",3},{"down",6}}));
        packet(PCSFileTransferMetadataMessage(path,path+".xml",i%2==0));
        std::string bytes("a\0z",3);
        bytes+=path;
        packet(EditBatch(i,bytes));
        packet(BuildStateMessage(i%2,{1,2,3,i},i,i-45,i*3,i%7==1));
        packet(BuilderPresence(i,p,i%3==1,{i,-1,0,1,2}));
        packet(LevelFileChunk(path,i,360,bytes));
        packet(BuildRequest(i));
        SoundPlayInfo clip;
        emit(clip.volume);emit(clip.priority);emit(clip.looping);emit(clip.flags);
        emit(clip.max_distance);emit(clip.filter_info.wet);emit(clip.created_by_id);
        SoundGroup asset(nullptr,17);
        asset.path_=path+".xml";
        alignas(SoundGroupPlayInfo) unsigned char raw[sizeof(SoundGroupPlayInfo)];
        // Pin the native previous ID to -1 for comparison on the very first draw.
        memset(raw,255,sizeof(raw));
        auto* info=new (raw) SoundGroupPlayInfo(asset,p);
        emit(info->position);emit(info->occlusion_position);emit(info->gain);
        emit(info->volume);emit(info->max_distance);emit(info->priority);
        emit(info->play_past_tick);emit(info->GetNumVariants());
        assert(info->GetPath()==asset.path_ && info->sound_base_path==path);
        pcg32_random_t rng={uint64_t(i*3),uint64_t(44321)};
        info->SetNumVariants(i%16);
        for(int j=0;j<60;++j){
            const auto sound=info->GetARandomOrderedSoundPath(&rng);
            assert(fwrite(sound.data(),1,sound.size(),stdout)==sound.size());
        }
        info->~SoundGroupPlayInfo();
    }
    puts("\nEND TRACE");
    return 0;
}
