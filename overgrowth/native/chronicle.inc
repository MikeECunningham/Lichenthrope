// Views borrowed for the duration of one Engine::Update dispatch. No script
// pointer or mutable reference is retained by the replay stream.
#include <UserInput/input.h>
#include <cstdint>
#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>
#include <Objects/riggedobject.h>
#include <Graphics/skeleton.h>
#include <btBulletDynamicsCommon.h>
#include <Scripting/angelscript/ascontext.h>
extern "C" {
bool lich_fixed_simulation();
void lich_checkpoint(SceneGraph*, Timer*);
bool lich_prediction_anchor(SceneGraph*,Timer*,bool);
uint32_t lich_sim_millis(uint32_t);
void lich_read_key(unsigned, const char*, size_t, const KeyState*);
void lich_write_keys(unsigned, void*, void(*)(void*, const char*, size_t, const KeyState*));
int32_t lich_inspect_actor();
void lich_inspect_field(const char*,int,const void*,int);
struct LichBody {
    int32_t world, index, active;
    float position[3], rotation[9], velocity[3], angular[3];
};
static_assert(sizeof(LichBody)==84, "physics sample ABI");
void lich_measure_bodies(const LichBody*,size_t);
void lich_measure(const int32_t*, const float*, const uint32_t*);
}
static_assert(sizeof(KeyState)==12 && offsetof(KeyState, depth)==8, "Invalid KeyState layout");
static void LichInputs(bool capture) {
    Input* in = Input::Instance();
    for (unsigned seat = 0; seat < in->GetNumLocalPlayers(); ++seat) {
        int id = in->GetLocalPlayerInputID(seat);
        auto* pad = id < 0 ? nullptr : in->GetController(id);
        if (!pad || pad->remote_controlled) continue;
        if (capture) {
            for (const auto& kv : pad->key_down)
                lich_read_key(seat, kv.first.data(), kv.first.size(), &kv.second);
        } else {
            for (auto& kv : pad->key_down) kv.second = KeyState();
            lich_write_keys(seat, pad, [](void* pad, const char* key, size_t length, const KeyState* state) {
                static_cast<PlayerInput*>(pad)->key_down[std::string(key,length)] = *state;
            });
        }
    }
}
static void LichFlushCharacters(SceneGraph* graph) {
    std::vector<int> pending;
    for (auto* obj : graph->movement_objects_) {
        auto* ch=static_cast<MovementObject*>(obj);
        if (ch->as_context && ch->ASHasVar("queue_fix_discontinuity") &&
            ch->ASGetBoolVar("queue_fix_discontinuity")) pending.push_back(ch->GetID());
    }
    int camera=ActiveCameras::GetID();
    for (int id : pending) {
        if (!graph->DoesObjectWithIdExist(id)) continue;
        auto* obj=graph->GetObjectFromID(id);
        if (!obj || obj->GetType()!=_movement_object) continue;
        auto* ch=static_cast<MovementObject*>(obj);
        if (!ch->as_context || !ch->as_context->HasFunction("void LichFlushDiscontinuity()")) continue;
        if (ch->controlled && ch->camera_id>=0 && ch->camera_id<ActiveCameras::NumCameras())
            ActiveCameras::Set(ch->camera_id);
        ch->as_context->CallScriptFunction("void LichFlushDiscontinuity()");
        ActiveCameras::Set(camera);
    }
}
static void LichMeasure(SceneGraph* graph) {
    // Sample script decisions before they can affect an observable transform.
    // Mods may omit fields or change their type. Only copy scalar VM storage.
    static const char* fields[]={
        "block_health","ko_shield","breath","breath_bars","time","updated","tethered","tether_id",
        "primary_weapon_slot","secondary_weapon_slot","throw_weapon_time","trying_to_get_weapon",
        "vision_check_time","waypoint_target_id","investigate_target_id","enemy_seen",
        "startle_time","suspicious_amount","awake_time","hostile","ai_attacking","going_to_block",
        "going_to_dodge","combat_allowed","chase_allowed","dont_attack_before","will_throw_counter",
        "ground_punish_decision","target_attack_range","get_weapon_time","has_jump_target","dialogue_control"
    };
    static_assert(sizeof(fields)/sizeof(*fields)==32, "script sample ABI");
    for (auto* obj : graph->movement_objects_) {
        auto* ch = static_cast<MovementObject*>(obj);
        int32_t codes[9] = {ch->GetID(), 0, ch->controlled, ch->update_script_counter,
                            ch->update_script_period, 0, 0, 0, -1};
        auto p = ch->position, v = ch->velocity, f = ch->GetFacing();
        float values[12] = {p[0],p[1],p[2],v[0],v[1],v[2],f[0],f[1],f[2],0,0,0};
        uint32_t decisions[32]{};
        if (ch->as_context) {
            auto* script=ch->as_context->module.GetInternalScriptModule();
            if (script) for(int i=0;i<32;++i) {
                int slot=script->GetGlobalVarIndexByName(fields[i]);
                int kind=0;
                if (slot<0 || script->GetGlobalVar(slot,nullptr,nullptr,&kind)<0) continue;
                const void* source=script->GetAddressOfGlobalVar(slot);
                if (!source) continue;
                if (kind==asTYPEID_BOOL) std::memcpy(&decisions[i],source,1);
                if (kind==asTYPEID_FLOAT || kind==asTYPEID_INT32 || kind==asTYPEID_UINT32)
                    std::memcpy(&decisions[i],source,4);
            }
            if (lich_inspect_actor()==ch->GetID()) {
                auto* ctx=ch->as_context.get();
                auto* module=ctx->module.GetInternalScriptModule();
                if (module) for (unsigned n=0;n<module->GetGlobalVarCount();++n) {
                    const char* name=nullptr;
                    bool constant=false;
                    int type=0;
                    if (module->GetGlobalVar(n,&name,nullptr,&type,&constant)<0 ||
                        constant || !name || type<asTYPEID_BOOL || type>asTYPEID_DOUBLE) continue;
                    const int bytes=ctx->engine->GetSizeOfPrimitiveType(type);
                    const void* ptr=module->GetAddressOfGlobalVar(n);
                    if (ptr && bytes>0 && bytes<=8) lich_inspect_field(name,type,ptr,bytes);
                }
                auto* cam=ActiveCameras::Get();
                auto eye=cam->GetPos(),view=cam->GetFacing();
                for (int j=0;j<3;++j) {
                    lich_inspect_field(("eye"+std::to_string(j)).c_str(),asTYPEID_FLOAT,&eye[j],4);
                    lich_inspect_field(("view"+std::to_string(j)).c_str(),asTYPEID_FLOAT,&view[j],4);
                }
            }
            if (ch->ASHasVar("state")) codes[5] = ch->ASGetIntVar("state");
            if (ch->ASHasVar("knocked_out")) codes[6] = ch->ASGetIntVar("knocked_out");
            if (ch->ASHasVar("on_ground")) codes[7] = ch->ASGetBoolVar("on_ground");
            if (ch->ASHasVar("target_id")) codes[8] = ch->ASGetIntVar("target_id");
            if (ch->ASHasVar("temp_health")) values[9] = ch->ASGetFloatVar("temp_health");
            if (ch->ASHasVar("permanent_health")) values[10] = ch->ASGetFloatVar("permanent_health");
            if (ch->ASHasVar("blood_health")) values[11] = ch->ASGetFloatVar("blood_health");
        }
        lich_measure(codes, values, decisions);
    }
    for (auto* obj : graph->item_objects_) {
        auto* item = static_cast<ItemObject*>(obj);
        int32_t codes[9] = {item->GetID(), 1, 0, item->HeldByWhom(), item->StuckInWhom(), item->IsInFlight(), item->IsThrownStraight()};
        auto p = item->GetPhysicsPosition();
        float values[12] = {p[0],p[1],p[2]};
        const uint32_t decisions[32]{};
        lich_measure(codes, values, decisions);
    }
    // A Bullet world's list is in insertion order. Never hash pointers,
    // padding, SIMD lanes, allocation addresses or renderer interpolation.
    std::vector<LichBody> samples;
    auto sampleBody = [&](int domain,int index,const BulletObject* obj) {
        if (!obj || !obj->body) return;
        const auto* body=obj->body;
        LichBody sample{};
        sample.world=domain; sample.index=index; sample.active=body->getActivationState();
        const auto& tr=body->getWorldTransform();
        for(int i=0;i<3;++i) {
            sample.position[i]=tr.getOrigin()[i];
            sample.velocity[i]=body->getLinearVelocity()[i];
            sample.angular[i]=body->getAngularVelocity()[i];
            for(int j=0;j<3;++j) sample.rotation[i*3+j]=tr.getBasis()[i][j];
        }
        samples.push_back(sample);
    };
    auto sampleWorld = [&](int domain, BulletWorld* physics) {
        if (!physics) return;
        int index=0;
        for (const auto* obj : physics->dynamic_objects_) sampleBody(domain,index++,obj);
    };
    samples.reserve(graph->movement_objects_.size()*36+graph->item_objects_.size());
    sampleWorld(0,graph->bullet_world_);
    sampleWorld(1,graph->abstract_bullet_world_);
    for (auto* obj : graph->movement_objects_) {
        auto* ch = static_cast<MovementObject*>(obj);
        auto* rig=ch->rigged_object();
        if(!rig) continue;
        int index=0;
        for(const auto& bone:rig->skeleton().physics_bones)
            sampleBody(2+ch->GetID(),index++,bone.bullet_object);
    }
    if(!samples.empty()) lich_measure_bodies(samples.data(),samples.size());
}
extern "C" void lich_stream_enter(uint32_t);
extern "C" void lich_stream_leave();
struct LichStream {
    bool enabled;
    explicit LichStream(uint32_t tag): enabled(lich_fixed_simulation()) {
        if (enabled) lich_stream_enter(tag);
    }
    ~LichStream() {
        if (enabled) lich_stream_leave();
    }
};

