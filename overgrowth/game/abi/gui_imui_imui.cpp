// ABI storage, native library calls and class dispatch for GUI/IMUI/imui.
// Game logic lives in ../src/gui/imui/imui.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: imui.cpp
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

#include <Graphics/reversez.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/vbocontainer.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <UserInput/input.h>
#include <GUI/IMUI/imui.h>
#include <GUI/player_menu_context.h>
#include <Wrappers/glm.h>
#include <Internal/profiler.h>
#include <Main/engine.h>

#include <utf8/utf8.h>

#include <cmath>
#include <algorithm>

namespace {
}

/**
 * IMUIRenderable
 **/

/**
 * IMUIImage
 **/


/**
 * IMUIText
 **/

class RenderableZCompare {
   public:
    bool operator()(const IMUIRenderable* a, const IMUIRenderable* b);
};


namespace { namespace check_IMUI_RENDERABLE_POS { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, pos)==12, "Check IMUI_RENDERABLE_POS offset"); } }
namespace { namespace check_IMUI_RENDERABLE_COLOR { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, color)==24, "Check IMUI_RENDERABLE_COLOR offset"); } }
namespace { namespace check_IMUI_RENDERABLE_ENABLE_CLIP { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, enableClip)==44, "Check IMUI_RENDERABLE_ENABLE_CLIP offset"); } }
namespace { namespace check_IMUI_RENDERABLE_CLIP_POSITION { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, clipPosition)==48, "Check IMUI_RENDERABLE_CLIP_POSITION offset"); } }
namespace { namespace check_IMUI_RENDERABLE_CLIP_SIZE { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, clipSize)==56, "Check IMUI_RENDERABLE_CLIP_SIZE offset"); } }
namespace { namespace check_IMUI_RENDERABLE_ROTATION { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, rotation)==40, "Check IMUI_RENDERABLE_ROTATION offset"); } }
namespace { namespace check_IMUI_IMAGE_TEXTURE_REF { using lc_type=IMUIImage; static_assert(__builtin_offsetof(lc_type, textureRef)==72, "Check IMUI_IMAGE_TEXTURE_REF offset"); } }
namespace { namespace check_IMUI_IMAGE_TEXTURE_SIZE { using lc_type=IMUIImage; static_assert(__builtin_offsetof(lc_type, textureSize)==96, "Check IMUI_IMAGE_TEXTURE_SIZE offset"); } }
namespace { namespace check_IMUI_IMAGE_TEXTURE_OFFSET { using lc_type=IMUIImage; static_assert(__builtin_offsetof(lc_type, textureOffset)==104, "Check IMUI_IMAGE_TEXTURE_OFFSET offset"); } }
namespace { namespace check_IMUI_IMAGE_TEXTURE_SOURCE_SIZE { using lc_type=IMUIImage; static_assert(__builtin_offsetof(lc_type, textureSourceSize)==112, "Check IMUI_IMAGE_TEXTURE_SOURCE_SIZE offset"); } }
namespace { namespace check_IMUI_IMAGE_RENDER_SIZE { using lc_type=IMUIImage; static_assert(__builtin_offsetof(lc_type, renderSize)==88, "Check IMUI_IMAGE_RENDER_SIZE offset"); } }
namespace { namespace check_IMUI_TEXT_TEXT { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, text)==72, "Check IMUI_TEXT_TEXT offset"); } }
namespace { namespace check_IMUI_TEXT_OWNER { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, owner)==104, "Check IMUI_TEXT_OWNER offset"); } }
namespace { namespace check_IMUI_TEXT_DIMENSIONS { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, dimensions)==160, "Check IMUI_TEXT_DIMENSIONS offset"); } }
namespace { namespace check_IMUI_TEXT_BOUNDING_BOX { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, boundingBox)==168, "Check IMUI_TEXT_BOUNDING_BOX offset"); } }
namespace { namespace check_IMUI_CONTEXT_HOT { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, hot_)==18016, "Check IMUI_CONTEXT_HOT offset"); } }
namespace { namespace check_IMUI_CONTEXT_ACTIVE { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, active_)==18020, "Check IMUI_CONTEXT_ACTIVE offset"); } }
namespace { namespace check_IMUI_CONTEXT_LMB_STATE { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, lmb_state)==18032, "Check IMUI_CONTEXT_LMB_STATE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_IMUI_CONTEXT_MOUSE_POS { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, mouse_pos)==18024, "Check IMUI_CONTEXT_MOUSE_POS offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_IMUI_CONTEXT_PRESS_STARTED_HERE { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, press_started_here_)==18036, "Check IMUI_CONTEXT_PRESS_STARTED_HERE offset"); } }
namespace { namespace check_IMUI_CONTEXT_RENDER_QUEUE { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, renderQueue)==0, "Check IMUI_CONTEXT_RENDER_QUEUE offset"); } }
namespace { namespace check_IMUI_TEXT_FONT_NAME { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, fontName)==120, "Check IMUI_TEXT_FONT_NAME offset"); } }
namespace { namespace check_IMUI_TEXT_SIZE { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, size)==112, "Check IMUI_TEXT_SIZE offset"); } }
namespace { namespace check_IMUI_TEXT_FONT_FLAGS { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, fontFlags)==152, "Check IMUI_TEXT_FONT_FLAGS offset"); } }
namespace { namespace check_IMUI_TEXT_RENDER_FLAGS { using lc_type=IMUIText; static_assert(__builtin_offsetof(lc_type, renderFlags)==156, "Check IMUI_TEXT_RENDER_FLAGS offset"); } }
namespace { namespace check_TEXT_ATLAS_PIXEL_HEIGHT { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, pixel_height)==36, "Check TEXT_ATLAS_PIXEL_HEIGHT offset"); } }
namespace { namespace check_TEXT_ATLAS_ALPHABET { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, alphabet)==8, "Check TEXT_ATLAS_ALPHABET offset"); } }
namespace { namespace check_CHARACTER_INFO_CODEPOINT { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, codepoint)==0, "Check CHARACTER_INFO_CODEPOINT offset"); } }
namespace { namespace check_FT_VECTOR_X { using lc_type=FT_Vector_; static_assert(__builtin_offsetof(lc_type, x)==0, "Check FT_VECTOR_X offset"); } }
namespace { namespace check_CHARACTER_INFO_ADVANCE_X { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, advance_x)==16, "Check CHARACTER_INFO_ADVANCE_X offset"); } }
namespace { namespace check_IMUI_CONTEXT_ATLASES { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, atlases)==88, "Check IMUI_CONTEXT_ATLASES offset"); } }
namespace { namespace check_CACHED_TEXT_ATLASES_NUM_ATLASES { using lc_type=CachedTextAtlases; static_assert(__builtin_offsetof(lc_type, num_atlases)==0, "Check CACHED_TEXT_ATLASES_NUM_ATLASES offset"); } }
namespace { namespace check_CACHED_TEXT_ATLASES_CACHED { using lc_type=CachedTextAtlases; static_assert(__builtin_offsetof(lc_type, cached)==8, "Check CACHED_TEXT_ATLASES_CACHED offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_ATLAS { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, atlas)==520, "Check CACHED_TEXT_ATLAS_ATLAS offset"); } }
namespace { namespace check_GL_STATE_BLEND_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check GL_STATE_BLEND_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check GL_STATE_BLEND_DST offset"); } }
namespace { namespace check_GRAPHICS_GL_SCISSOR { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, gl_scissor_)==1120, "Check GRAPHICS_GL_SCISSOR offset"); } }
namespace { namespace check_IMUI_RENDERABLE_SKIP_ASPECT_FITTING { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, skip_aspect_fitting)==8, "Check IMUI_RENDERABLE_SKIP_ASPECT_FITTING offset"); } }
namespace { namespace check_CONTEXT_WIDTH { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, width)==16, "Check CONTEXT_WIDTH offset"); } }
namespace { namespace check_CONTEXT_HEIGHT { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, height)==20, "Check CONTEXT_HEIGHT offset"); } }
namespace { namespace check_CONTEXT_X { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, x)==8, "Check CONTEXT_X offset"); } }
namespace { namespace check_CONTEXT_Y { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, y)==12, "Check CONTEXT_Y offset"); } }
namespace { namespace check_IMUI_RENDERABLE_TYPE { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, type)==64, "Check IMUI_RENDERABLE_TYPE offset"); } }
namespace { namespace check_SAMPLER_STATE_LOD_BIAS { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, lod_bias)==28, "Check SAMPLER_STATE_LOD_BIAS offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_S { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_s)==8, "Check SAMPLER_STATE_WRAP_S offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_T { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_t)==12, "Check SAMPLER_STATE_WRAP_T offset"); } }
namespace { namespace check_IMUI_CONTEXT_IMAGE_INDEX_VBO { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, image_index_vbo)==40, "Check IMUI_CONTEXT_IMAGE_INDEX_VBO offset"); } }
namespace { namespace check_IMUI_CONTEXT_IMAGE_DATA_VBO { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, image_data_vbo)==24, "Check IMUI_CONTEXT_IMAGE_DATA_VBO offset"); } }
namespace { namespace check_CHARACTER_INFO_BEARING { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, bearing)==28, "Check CHARACTER_INFO_BEARING offset"); } }
namespace { namespace check_CHARACTER_INFO_POS { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, pos)==20, "Check CHARACTER_INFO_POS offset"); } }
namespace { namespace check_TEXT_ATLAS_ATLAS_DIMS { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, atlas_dims)==0, "Check TEXT_ATLAS_ATLAS_DIMS offset"); } }
namespace { namespace check_CHARACTER_INFO_WIDTH { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, width)==8, "Check CHARACTER_INFO_WIDTH offset"); } }
namespace { namespace check_CHARACTER_INFO_HEIGHT { using lc_type=CharacterInfo; static_assert(__builtin_offsetof(lc_type, height)==12, "Check CHARACTER_INFO_HEIGHT offset"); } }
namespace { namespace check_IMUI_CONTEXT_CHARACTER_DATA_VBO { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, character_data_vbo)==56, "Check IMUI_CONTEXT_CHARACTER_DATA_VBO offset"); } }
namespace { namespace check_IMUI_CONTEXT_CHARACTER_INDEX_VBO { using lc_type=IMUIContext; static_assert(__builtin_offsetof(lc_type, character_index_vbo)==72, "Check IMUI_CONTEXT_CHARACTER_INDEX_VBO offset"); } }
namespace { namespace check_TEXT_ATLAS_TEXTURE { using lc_type=TextAtlas; static_assert(__builtin_offsetof(lc_type, texture)==32, "Check TEXT_ATLAS_TEXTURE offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_PATH { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, path)==0, "Check CACHED_TEXT_ATLAS_PATH offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_PIXEL_HEIGHT { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, pixel_height)==512, "Check CACHED_TEXT_ATLAS_PIXEL_HEIGHT offset"); } }
namespace { namespace check_CACHED_TEXT_ATLAS_FLAGS { using lc_type=CachedTextAtlas; static_assert(__builtin_offsetof(lc_type, flags)==516, "Check CACHED_TEXT_ATLAS_FLAGS offset"); } }
static_assert(std::has_virtual_destructor<IMUIText>::value, "Check IMUIText destruction");
static_assert(std::has_virtual_destructor<IMUIRenderable>::value, "Check imui_renderable delete");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IMUIRenderable *>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMUIRenderable *) == 8, "Element size for IMUIRenderable *");

static_assert(sizeof(IMUIRenderable)==72 && sizeof(IMUIImage)==120 && sizeof(IMUIText)==176, "Render queue value sizes");
static_assert(IMIURimage==1 && IMIURtext==2 && sizeof(TextureAssetRef)==16, "Render queue tags");

static_assert(sizeof(IMUIContext)==18064 && offsetof(IMUIContext,renderables)==18040);
static_assert(sizeof(CachedTextAtlas)==560 && CachedTextAtlases::kMaxAtlases==32);
static_assert(IMUIContext::kMaxCharacters==1024 && IMUIContext::kFloatsPerVert==4);
static_assert(kVBOFloat==2 && kVBOElement==1 && kVBODynamic==8 && kVBOFrame==64);
