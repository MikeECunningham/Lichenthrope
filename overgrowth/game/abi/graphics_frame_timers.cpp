// ABI storage, native library calls and class dispatch for Graphics/frame_timers.
// Game logic lives in ../src/graphics/frame_timers.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
#include "hash_node.h"

//-----------------------------------------------------------------------------
//           Name: frame_timers.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See frame_timers.h.
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "frame_timers.h"

#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Internal/profiler.h>
#include <Internal/config.h>
#include <Logging/logdata.h>
#include <Threading/job_system.h>

#include <glad/glad.h>
#include <imgui.h>

#include <algorithm>
#include <cctype>
#include <chrono>
#include <cstdarg>
#include <cstdio>
#include <cstring>
#include <thread>
#include <unordered_map>

extern bool g_frame_timer_cpu_zones;  // (Internal/profiler.h: g_on && g_cpu_zones, for PROFILER_ZONE)

namespace FrameTimers {

extern bool g_on;
extern bool g_cpu_zones;
extern bool g_debug_groups;

namespace {


struct Record {
    int zone;
    GLuint q_begin;
    GLuint q_end;
    double cpu_ms;
};

struct Open {
    int zone;  // -1: not timed (only a debug group)
    GLuint q_begin;
    int64_t t0;
    bool group;
    bool cpu_only;
};

struct FrameSlot {
    std::vector<Record> records;
    std::vector<GLuint> queries;
    size_t used = 0;
    bool pending = false;
};

struct Acc {
    double gpu_ns = 0.0;
    double cpu_ms = 0.0;
    double calls = 0.0;
    double cpu_only_ms = 0.0;  // (counted at once, per frame begun: no GPU results to wait for)
    double cpu_only_calls = 0.0;
};

const int kFrames = 4;
static_assert(sizeof(Record)==24 && sizeof(FrameSlot)==64 && kFrames==4, "Frame timing storage");
static_assert(sizeof(Open)==24, "Rust element width");
static_assert(sizeof(lc::HashLayout<std::unordered_map<std::string, int>>::Node)==56 && sizeof(lc::HashLayout<std::unordered_map<std::string, int>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<std::string, int>>::Value,second)==32, "Rust Hash entry");
static_assert(sizeof(std::string)==32, "Rust element width");
static_assert(sizeof(int)==4, "Rust element width");
static_assert(sizeof(Acc)==40, "Rust element width");
static_assert(sizeof(lc::HashLayout<std::unordered_map<uint64_t, int>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<uint64_t, int>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<uint64_t, int>>::Value,second)==8, "Rust Hash entry");

  // frames begun in the window (the CPU-only zones' divisor)
static_assert(sizeof(float)==4, "Rust element width");

static_assert(sizeof(Snapshot)==96, "Check timer_last storage");

// Digit runs become one '#': per-frame and per-object names add up

// An old frame's results, if the GPU has them all (never waits; else dropped)

}  // namespace

}  // namespace FrameTimers

// PROFILER_GPU_ZONE (Internal/profiler.h): cheap when nothing is on

// PROFILER_ZONE: a CPU-only zone (the game update), on the render thread while
// the timers and their CPU zones are on. A name without arguments is looked up by
// its address. Returns the stack depth (0: not timed)

