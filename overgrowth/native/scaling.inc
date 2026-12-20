// Overdone Source/Online/challenge_scaling.cpp. Apache-2.0.
// Keep storage in the canonical snapshot used by the lobby, save and network
// serializers. No owning C++ type or std::string crosses the ABI.
#include <Online/challenge_scaling.h>
#include <cstddef>
namespace ChallengeScaling {
static_assert(sizeof(Settings)==64 && offsetof(Settings,time_rate)==48);
static_assert(sizeof(EncounterRecord)==32 && offsetof(EncounterRecord,win_award)==24);
static_assert(sizeof(WinPreview)==72 && offsetof(WinPreview,pending)==68);
static_assert(sizeof(Factors)==16 && OnWin==1 && OnLoss==2 && Forced50==3);
static_assert(Nightmare==4 && kPressureCap==1.5 && kRetryReliefCap==0.25);
extern "C" {
    double lich_rate(int);
    Factors lich_factors(double);
    WinPreview lich_preview(const Settings*,double,size_t,size_t,const EncounterRecord*);
    bool lich_party_wipe(bool*,double*,uint32_t,uint32_t,double);
    bool lich_advance(const Settings*,double*,double*,double);
    bool lich_complete(const Settings*,double*,size_t,size_t,bool);
    bool lich_defeat(const Settings*,double*,size_t,size_t,bool,size_t,size_t,EncounterRecord*);
    bool lich_victory(const Settings*,double*,size_t,size_t,EncounterRecord*);
    bool lich_valid_counts(double,double,size_t,size_t,size_t);
    bool lich_valid_event(const Settings*,size_t,const EncounterRecord*,uint64_t*);
}
double RateMultiplier(int rate) { return lich_rate(rate); }
Factors Evaluate(double pressure) { return lich_factors(pressure); }

WinPreview PreviewWin(const Snapshot& snap, const Settings& s, const std::string& id) {
    auto entry = snap.encounters.find(id);
    return lich_preview(&s, snap.pressure, id.size(), snap.encounters.size(),
                        entry == snap.encounters.end() ? nullptr : &entry->second);
}
double EffectivePressure(const Snapshot& snap, const Settings& s, const std::string& id) {
    return PreviewWin(snap,s,id).pressure;
}
bool WipeTracker::Observe(uint32_t humans, uint32_t awake, double ms) {
    return lich_party_wipe(&latched,&all_awake_since,humans,awake,ms);
}
bool State::Advance(double seconds, const Settings& s) {
    return lich_advance(&s,&snapshot_.active_seconds,&snapshot_.pressure,seconds);
}
bool State::Completion(const std::string& key, const Settings& s) {
    auto& done = snapshot_.completions;
    if (!lich_complete(&s,&snapshot_.pressure,key.size(),done.size(),done.count(key))) return false;
    done.insert(key);
    return true;
}
bool State::Wipe(const std::string& key, const std::string& id, const Settings& s) {
    auto& wipes = snapshot_.wipes;
    auto& encounters = snapshot_.encounters;
    auto found = encounters.find(id);
    const bool fresh = found == encounters.end();
    EncounterRecord next = fresh ? EncounterRecord{} : found->second;
    if (!lich_defeat(&s,&snapshot_.pressure,key.size(),wipes.size(),wipes.count(key),
                     id.size(),encounters.size()+fresh,&next)) return false;
    if (!id.empty()) encounters[id] = next;
    wipes.insert(key);
    return true;
}
bool State::Win(const std::string& id, const Settings& s) {
    auto& encounters = snapshot_.encounters;
    auto found = encounters.find(id);
    const bool fresh = found == encounters.end();
    EncounterRecord next = fresh ? EncounterRecord{} : found->second;
    if (!lich_victory(&s,&snapshot_.pressure,id.size(),encounters.size()+fresh,&next)) return false;
    encounters[id] = next;
    return true;
}
void State::Clear() { snapshot_ = Snapshot(); }
bool State::Restore(const Snapshot& snap, const Settings& s) {
    if (!lich_valid_counts(snap.active_seconds,snap.pressure,snap.completions.size(),
                           snap.wipes.size(),snap.encounters.size())) return false;
    uint64_t left = snap.wipes.size();
    for (const auto& id: snap.completions)
        if (!lich_valid_event(&s,id.size(),nullptr,&left)) return false;
    for (const auto& id: snap.wipes)
        if (!lich_valid_event(&s,id.size(),nullptr,&left)) return false;
    for (const auto& entry: snap.encounters)
        if (!lich_valid_event(&s,entry.first.size(),&entry.second,&left)) return false;
    snapshot_ = snap;
    return true;
}
} // namespace ChallengeScaling
