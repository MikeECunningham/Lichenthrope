// ABI storage, native library calls and class dispatch for Sound/ambient_sound.
// Game logic lives in ../src/sound/ambient_sound.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ambient_sound.cpp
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
#include "ambient_sound.h"


/// Set to false to allow the emitter to time out (useful only on non-looping sounds)

/// if true is returned, this will be a relative-to-listener sound

/// allows you to change the global alAudio pitch multiplier for this sound

/// allows you to change the global alAudio gain multiplier for this sound

/// Indicate the priority of this effect to make room for newer/higher priority effects

namespace { namespace check_AMBIENT_SOUND_M_VOLUME { using lc_type=ambientSound; static_assert(__builtin_offsetof(lc_type, m_volume)==64, "Check AMBIENT_SOUND_M_VOLUME offset"); } }
namespace { namespace check_AMBIENT_SOUND_M_PITCH { using lc_type=ambientSound; static_assert(__builtin_offsetof(lc_type, m_pitch)==68, "Check AMBIENT_SOUND_M_PITCH offset"); } }
namespace { namespace check_AMBIENT_SOUND_M_VELOCITY { using lc_type=ambientSound; static_assert(__builtin_offsetof(lc_type, m_velocity)==72, "Check AMBIENT_SOUND_M_VELOCITY offset"); } }

static_assert(sizeof(ambientSound)==88 && alignof(ambientSound)==8);
