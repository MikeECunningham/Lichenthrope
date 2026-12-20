// ABI storage, native library calls and class dispatch for Graphics/hudimage.
// Game logic lives in ../src/graphics/hudimage.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: hudimage.cpp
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
#include "hudimage.h"

#include <Graphics/reversez.h>
#include <Graphics/shaders.h>
#include <Graphics/graphics.h>
#include <Graphics/vboringcontainer.h>
#include <Graphics/text.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Scripting/angelscript/ascontext.h>
#include <Wrappers/glm.h>
#include <Internal/profiler.h>
#include <Main/engine.h>
#include <GUI/player_menu_context.h>

class HUDImageZCompare {
   public:
    bool operator()(const HUDImage &a, const HUDImage &b);
};


static_assert(sizeof(HUDImages)==24, "HUD image owner");

namespace { namespace check_HUD_IMAGE_POS { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, pos)==24, "Check HUD_IMAGE_POS offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_BLEND_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check GL_STATE_BLEND_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check GL_STATE_BLEND_DST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_HUD_IMAGES_HUD_IMAGES { using lc_type=HUDImages; static_assert(__builtin_offsetof(lc_type, hud_images)==0, "Check HUD_IMAGES_HUD_IMAGES offset"); } }
namespace { namespace check_CONTEXT_X { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, x)==8, "Check CONTEXT_X offset"); } }
namespace { namespace check_CONTEXT_Y { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, y)==12, "Check CONTEXT_Y offset"); } }
namespace { namespace check_CONTEXT_WIDTH { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, width)==16, "Check CONTEXT_WIDTH offset"); } }
namespace { namespace check_CONTEXT_HEIGHT { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, height)==20, "Check CONTEXT_HEIGHT offset"); } }
namespace { namespace check_HUD_IMAGE_COLOR { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, color)==64, "Check HUD_IMAGE_COLOR offset"); } }
namespace { namespace check_HUD_IMAGE_TEXTURE_REF { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, texture_ref)==0, "Check HUD_IMAGE_TEXTURE_REF offset"); } }
namespace { namespace check_HUD_IMAGE_TEXT { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, text)==80, "Check HUD_IMAGE_TEXT offset"); } }
namespace { namespace check_HUD_IMAGE_TEX_SCALE { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, tex_scale)==48, "Check HUD_IMAGE_TEX_SCALE offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_S { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_s)==8, "Check SAMPLER_STATE_WRAP_S offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_T { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_t)==12, "Check SAMPLER_STATE_WRAP_T offset"); } }
namespace { namespace check_HUD_IMAGE_TEX_OFFSET { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, tex_offset)==56, "Check HUD_IMAGE_TEX_OFFSET offset"); } }
namespace { namespace check_HUD_IMAGE_SCALE { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, scale)==36, "Check HUD_IMAGE_SCALE offset"); } }
namespace { namespace check_HUD_IMAGE_TEXTURE_ASSET { using lc_type=HUDImage; static_assert(__builtin_offsetof(lc_type, texture_asset)==8, "Check HUD_IMAGE_TEXTURE_ASSET offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(HUDImage)==88, "Rust element width");
