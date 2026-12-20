// ABI storage, native library calls and class dispatch for Internal/hardware_specs.
// Game logic lives in ../src/internal/hardware_specs.rs.
#include "support.h"
#include "tree_node.h"
//-----------------------------------------------------------------------------
//           Name: hardware_specs.cpp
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
#include "hardware_specs.h"

#include <Internal/datemodified.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Compat/fileio.h>
#include <Graphics/graphics.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Logging/logdata.h>
#include <Memory/allocation.h>
#include <Utility/strings.h>
#include <Version/version.h>

#include <algorithm>
#include <iostream>
#include <opengl.h>

const unsigned kHardwareReportVersion = 5;

namespace {
const int TEMP_STRING_LENGTH = 256;
}

#include <cctype>

#define GL_GPU_MEMORY_INFO_DEDICATED_VIDMEM_NVX 0x9047

#define GL_VBO_FREE_MEMORY_ATI 0x87FB
#define GL_TEXTURE_FREE_MEMORY_ATI 0x87FC
#define GL_RENDERBUFFER_FREE_MEMORY_ATI 0x87FD

void QueryVRAM(std::string &total_string);


static_assert(sizeof(lc::TreeLayout<std::map<std::string, int>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, int>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, int>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, ivec2>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, ivec2>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, ivec2>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(std::string)==32, "Rust element width");

namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, ivec2>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ivec2>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
static_assert(sizeof(glad_glGetStringi) == 8, "Global layout of glad_glGetStringi");
static_assert(sizeof(GLAD_GL_NV_gpu_program4) == 4, "Global layout of GLAD_GL_NV_gpu_program4");
static_assert(sizeof(GLAD_GL_NV_vertex_program3) == 4, "Global layout of GLAD_GL_NV_vertex_program3");
static_assert(sizeof(GLAD_GL_ARB_fragment_program) == 4, "Global layout of GLAD_GL_ARB_fragment_program");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, ivec2>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, ivec2>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, ivec2>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(ivec2) == 8, "Rust vector assignment");