extern "C" {
void lich_rules_ready();
void lich_active_mod(void*,const std::string&,const std::string&,const std::string&,const std::string&,const std::string&);
void lich_data_path(void*, const char*);
void lich_level_path(void*,const std::string&);
void lich_rule_sources(void* ctx){
    for(auto* mod:ModLoading::Instance().GetMods()){
        if(mod->IsActive())
            lich_active_mod(ctx,mod->path,mod->id.str(),mod->version.str(),mod->SessionVersion(true),mod->SessionVersion(false));
    }
    for(int i=0; *GetDataPath(i);++i)lich_data_path(ctx,GetDataPath(i));
}
void lich_rule_level(void* ctx,const char* name){
    auto path=FindFilePath(name,kAnyPath,false);
    if(path.isValid())lich_level_path(ctx,path.GetFullPathStr());
}
float lich_rule_number(const char* key){
    if(!config.HasKey(key))return 0.0f;
    const auto& value=config[key];
    return value.str()=="true" ? 1.f : value.str()=="false" ? 0.f : value.toNumber<float>();
}
}

// Script values have engine lifetime. Save the user's shadow values and
// campaign data until the replay's own level and script contexts are gone.
extern "C" {
bool lich_menu_film();
void lich_finish_film();
void lich_auto_film(const std::string&,bool);
bool lich_library_ready(){
    auto* engine=Engine::Instance();
    return !engine->IsLevelLoaded() && !engine->GetCurrentCampaign() &&
           !Online::Instance()->IsActive() && !SessionSaves::Loading();
}
void lich_library_config(bool save) {
    static Config::Map overlay;
    static std::unique_ptr<SaveFile> backup;
    auto& game=Engine::Instance()->save_file_;
    if(save) {
        overlay=config.shadow_map_;
        game.ExecuteQueuedWrite();
        backup.reset(new SaveFile(game));
    } else if(backup) {
        config.shadow_map_=std::move(overlay);
        game=std::move(*backup);
        backup.reset();
    }
}
}
