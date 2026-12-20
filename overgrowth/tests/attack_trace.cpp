// SPDX-License-Identifier: Apache-2.0
#include <Game/attackscript.h>
#include <cassert>
#include <cstdio>
#include <cstring>
extern AttackScriptGetter* AttackScriptGetter_Factory();

template <typename T> void scalar(const T& v) {
    assert(fwrite(&v,1,sizeof(T),stdout)==sizeof(T));
}
static void word(const std::string& s) {
    scalar(s.size());
    assert(fwrite(s.data(),1,s.size(),stdout)==s.size());
}
static void readAll(AttackScriptGetter& g) {
    word(g.GetPath());
    word(g.GetSpecial());
    word(g.GetUnblockedAnimPath());
    word(g.GetBlockedAnimPath());
    word(g.GetThrowAnimPath());
    word(g.GetThrownAnimPath());
    word(g.GetThrownCounterAnimPath());
    word(g.GetMaterialEvent());
    word(g.GetAlternate());
    word(g.GetReactionPath());
    scalar(g.GetMirrored());
    scalar(g.GetHeight());
    scalar(g.GetDirection());
    scalar(g.GetMobile());
    scalar(g.GetAsLayer());
    scalar(g.GetSwapStance());
    scalar(g.GetSwapStanceBlocked());
    scalar(g.GetUnblockable());
    scalar(g.GetFleshUnblockable());
    scalar(g.IsThrow());
    scalar(g.HasCutPlane());
    scalar(g.HasStabDir());
    scalar(g.GetCutPlaneType());
    scalar(g.GetStabDirType());
    scalar(g.GetCutPlane());
    scalar(g.GetStabDir());
    scalar(g.GetImpactDir());
    scalar(g.GetDamage());
    scalar(g.GetBlockDamage());
    scalar(g.GetSharpDamage());
    scalar(g.GetForce());
}

extern "C" int __wrap_main(int,char**) {
    srand(1);
    Attack asset(nullptr,0);
    asset.clear();
    auto* g=AttackScriptGetter_Factory();
    assert(g->ref_count==1);
    g->AddRef();
    assert(g->ref_count==2);
    g->ReleaseRef();
    g->mirror_=false;
    assert(!g->Load(""));
    puts("\nBEGIN TRACE");
    readAll(*g);
    g->attack_ref_=AttackRef(&asset);
    for (int i=0;i<1024;++i) {
        g->mirror_=i&1;
        g->path_=i%2 ? "path m" : "path";
        asset.special=std::string(i%80,'s');
        asset.unblocked_anim_path="one";
        asset.blocked_anim_path="two";
        asset.throw_anim_path=i%4==0 ? "three" : "";
        asset.thrown_anim_path=i%5==0 ? "four" : "";
        asset.thrown_counter_anim_path="counter";
        asset.height=AttackHeight(i%3);
        asset.direction=AttackDirection((i>>2)%3);
        asset.swap_stance=i&1;
        asset.swap_stance_blocked=i&2;
        asset.unblockable=i&4;
        asset.flesh_unblockable=i&8;
        asset.mobile=i&16;
        asset.as_layer=i&32;
        asset.alternate="alternate";
        asset.reaction="Data/Animations/test/example/long/path";
        asset.impact_dir=vec3(-0.2f,1.5f,float(i));
        asset.sharp_damage[0]=0.1f;
        asset.sharp_damage[1]=0.3f;
        asset.block_damage[0]=1.2f;
        asset.block_damage[1]=0.7f;
        asset.damage[0]=0.7f;
        asset.damage[1]=0.7f;
        asset.force[0]=-4.5f;
        asset.force[1]=float(i);
        asset.materialevent="event";
        asset.cut_plane=vec3(1.2f,3.4f,5.6f);
        asset.has_cut_plane=i&64;
        asset.cut_plane_type=CutPlaneType((i>>3)&1);
        asset.has_stab_dir=i&128;
        asset.stab_dir=vec3(-0.8f,-0.6f,0.1f);
        asset.stab_type=CutPlaneType((i>>4)&1);
        readAll(*g);
    }
    puts("\nEND TRACE");
    g->ReleaseRef();
    return 0;
}

// Reference loader for the fixture that links without the game crate.
#include <Main/engine.h>
extern "C" void lich_sync_attack(AttackRef* out, AssetManager* manager, const std::string* name) {
    *out = manager->LoadSync<Attack>(*name);
}
