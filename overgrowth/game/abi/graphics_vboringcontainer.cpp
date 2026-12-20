// ABI storage, native library calls and class dispatch for Graphics/vboringcontainer.
// Game logic lives in ../src/graphics/vboringcontainer.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vboringcontainer.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#include "vboringcontainer.h"

#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Internal/profiler.h>

#include <SDL_assert.h>

#include <deque>
#include <vector>
#include <cstring>

const unsigned kAlignPadding = 64;

const unsigned kBufferSizeMultiplier = 32;

namespace {
// The frame ring (vboringcontainer.h). Live data runs from the oldest frame the
// GPU may still read (ring_marks.front().start, or this frame's start) to
// ring_head, wrapping at the end; writes never catch up with it
struct FrameMark {
    uint64_t frame;
    size_t start;
    GLsync fence;
};
const size_t kFrameRingInitialSize = 32 * V_MIBIBYTE;
const size_t kFrameRingMaxSize = 256 * V_MIBIBYTE;

static_assert(sizeof(size_t)==8, "Check ring_head storage");
  // where this frame's writes start

static_assert(sizeof(GLuint)==4, "Rust element width");

// The oldest earlier frame's region becomes free (waiting for the GPU to finish
// that frame if it hasn't). False: no earlier frame holds any

// This frame's writes so far as a frame of their own (the ring is at its largest
// and one frame fills it: the next write waits for these)
}  // namespace

namespace { namespace check_VBO_RING_CONTAINER_GL_VBO { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, gl_VBO)==0, "Check VBO_RING_CONTAINER_GL_VBO offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_ALLOCATED_SIZE { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, allocated_size)==16, "Check VBO_RING_CONTAINER_ALLOCATED_SIZE offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_USED_SIZE { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, used_size)==20, "Check VBO_RING_CONTAINER_USED_SIZE offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_STORAGE_SIZE { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, storage_size)==24, "Check VBO_RING_CONTAINER_STORAGE_SIZE offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_HINT { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, hint)==36, "Check VBO_RING_CONTAINER_HINT offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_STORAGE_MULTIPLIER { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, storage_multiplier)==40, "Check VBO_RING_CONTAINER_STORAGE_MULTIPLIER offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_NEXT_OFFSET { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, next_offset)==12, "Check VBO_RING_CONTAINER_NEXT_OFFSET offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_TARGET { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, target)==32, "Check VBO_RING_CONTAINER_TARGET offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_ELEMENT { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, element)==5, "Check VBO_RING_CONTAINER_ELEMENT offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_FORCE_RELOAD { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, force_reload)==6, "Check VBO_RING_CONTAINER_FORCE_RELOAD offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_FRAME_RING { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, frame_ring)==44, "Check VBO_RING_CONTAINER_FRAME_RING offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_FILL_FRAME { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, fill_frame)==48, "Check VBO_RING_CONTAINER_FILL_FRAME offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_WARNED_STALE { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, warned_stale)==56, "Check VBO_RING_CONTAINER_WARNED_STALE offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_STORAGE_SIZE_HINT { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, storage_size_hint)==28, "Check VBO_RING_CONTAINER_STORAGE_SIZE_HINT offset"); } }
namespace { namespace check_VBO_RING_CONTAINER_CURRENT_OFFSET { using lc_type=VBORingContainer; static_assert(__builtin_offsetof(lc_type, current_offset)==8, "Check VBO_RING_CONTAINER_CURRENT_OFFSET offset"); } }
namespace { namespace check_ALLOCATION_PTR { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, ptr)==8, "Check ALLOCATION_PTR offset"); } }
namespace { namespace check_ALLOCATION_BUFFER { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check ALLOCATION_BUFFER offset"); } }
namespace { namespace check_ALLOCATION_OFFSET { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check ALLOCATION_OFFSET offset"); } }
namespace { namespace check_FRAME_MARK_FENCE { using lc_type=FrameMark; static_assert(__builtin_offsetof(lc_type, fence)==16, "Check FRAME_MARK_FENCE offset"); } }
namespace { namespace check_FRAME_MARK_FRAME { using lc_type=FrameMark; static_assert(__builtin_offsetof(lc_type, frame)==0, "Check FRAME_MARK_FRAME offset"); } }
namespace { namespace check_FRAME_MARK_START { using lc_type=FrameMark; static_assert(__builtin_offsetof(lc_type, start)==8, "Check FRAME_MARK_START offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_SIZE { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, size)==0, "Check UNIFORM_RING_BUFFER_SIZE offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_OFFSET { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check UNIFORM_RING_BUFFER_OFFSET offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_NEXT_OFFSET { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, next_offset)==12, "Check UNIFORM_RING_BUFFER_NEXT_OFFSET offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_FILL_FRAME { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, fill_frame)==16, "Check UNIFORM_RING_BUFFER_FILL_FRAME offset"); } }
static_assert(sizeof(glad_glDeleteSync) == 8, "Global layout of glad_glDeleteSync");
static_assert(sizeof(glad_glClientWaitSync) == 8, "Global layout of glad_glClientWaitSync");
static_assert(sizeof(glad_glFenceSync) == 8, "Global layout of glad_glFenceSync");

static_assert(sizeof(FrameMark)==24, "Rust element width");
