// ABI storage, native library calls and class dispatch for Online/time_interpolator.
// Game logic lives in ../src/online/time_interpolator.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: time_interpolator.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "time_interpolator.h"

#include <Internal/timer.h>
#include <Logging/logdata.h>

#include <cassert>
#include <cmath>

extern Timer game_timer;

static_assert(sizeof(Timestamps) == 16 && alignof(Timestamps) == alignof(void*) &&
              sizeof(TimeInterpolator) == 48 &&
              offsetof(TimeInterpolator, virtual_host_walltime) == 16 &&
              offsetof(TimeInterpolator, host_walltime_offset_shift_vel) == 44,
              "TimeInterpolator layout changed");
extern "C" {
    void lich_timestamps_release(Timestamps*);
    void lich_timestamps_reserve(Timestamps*, int);
    void lich_timestamps_push(Timestamps*, float);
    void lich_timestamps_pop(Timestamps*);
    int lich_time_interpolate(TimeInterpolator*, float, float, int, float);
}

static_assert(sizeof(TimeInterpolator::offset_shift_coefficient_factor)==4);
static_assert(sizeof(TimeInterpolator::target_window_size)==4);

namespace { namespace check_TIMESTAMPS_TIMESTAMPS { using lc_type=Timestamps; static_assert(__builtin_offsetof(lc_type, timestamps)==0, "Check TIMESTAMPS_TIMESTAMPS offset"); } }
namespace { namespace check_TIMESTAMPS_TIMESTAMP_SIZE { using lc_type=Timestamps; static_assert(__builtin_offsetof(lc_type, timestamp_size)==8, "Check TIMESTAMPS_TIMESTAMP_SIZE offset"); } }
namespace { namespace check_TIMESTAMPS_TIMESTAMP_COUNT { using lc_type=Timestamps; static_assert(__builtin_offsetof(lc_type, timestamp_count)==12, "Check TIMESTAMPS_TIMESTAMP_COUNT offset"); } }
namespace { namespace check_TIME_INTERPOLATOR_TIMESTAMPS { using lc_type=TimeInterpolator; static_assert(__builtin_offsetof(lc_type, timestamps)==0, "Check TIME_INTERPOLATOR_TIMESTAMPS offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_TIME_INTERPOLATOR_HOST_WALLTIME_OFFSET { using lc_type=TimeInterpolator; static_assert(__builtin_offsetof(lc_type, host_walltime_offset)==24, "Check TIME_INTERPOLATOR_HOST_WALLTIME_OFFSET offset"); } }
