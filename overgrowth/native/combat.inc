// AngelScript value and array marshaling for combat.rs. Store no actor pointers.
// Use copied inputs for methods whose &out parameters may alias other arguments.
namespace {
struct LichHit {float remaining, permanent, credited;};
struct LichRecovery {float block, temp, pending, bleed;};
struct LichBleed {float remaining, damage, health, credit; bool flush, exhausted;};
struct LichPools {float permanent, temp, blood, block, pending, amount;};
struct LichImpactDamage {float damage; int shield;};
struct LichDamping {float still, amount;};
struct LichGuardHit {float remaining, base, force;};
struct LichGuard {
    float block, blood, difficulty, dot, sharp, scale;
    int defender, attacker;
    bool flipping, grounded, ragdoll, controlled, startled, attacking, blockable, armed, armor, trainer;
};
struct LichBlock {float health; bool animate, allowed;};
struct LichCredit {int source, kind; float amount, when; bool flesh, enemy;};
struct LichDefeat {int source, kind; size_t count;};
static_assert(sizeof(LichHit)==12 && sizeof(LichPools)==24 && sizeof(LichRecovery)==16 &&
        sizeof(LichBleed)==20 && sizeof(LichImpactDamage)==8 && sizeof(LichDamping)==8 &&
        sizeof(LichGuardHit)==12 && sizeof(LichGuard)==44 && sizeof(LichBlock)==8 &&
        sizeof(LichCredit)==20 && sizeof(LichDefeat)==16);
extern "C" {
float lich_scale_injury(float,float,float,float,float,int);
LichHit lich_hit(float,float,float,bool);
LichRecovery lich_recover(float,float,float,float,float,float);
LichBleed lich_bleed(float,float,float,float,bool);
void lich_partial_heal(LichPools*,float,float);
float lich_missing_health(float,float,float,float);
float lich_long_fall(float,float,float,float);
LichImpactDamage lich_impact_damage(float,float,float,bool,bool,float,int,float);
float lich_landing_injury(float,bool,float,float,float,float);
LichDamping lich_resting(float,float,float,bool,bool);
LichGuardHit lich_guard_damage(float,float,float,float,int,int,bool,bool);
LichBlock lich_guard(LichGuard, float(*)(float,float));
float lich_sharp(float,int,int,bool,bool);
size_t lich_heal_ledger(LichCredit*,size_t,bool,float);
bool lich_merge_hit(LichCredit*,LichCredit);
LichDefeat lich_credit_defeat(const LichCredit*,size_t,float,int,int*);
}

float ApplyHit(float& pool,float& permanent,float damage,bool flesh) {
    auto hit=lich_hit(pool,permanent,damage,flesh);
    pool=hit.remaining;
    permanent=hit.permanent;
    return hit.credited;
}
float RecoverTick(float& block,float& temp,float permanent,float& pending,float dt,float tick) {
    auto result=lich_recover(block,temp,permanent,pending,dt,tick);
    block=result.block;
    temp=result.temp;
    pending=result.pending;
    return result.bleed;
}
float BleedTick(float& remaining,float applied,float& damage,float& health,bool awake,bool& flush,bool& exhausted) {
    auto result=lich_bleed(remaining,applied,damage,health,awake);
    remaining=result.remaining;
    damage=result.damage;
    health=result.health;
    flush=result.flush;
    exhausted=result.exhausted;
    return result.credit;
}
void PartialHeal(float& permanent,float& temp,float& blood,float& block,float& pending,float& amount,
                 float maximum,float fraction) {
    LichPools p{permanent,temp,blood,block,pending,amount};
    lich_partial_heal(&p,maximum,fraction);
    permanent=p.permanent;
    temp=p.temp;
    blood=p.blood;
    block=p.block;
    pending=p.pending;
    amount=p.amount;
}
float ImpactDamage(float impulse,float mult,float scale,bool death,bool controlled,float difficulty,
                   int shield,float air,int& new_shield) {
    auto result=lich_impact_damage(impulse,mult,scale,death,controlled,difficulty,shield,air);
    new_shield=result.shield;
    return result.damage;
}
float RestingDamping(float& still,float dt,float speed,bool free,bool water) {
    auto result=lich_resting(still,dt,speed,free,water);
    still=result.still;
    return result.amount;
}
float GuardDamage(float& health,float damage,float mult,float blunt,int defender,int attacker,
                  bool countered,bool leg,float& force) {
    auto hit=lich_guard_damage(health,damage,mult,blunt,defender,attacker,countered,leg);
    health=hit.remaining;
    force=hit.force;
    return hit.base;
}
bool GuardTest(float& block,float blood,float difficulty,float dot,float sharp,float scale,
               int defender,int attacker,bool flipping,bool grounded,bool ragdoll,bool controlled,
               bool startled,bool attacking,bool blockable,bool armed,bool armor,bool trainer,bool& animate) {
    auto result=lich_guard({block,blood,difficulty,dot,sharp,scale,defender,attacker,flipping,grounded,
                            ragdoll,controlled,startled,attacking,blockable,armed,armor,trainer},RangedRandomFloat);
    block=result.health;
    animate=result.animate;
    return result.allowed;
}

// Only scratch POD values cross this boundary. The actual ScoreWound objects
// stay in the public script array, including when a mod retains a handle.
// Tag scratch copies by original index so equal wounds remain distinguishable.
void RestoreLedger(CScriptArray& scratch, bool flesh, float amount, CScriptArray& removed) {
    removed.Resize(0);
    if (!(amount > 0) || !scratch.GetSize()) return;
    std::vector<LichCredit> rows;
    rows.reserve(scratch.GetSize());
    for (asUINT i = 0; i < scratch.GetSize(); ++i) {
        const auto& row = *static_cast<const LichCredit*>(scratch.At(i));
        rows.push_back({static_cast<int>(i), 0, row.amount, 0.0f, row.flesh, false});
    }
    const size_t keep = lich_heal_ledger(rows.data(), rows.size(), flesh, amount);
    size_t next = 0;
    for (asUINT i = 0; i < scratch.GetSize(); ++i) {
        auto& row = *static_cast<LichCredit*>(scratch.At(i));
        if (next < keep && rows[next].source == static_cast<int>(i)) {
            row.amount = rows[next++].amount;
        } else {
            // A retired wound may retain a tiny positive residue at the
            // cutoff. Write it back before the script releases its handle.
            const float restored = std::min(amount, row.amount);
            row.amount -= restored;
            amount -= restored;
            removed.InsertLast(&i);
        }
    }
}

bool MergeHit(int old_source, int& old_kind, float& old_amount, float& old_when,
              bool old_flesh, bool old_enemy, int source, int kind, float amount,
              float when, bool flesh, bool enemy) {
    LichCredit last{old_source, old_kind, old_amount, old_when, old_flesh, old_enemy};
    if (!lich_merge_hit(&last, {source, kind, amount, when, flesh, enemy})) return false;
    old_kind = last.kind;
    old_amount = last.amount;
    old_when = last.when;
    return true;
}

int RecordDefeat(const CScriptArray& wounds,float now,int current,CScriptArray& assists,int& kind) {
    std::vector<LichCredit> rows;
    rows.reserve(wounds.GetSize());
    for (asUINT i = 0; i < wounds.GetSize(); ++i)
        rows.push_back(*static_cast<const LichCredit*>(wounds.At(i)));
    std::vector<int> ids(rows.size());
    auto defeat=lich_credit_defeat(rows.data(),rows.size(),now,current,ids.data());
    assists.Resize(static_cast<asUINT>(defeat.count));
    for (asUINT i=0;i<defeat.count;++i) *static_cast<int*>(assists.At(i))=ids[i];
    kind=defeat.kind;
    return defeat.source;
}
void AttachCombat(ASContext* ctx) {
    ctx->RegisterObjectType("LichCredit", sizeof(LichCredit), asOBJ_VALUE|asOBJ_POD);
    #define CREDIT(type, field) ctx->RegisterObjectProperty("LichCredit", #type " " #field, offsetof(LichCredit,field))
    CREDIT(int,source);
    CREDIT(int,kind);
    CREDIT(float,amount);
    CREDIT(float,when);
    CREDIT(bool,flesh);
    CREDIT(bool,enemy);
    #undef CREDIT
    #define BIND_COMBAT(decl,fn) ctx->RegisterGlobalFunction(decl,asFUNCTION(fn),asCALL_CDECL)
    BIND_COMBAT("float LichScaleInjury(float,float,float,float,float,int)",lich_scale_injury);
    BIND_COMBAT("float LichHit(float &inout,float &inout,float,bool)",ApplyHit);
    BIND_COMBAT("float LichRecover(float &inout,float &inout,float,float &inout,float,float)",RecoverTick);
    BIND_COMBAT("float LichBleed(float &inout,float,float &inout,float &inout,bool,bool &out,bool &out)",BleedTick);
    BIND_COMBAT("void LichPartialHeal(float &inout,float &inout,float &inout,float &inout,float &inout,float &inout,float,float)",PartialHeal);
    BIND_COMBAT("float LichLongFall(float,float,float,float)",lich_long_fall);
    BIND_COMBAT("float LichImpactDamage(float,float,float,bool,bool,float,int,float,int &out)",ImpactDamage);
    BIND_COMBAT("float LichLandingDamage(float,bool,float,float,float,float)",lich_landing_injury);
    BIND_COMBAT("float LichResting(float &inout,float,float,bool,bool)",RestingDamping);
    BIND_COMBAT("float LichGuardDamage(float &inout,float,float,float,int,int,bool,bool,float &out)",GuardDamage);
    BIND_COMBAT("bool LichGuard(float &inout,float,float,float,float,float,int,int,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool &out)",GuardTest);
    BIND_COMBAT("float LichSharp(float,int,int,bool,bool)",lich_sharp);
    BIND_COMBAT("void LichRestoreLedger(array<LichCredit> &inout,bool,float,array<uint> &inout)",RestoreLedger);
    BIND_COMBAT("bool LichMergeHit(int,int &inout,float &inout,float &inout,bool,bool,int,int,float,float,bool,bool)",MergeHit);
    BIND_COMBAT("int LichDefeat(const array<LichCredit> &in,float,int,array<int> &inout,int &out)",RecordDefeat);
    #undef BIND_COMBAT
}
}