namespace { namespace check_FRAME_SLOT_USED { using lc_type=FrameTimers::FrameSlot; static_assert(__builtin_offsetof(lc_type, used)==48, "Check FRAME_SLOT_USED offset"); } }
namespace { namespace check_FRAME_SLOT_QUERIES { using lc_type=FrameTimers::FrameSlot; static_assert(__builtin_offsetof(lc_type, queries)==24, "Check FRAME_SLOT_QUERIES offset"); } }
namespace { namespace check_OPEN_ZONE { using lc_type=FrameTimers::Open; static_assert(__builtin_offsetof(lc_type, zone)==0, "Check OPEN_ZONE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_FRAME_SLOT_PENDING { using lc_type=FrameTimers::FrameSlot; static_assert(__builtin_offsetof(lc_type, pending)==56, "Check FRAME_SLOT_PENDING offset"); } }
namespace { namespace check_FRAME_SLOT_RECORDS { using lc_type=FrameTimers::FrameSlot; static_assert(__builtin_offsetof(lc_type, records)==0, "Check FRAME_SLOT_RECORDS offset"); } }
namespace { namespace check_RECORD_Q_END { using lc_type=FrameTimers::Record; static_assert(__builtin_offsetof(lc_type, q_end)==8, "Check RECORD_Q_END offset"); } }
namespace { namespace check_RECORD_Q_BEGIN { using lc_type=FrameTimers::Record; static_assert(__builtin_offsetof(lc_type, q_begin)==4, "Check RECORD_Q_BEGIN offset"); } }
namespace { namespace check_RECORD_ZONE { using lc_type=FrameTimers::Record; static_assert(__builtin_offsetof(lc_type, zone)==0, "Check RECORD_ZONE offset"); } }
namespace { namespace check_ACC_GPU_NS { using lc_type=FrameTimers::Acc; static_assert(__builtin_offsetof(lc_type, gpu_ns)==0, "Check ACC_GPU_NS offset"); } }
namespace { namespace check_RECORD_CPU_MS { using lc_type=FrameTimers::Record; static_assert(__builtin_offsetof(lc_type, cpu_ms)==16, "Check RECORD_CPU_MS offset"); } }
namespace { namespace check_ACC_CPU_MS { using lc_type=FrameTimers::Acc; static_assert(__builtin_offsetof(lc_type, cpu_ms)==8, "Check ACC_CPU_MS offset"); } }
namespace { namespace check_ACC_CALLS { using lc_type=FrameTimers::Acc; static_assert(__builtin_offsetof(lc_type, calls)==16, "Check ACC_CALLS offset"); } }
namespace { namespace check_SNAPSHOT_WINDOW_S { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, window_s)==0, "Check SNAPSHOT_WINDOW_S offset"); } }
namespace { namespace check_SNAPSHOT_FRAMES { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frames)==8, "Check SNAPSHOT_FRAMES offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms)==16, "Check SNAPSHOT_FRAME_MS offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS_MAX { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms_max)==24, "Check SNAPSHOT_FRAME_MS_MAX offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_LIST { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_list)==48, "Check SNAPSHOT_FRAME_LIST offset"); } }
namespace { namespace check_SNAPSHOT_WORKER_BUSY_MS { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, worker_busy_ms)==40, "Check SNAPSHOT_WORKER_BUSY_MS offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS_P99 { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms_p99)==32, "Check SNAPSHOT_FRAME_MS_P99 offset"); } }
namespace { namespace check_ACC_CPU_ONLY_CALLS { using lc_type=FrameTimers::Acc; static_assert(__builtin_offsetof(lc_type, cpu_only_calls)==32, "Check ACC_CPU_ONLY_CALLS offset"); } }
namespace { namespace check_ZONE_PATH { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ZONE_PATH offset"); } }
namespace { namespace check_ZONE_DEPTH { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, depth)==32, "Check ZONE_DEPTH offset"); } }
namespace { namespace check_ZONE_GPU_MS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, gpu_ms)==40, "Check ZONE_GPU_MS offset"); } }
namespace { namespace check_ZONE_CPU_MS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, cpu_ms)==48, "Check ZONE_CPU_MS offset"); } }
namespace { namespace check_ZONE_CALLS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, calls)==56, "Check ZONE_CALLS offset"); } }
namespace { namespace check_ACC_CPU_ONLY_MS { using lc_type=FrameTimers::Acc; static_assert(__builtin_offsetof(lc_type, cpu_only_ms)==24, "Check ACC_CPU_ONLY_MS offset"); } }
namespace { namespace check_ZONE_CPU_ONLY { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, cpu_only)==64, "Check ZONE_CPU_ONLY offset"); } }
namespace { namespace check_SNAPSHOT_ZONES { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, zones)==72, "Check SNAPSHOT_ZONES offset"); } }
namespace { namespace check_OPEN_Q_BEGIN { using lc_type=FrameTimers::Open; static_assert(__builtin_offsetof(lc_type, q_begin)==4, "Check OPEN_Q_BEGIN offset"); } }
namespace { namespace check_OPEN_GROUP { using lc_type=FrameTimers::Open; static_assert(__builtin_offsetof(lc_type, group)==16, "Check OPEN_GROUP offset"); } }
namespace { namespace check_OPEN_CPU_ONLY { using lc_type=FrameTimers::Open; static_assert(__builtin_offsetof(lc_type, cpu_only)==17, "Check OPEN_CPU_ONLY offset"); } }
namespace { namespace check_OPEN_T0 { using lc_type=FrameTimers::Open; static_assert(__builtin_offsetof(lc_type, t0)==8, "Check OPEN_T0 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned long, int>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
static_assert(sizeof(GLAD_GL_VERSION_3_3) == 4, "Global layout of GLAD_GL_VERSION_3_3");
static_assert(sizeof(GLAD_GL_ARB_timer_query) == 4, "Global layout of GLAD_GL_ARB_timer_query");
static_assert(
    sizeof(FrameTimers::Snapshot)==96 &&
    __builtin_offsetof(FrameTimers::Snapshot,frame_list)==48 &&
    std::is_trivially_destructible<decltype(FrameTimers::Snapshot::frame_list)::value_type>::value &&
    sizeof(decltype(FrameTimers::Snapshot::frame_list))==24 &&
    alignof(decltype(FrameTimers::Snapshot::frame_list)::value_type)<=alignof(long double) &&
    __builtin_offsetof(FrameTimers::Snapshot,zones)==72 &&
    std::is_same<decltype(FrameTimers::Snapshot::zones),std::vector<FrameTimers::Zone>>::value &&
    sizeof(FrameTimers::Zone)==72 &&
    __builtin_offsetof(FrameTimers::Zone,path)==0, "Check FrameTimers::Snapshot destruction");
static_assert(sizeof(FrameTimers::Snapshot)==96, "Check timer_snapshot defaults");
static_assert(
    sizeof(FrameTimers::Zone)==72 &&
    __builtin_offsetof(FrameTimers::Zone,path)==0 &&
    std::is_same<decltype(FrameTimers::Zone::path),std::string>::value, "Check FrameTimers::Zone destruction");
static_assert(
    sizeof(FrameTimers::Zone)==72 &&
    __builtin_offsetof(FrameTimers::Zone,path)==0 &&
    sizeof(decltype(FrameTimers::Zone::path))==32, "Check timer_zone defaults");
static_assert(sizeof(GLAD_GL_KHR_debug) == 4, "Global layout of GLAD_GL_KHR_debug");
static_assert(sizeof(FrameTimers::g_debug_groups) == 1, "Global layout of FrameTimers::g_debug_groups");
static_assert(sizeof(FrameTimers::g_on) == 1, "Global layout of FrameTimers::g_on");
static_assert(sizeof(FrameTimers::g_cpu_zones) == 1, "Global layout of FrameTimers::g_cpu_zones");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<FrameTimers::Open>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<FrameTimers::Record>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(FrameTimers::Acc)==40, "Rust element width");
static_assert(sizeof(FrameTimers::Open)==24, "Rust element width");
static_assert(sizeof(FrameTimers::Record)==24, "Rust element width");
static_assert(sizeof(FrameTimers::Zone)==72, "Rust element width");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<unsigned long, int>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<unsigned long, int>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned long, int>>::Value,second)==8, "Rust Hash node");
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(sizeof(float) == 4, "Element size for float");

static_assert(sizeof(FrameTimers::Acc) == 40 && std::is_trivially_copyable<FrameTimers::Acc>::value, "Rust value assignment");

static_assert(sizeof(FrameTimers::Acc) == 40, "Rust construction layout");
static_assert(sizeof(FrameTimers::Open) == 24, "Rust construction layout");
static_assert(sizeof(FrameTimers::Open)==24, "Reverse iterator stride");
