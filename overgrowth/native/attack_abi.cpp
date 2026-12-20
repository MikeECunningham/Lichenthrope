// Copyright 2022 Wolfire Games LLC, Apache-2.0.
// Checked storage layout of the script getter and its XML asset.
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
