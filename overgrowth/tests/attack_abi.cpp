// Link the reference game instead of the Rust game crate for this comparison only.
// Copyright 2022 Wolfire Games LLC, Apache-2.0.
// The asset manager and AngelScript use templates with member pointers.
// None of the actual queries, flags or random samples are implemented here.
#include <Game/attackscript.h>
#include <Scripting/angelscript/ascontext.h>
#include <Main/engine.h>
#include <stack>
#include <new>
#include <cstddef>

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Winvalid-offsetof"
static_assert(sizeof(AttackScriptGetter)==64 && sizeof(AttackRef)==16 &&
              offsetof(AttackScriptGetter,mirror_)==16 && offsetof(AttackScriptGetter,path_)==24 &&
              offsetof(AttackScriptGetter,ref_count)==56, "attack_script.rs getter layout");
static_assert(sizeof(Attack)==448 && offsetof(Attack,special)==56 &&
              offsetof(Attack,reaction)==296 && offsetof(Attack,impact_dir)==328 &&
              offsetof(Attack,sharp_damage)==340 && offsetof(Attack,materialevent)==376 &&
              offsetof(Attack,stab_type)==444 && _medium==1 && _front==1 && _heavy==0,
              "attack_script.rs asset layout");
#pragma GCC diagnostic pop

extern std::stack<ASContext*> active_context_stack;
extern AttackScriptGetter* AttackScriptGetter_Factory();
extern "C" void lich_attack_reference(AttackRef* mem) { new(mem) AttackRef(); }
extern "C" AttackScriptGetter* lich_attack_new() { return new AttackScriptGetter(); }
extern "C" void lich_attack_delete(AttackScriptGetter* obj) { delete obj; }
static void lich_sync_attack(AttackRef* out,AssetManager* manager,const std::string* path) {
    *out = manager->LoadSync<Attack>(*path);
}
extern "C" void lich_attack_load(AttackRef* out,const uint8_t* bytes,size_t size) {
    const std::string path(reinterpret_cast<const char*>(bytes),size);
    lich_sync_attack(out,Engine::Instance()->GetAssetManager(),&path);
}
static void LoadAttack(AttackScriptGetter* obj,const std::string& path) {
    if (!obj->Load(path)) {
        std::string stack=active_context_stack.empty()?std::string():active_context_stack.top()->GetCallstack();
        FatalError("Error","Attempting to load attack with empty path\n Called from:\n%s",stack.c_str());
    }
}
extern "C" void lich_register_attack(ASContext* ctx) {
    const char* type="AttackScriptGetter";
    ctx->RegisterObjectType(type,0,asOBJ_REF,"Used to query information from an attack xml file");
    ctx->RegisterObjectBehaviour(type,asBEHAVE_FACTORY,"AttackScriptGetter@ f()",asFUNCTION(AttackScriptGetter_Factory),asCALL_CDECL);
    ctx->RegisterObjectBehaviour(type,asBEHAVE_ADDREF,"void AttackScriptGetter()",asMETHOD(AttackScriptGetter,AddRef),asCALL_THISCALL);
    ctx->RegisterObjectBehaviour(type,asBEHAVE_RELEASE,"void AttackScriptGetter()",asMETHOD(AttackScriptGetter,ReleaseRef),asCALL_THISCALL);
    ctx->RegisterObjectMethod(type,"void Load(const string &in path)",asFUNCTION(LoadAttack),asCALL_CDECL_OBJFIRST,"Load an attack XML asset");
#define BIND(result,fn) ctx->RegisterObjectMethod(type,#result " " #fn "()",asMETHOD(AttackScriptGetter,fn),asCALL_THISCALL)
    BIND(string,GetPath);
    BIND(string,GetSpecial);
    BIND(string,GetUnblockedAnimPath);
    BIND(string,GetBlockedAnimPath);
    BIND(string,GetThrowAnimPath);
    BIND(string,GetThrownAnimPath);
    BIND(string,GetThrownCounterAnimPath);
    BIND(int,IsThrow);
    BIND(int,GetHeight);
    BIND(vec3,GetCutPlane);
    BIND(int,GetCutPlaneType);
    BIND(bool,HasCutPlane);
    BIND(vec3,GetStabDir);
    BIND(int,GetStabDirType);
    BIND(bool,HasStabDir);
    BIND(int,GetDirection);
    BIND(int,GetSwapStance);
    BIND(int,GetSwapStanceBlocked);
    BIND(int,GetUnblockable);
    BIND(int,GetFleshUnblockable);
    BIND(int,GetAsLayer);
    BIND(string,GetAlternate);
    BIND(string,GetReactionPath);
    BIND(string,GetMaterialEvent);
    BIND(vec3,GetImpactDir);
    BIND(float,GetBlockDamage);
    BIND(float,GetSharpDamage);
    BIND(float,GetDamage);
    BIND(float,GetForce);
    BIND(int,GetMirrored);
    BIND(int,GetMobile);

#undef BIND
    ctx->DocsCloseBrace();
    static int constants[]={_high,_medium,_low,_right,_front,_left};
    const char* names[]={"_high","_medium","_low","_right","_front","_left"};
    for(int i=0;i<6;++i)
        ctx->RegisterGlobalProperty((std::string("const int ")+names[i]).c_str(),&constants[i]);
}
