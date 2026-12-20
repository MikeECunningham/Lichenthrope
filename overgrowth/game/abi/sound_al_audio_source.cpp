// ABI storage, native library calls and class dispatch for Sound/al_audio_source.
// Game logic lives in ../src/sound/al_audio_source.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: al_audio_source.cpp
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
#include "al_audio_source.h"

#include <Sound/soundlogging.h>
#include <Utility/assert.h>

#include <cassert>




namespace { namespace check_AL_AUDIO_SOURCE_SRC { using lc_type=alAudioSource; static_assert(__builtin_offsetof(lc_type, src)==0, "Check AL_AUDIO_SOURCE_SRC offset"); } }
namespace { namespace check_AL_AUDIO_SOURCE_BOUND_BUFFER { using lc_type=alAudioSource; static_assert(__builtin_offsetof(lc_type, boundBuffer)==8, "Check AL_AUDIO_SOURCE_BOUND_BUFFER offset"); } }
namespace { namespace check_AL_AUDIO_SOURCE_QUEUED_BUFFERS { using lc_type=alAudioSource; static_assert(__builtin_offsetof(lc_type, queuedBuffers)==24, "Check AL_AUDIO_SOURCE_QUEUED_BUFFERS offset"); } }
namespace { namespace check_AL_AUDIO_SOURCE_FAILED_QUEUED_BUFFERS { using lc_type=alAudioSource; static_assert(__builtin_offsetof(lc_type, failedQueuedBuffers)==48, "Check AL_AUDIO_SOURCE_FAILED_QUEUED_BUFFERS offset"); } }
namespace { namespace check_AL_AUDIO_BUFFER_BUF { using lc_type=alAudioBuffer; static_assert(__builtin_offsetof(lc_type, buf)==0, "Check AL_AUDIO_BUFFER_BUF offset"); } }

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<ReferenceCounter<alAudioBuffer>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

static_assert(sizeof(alAudioSource)==72 && alignof(alAudioSource)==8);
