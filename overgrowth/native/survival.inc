// Values only. The Survival script keeps ownership of every Raider handle.
namespace {
struct WaveRequest { int seed,battery,wave,members,credits,options,total; };
struct WaveRaider { int kind,item,upgrades,squad; };
static_assert(sizeof(WaveRequest)==28 && sizeof(WaveRaider)==16, "Check survival.rs");
extern "C" {
int lich_waves(int);
int lich_wave_budget(int,int,int,int);
int lich_crowding(int,int,int);
unsigned lich_wave_seed(int,int,int);
void lich_plan_wave(const WaveRequest*,void*,void (*)(void*, const WaveRaider*, size_t));
bool lich_defeated_clear(unsigned,unsigned);
}
void PlanSurvivalWave(int seed,int battery,int wave,int members,int credits,int options,int total,CScriptArray& rows) {
    const WaveRequest input{seed,battery,wave,members,credits,options,total};
    lich_plan_wave(&input,&rows,[](void* out,const WaveRaider* roster,size_t count){
        auto& result=*static_cast<CScriptArray*>(out);
        result.Resize(asUINT(4*count));
        for(asUINT i=0;i<count;++i){
            *static_cast<int*>(result.At(i*4))=roster[i].kind;
            *static_cast<int*>(result.At(i*4+1))=roster[i].item;
            *static_cast<int*>(result.At(i*4+2))=roster[i].upgrades;
            *static_cast<int*>(result.At(i*4+3))=roster[i].squad;
        }
    });
}
void AttachSurvival(ASContext* ctx) {
    ctx->RegisterGlobalFunction("int LichWaves(int)",asFUNCTION(lich_waves),asCALL_CDECL);
    ctx->RegisterGlobalFunction("int LichWaveBudget(int,int,int,int)",asFUNCTION(lich_wave_budget),asCALL_CDECL);
    ctx->RegisterGlobalFunction("int LichCrowding(int,int,int = 1)",asFUNCTION(lich_crowding),asCALL_CDECL);
    ctx->RegisterGlobalFunction("uint LichWaveSeed(int,int,int)",asFUNCTION(lich_wave_seed),asCALL_CDECL);
    ctx->RegisterGlobalFunction("void LichPlanWave(int,int,int,int,int,int,int,array<int> &out)",asFUNCTION(PlanSurvivalWave),asCALL_CDECL);
    ctx->RegisterGlobalFunction("bool LichDefeatedClear(uint,uint)",asFUNCTION(lich_defeated_clear),asCALL_CDECL);
}
}
