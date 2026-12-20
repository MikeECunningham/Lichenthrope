// ABI storage, native library calls and class dispatch for Online/challenge_scaling.
// Game logic lives in ../src/online/challenge_scaling.rs.
#include "support.h"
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
static_assert(sizeof(Snapshot)==160 && sizeof(WipeTracker)==16);
static_assert(offsetof(Settings,performance_rate)==60 && offsetof(WinPreview,encounter_wipes)==64);
static_assert(offsetof(Factors,damage)==4 && offsetof(Factors,ai)==12);

} // namespace ChallengeScaling

namespace { namespace check_SNAPSHOT_ENCOUNTERS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, encounters)==112, "Check SNAPSHOT_ENCOUNTERS offset"); } }
namespace { namespace check_SNAPSHOT_PRESSURE { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SNAPSHOT_PRESSURE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ChallengeScaling::EncounterRecord>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_WIN_PREVIEW_PRESSURE { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, pressure)==0, "Check WIN_PREVIEW_PRESSURE offset"); } }
namespace { namespace check_WIPE_TRACKER_LATCHED { using lc_type=ChallengeScaling::WipeTracker; static_assert(__builtin_offsetof(lc_type, latched)==0, "Check WIPE_TRACKER_LATCHED offset"); } }
namespace { namespace check_WIPE_TRACKER_ALL_AWAKE_SINCE { using lc_type=ChallengeScaling::WipeTracker; static_assert(__builtin_offsetof(lc_type, all_awake_since)==8, "Check WIPE_TRACKER_ALL_AWAKE_SINCE offset"); } }
namespace { namespace check_STATE_SNAPSHOT { using lc_type=ChallengeScaling::State; static_assert(__builtin_offsetof(lc_type, snapshot_)==0, "Check STATE_SNAPSHOT offset"); } }
namespace { namespace check_SNAPSHOT_ACTIVE_SECONDS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, active_seconds)==0, "Check SNAPSHOT_ACTIVE_SECONDS offset"); } }
namespace { namespace check_SNAPSHOT_COMPLETIONS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, completions)==16, "Check SNAPSHOT_COMPLETIONS offset"); } }
namespace { namespace check_SNAPSHOT_WIPES { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, wipes)==64, "Check SNAPSHOT_WIPES offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WIPES { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, wipes)==0, "Check ENCOUNTER_RECORD_WIPES offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_RELIEF { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, relief)==8, "Check ENCOUNTER_RECORD_RELIEF offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WON { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, won)==16, "Check ENCOUNTER_RECORD_WON offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WIN_AWARD { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, win_award)==24, "Check ENCOUNTER_RECORD_WIN_AWARD offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, ChallengeScaling::EncounterRecord>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
static_assert(
    sizeof(ChallengeScaling::Snapshot)==160 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,completions)==16 &&
    sizeof(decltype(ChallengeScaling::Snapshot::completions))==48 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,wipes)==64 &&
    sizeof(decltype(ChallengeScaling::Snapshot::wipes))==48 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,encounters)==112 &&
    sizeof(decltype(ChallengeScaling::Snapshot::encounters))==48, "Check scaling_snapshot defaults");
static_assert(sizeof(std::string) == 32 && sizeof(std::_Rb_tree_node<std::string>) == 64,
              "Rust ID set node size");
static_assert(sizeof(std::_Rb_tree_node<std::pair<const std::string, ChallengeScaling::EncounterRecord>>) == 96,
              "Rust encounter node size");
static_assert(sizeof(ChallengeScaling::EncounterRecord) == 32 && std::is_trivially_copyable<ChallengeScaling::EncounterRecord>::value, "Rust value assignment");
