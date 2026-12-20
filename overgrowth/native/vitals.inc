// Proxy health from Source/Objects/movementobject.cpp, Overgrowth Online (crxhvrd).
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
struct LichHealthEffects {
    bool wound, succeeded, phase, acknowledged, clean, damaged, knockout, died;
};
static_assert(sizeof(LichHealthEffects) == 8 && offsetof(LichHealthEffects, damaged) == 5 &&
              CharSnapshot::kVitalHasWound == 8 && CharSnapshot::kVitalRestorePhase == 16 &&
              CharSnapshot::kVitalRestoreSucceeded == 32, "Review snapshot.rs proxy effects");
extern "C" LichHealthEffects lich_proxy_health(const CharSnapshot::Vitals*, float, float, int, bool);

void MovementObject::ApplyNetworkVitals(const CharSnapshot::Vitals& v) {
    if (!network_proxy || !v.valid || !NetworkVitalsSupported()) return;

    const auto effects = lich_proxy_health(&v, ASGetFloatVar("temp_health"), ASGetFloatVar("blood_health"),
                                           ASGetIntVar("knocked_out"), net_restore_phase);
    Online* online = Online::Instance();
    net_unaware = (v.flags & CharSnapshot::kVitalUnaware) != 0;
    net_has_wound = effects.wound;
    net_restore_succeeded = effects.succeeded;
    net_restore_phase = effects.phase;
    if (effects.acknowledged) net_restore_pending = false;
    if (effects.clean) rigged_object()->CleanBlood();
    if (effects.damaged && ASHasVar("last_damaged_time") && ASHasVar("time")) {
        ASSetFloatVar("last_damaged_time", ASGetFloatVar("time"));
    }
    ASSetIntVar("knocked_out", v.knocked_out);
    ASSetIntVar("state", v.state);
    ASSetBoolVar("on_ground", (v.flags & CharSnapshot::kVitalOnGround) != 0);
    ASSetBoolVar("startled", (v.flags & CharSnapshot::kVitalStartled) != 0);
    ASSetBoolVar("active_blocking", (v.flags & CharSnapshot::kVitalBlocking) != 0);
    ASSetIntVar("ko_shield", v.ko_shield);
    ASSetFloatVar("temp_health", v.temp_health);
    ASSetFloatVar("permanent_health", v.permanent_health);
    ASSetFloatVar("blood_health", v.blood_health);
    ASSetFloatVar("block_health", v.block_health);
    ASSetFloatVar("duck_amount", v.duck_amount);
    ASSetIntVar("target_id", v.target_id == -1 ? -1 : online->GetObjectID(v.target_id));
    ASSetIntVar("tethered", v.tethered);
    ASSetIntVar("tether_id", v.tether_id == -1 ? -1 : online->GetObjectID(v.tether_id));
    ASSetFloatVar("block_stunned", v.block_stunned);
    ASSetIntVar("block_stunned_by_id", v.block_stunned_by == -1 ? -1 : online->GetObjectID(v.block_stunned_by));
    ASSetIntVar("attacked_by_id", v.attacked_by == -1 ? -1 : online->GetObjectID(v.attacked_by));

    if (effects.knockout && scenegraph_ && scenegraph_->level) {
        scenegraph_->level->Message((effects.died ? "character_died " : "character_knocked_out ") + std::to_string(GetID()));
    }
}
