// ABI storage, native library calls and class dispatch for Graphics/vbocontainer.
// Game logic lives in ../src/graphics/vbocontainer.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vbocontainer.cpp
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
#include "vbocontainer.h"

#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Internal/profiler.h>

#include <SDL_assert.h>

namespace { namespace check_VBO_CONTAINER_STORAGE { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, storage)==8, "Check VBO_CONTAINER_STORAGE offset"); } }
namespace { namespace check_VBO_CONTAINER_IMMUTABLE { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, immutable)==16, "Check VBO_CONTAINER_IMMUTABLE offset"); } }
namespace { namespace check_VBO_CONTAINER_IS_VALID { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, is_valid)==17, "Check VBO_CONTAINER_IS_VALID offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_VBO_CONTAINER_ELEMENT { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, element)==4, "Check VBO_CONTAINER_ELEMENT offset"); } }
namespace { namespace check_VBO_CONTAINER_GL_VBO { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, gl_VBO)==0, "Check VBO_CONTAINER_GL_VBO offset"); } }
namespace { namespace check_VBO_CONTAINER_SIZE { using lc_type=VBOContainer; static_assert(__builtin_offsetof(lc_type, size_)==12, "Check VBO_CONTAINER_SIZE offset"); } }
static_assert(sizeof(glad_glCreateBuffers) == 8, "Global layout of glad_glCreateBuffers");
static_assert(sizeof(glad_glNamedBufferStorage) == 8, "Global layout of glad_glNamedBufferStorage");
static_assert(sizeof(glad_glNamedBufferData) == 8, "Global layout of glad_glNamedBufferData");
static_assert(sizeof(glad_glMapNamedBufferRange) == 8, "Global layout of glad_glMapNamedBufferRange");
static_assert(sizeof(glad_glUnmapNamedBuffer) == 8, "Global layout of glad_glUnmapNamedBuffer");
static_assert(sizeof(glad_glNamedBufferSubData) == 8, "Global layout of glad_glNamedBufferSubData");
