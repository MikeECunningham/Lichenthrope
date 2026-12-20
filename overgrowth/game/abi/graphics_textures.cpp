// ABI storage, native library calls and class dispatch for Graphics/textures.
// Game logic lives in ../src/graphics/textures.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: textures.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The textures class loads, manages, and binds textures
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
#include "textures.h"

#include <Memory/allocation.h>

#include <Utility/gl_util.h>

#include <Compat/processpool.h>

#include <Graphics/reversez.h>
#include <Graphics/textures.h>
#include <Graphics/vboringcontainer.h>
#include <Graphics/shaders.h>
#include <Graphics/graphics.h>
#include <Graphics/graphics.h>
#include <Graphics/textureref.h>
#include <Graphics/ColorWheel.h>
#include <Graphics/converttexture.h>
#include <Graphics/vbocontainer.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_gl.h>

#include <Internal/datemodified.h>
#include <Internal/stopwatch.h>
#include <Internal/timer.h>
#include <Internal/integer.h>
#include <Internal/common.h>
#include <Internal/cachefile.h>
#include <Internal/profiler.h>
#include <Internal/filesystem.h>
#include <Internal/config.h>

#include <Images/texture_data.h>
#include <Images/stbimage_wrapper.h>
#include <Images/image_export.hpp>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Asset/Asset/texturedummy.h>
#include <Asset/assetmanager.h>

#include <Compat/fileio.h>
#include <Wrappers/glm.h>
#include <Logging/logdata.h>
#include <Memory/allocation.h>
#include <Utility/assert.h>
#include <Main/engine.h>

#include <imgui.h>

using namespace PhoenixTextures;

bool IsCompressedGLFormat(GLenum format);

bool GetLinearGLFormat(GLenum format);

// Overgrowth Online (GL 4.6 stage 2.1): textures are created with DSA and
// immutable storage, which takes only sized formats. Unsized ones map to what
// the driver picked for them before (the texture keeps reporting the original)

// Levels of a full mip chain (each level halves, rounding down, to 1)

// (a new GL object has GL's default parameters, and so has its sampler state)

namespace {
}  // namespace

/*
struct Texture {
int width, height, depth;
unsigned int size;        // for texture buffers
unsigned int num_slices;  // >1 only for array textures
bool cube_map;
GLuint gl_texture_id;
GLuint gl_buffer_id;      // for texture buffers
std::vector<SubTexture> sub_textures;
GLuint wrap_t, wrap_s, min_filter, mag_filter;
int ref_count;
bool no_mipmap;
bool no_reduce;
bool use_srgb;
bool no_live_update;
unsigned char flags;
GLenum internal_format;
GLenum format;
GLenum tex_target;
#ifdef TRACK_TEXTURE_REF
std::list<TextureRef*> ref_ptrs;
#endif
void Init();
};*/

const char* CStringFromGLEnum(GLenum val);


static const float _inv_gamma = 1.0f / 2.2f;
static const float float_to_byte = 255.0f;
static const float byte_to_float = 1.0f / float_to_byte;

const int kCubeMapHDRVersion = 2;

// #pragma optimize(", off)

// #pragma optimize("", on)

extern int conversion_num;
static_assert(sizeof(Textures)==1464 && alignof(Textures)==8);

// Set texture to wrap or clamp to edge

// Set minification and magnification filters

void GetCompletePath(std::string* path_utf8_ptr);

#ifdef TRACK_TEXTURE_REF
void Textures::AddRefPtr(unsigned int id, TextureRef* ref) {
    texture_mutex.lock();
    if (id != INVALID_ID && id < textures.size()) {
        textures[id].ref_ptrs.push_back(ref);
    }
    texture_mutex.unlock();
}

void Textures::RemoveRefPtr(unsigned int id, TextureRef* ref) {
    texture_mutex.lock();
    if (id != INVALID_ID && id < textures.size()) {
        textures[id].ref_ptrs.erase(
            std::find(textures[id].ref_ptrs.begin(),
                      textures[id].ref_ptrs.end(),
                      ref));
    }
    texture_mutex.unlock();
}
#endif

bool IsCompressedFile(char* path);

// Return the OpenGL id of a texture

/**
 *  @brief Returns the width multiplied with the texture reduction factor if the texture is reduced
 */

/**
 *  @brief Returns the height multiplied with the texture reduction factor if the texture is reduced
 */

/**
 *  @brief Returns the width multiplied with the texture reduction factor if the texture is reduced
 */

/**
 *  @brief Returns the height multiplied with the texture reduction factor if the texture is reduced
 */


namespace { namespace check_TEXTURE_TEX_TARGET { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, tex_target)==176, "Check TEXTURE_TEX_TARGET offset"); } }
namespace { namespace check_TEXTURE_GL_TEXTURE_ID { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, gl_texture_id)==64, "Check TEXTURE_GL_TEXTURE_ID offset"); } }
namespace { namespace check_TEXTURE_SAMPLER { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, sampler)==112, "Check TEXTURE_SAMPLER offset"); } }
namespace { namespace check_TEXTURE_GL_SAMPLER { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, gl_sampler)==148, "Check TEXTURE_GL_SAMPLER offset"); } }
namespace { namespace check_TEXTURES_TEXTURES { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, textures)==8, "Check TEXTURES_TEXTURES offset"); } }
namespace { namespace check_TEXTURE_CUBE_MAP { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, cube_map)==60, "Check TEXTURE_CUBE_MAP offset"); } }
namespace { namespace check_TEXTURE_NUM_SLICES { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, num_slices)==56, "Check TEXTURE_NUM_SLICES offset"); } }
namespace { namespace check_TEXTURE_SUB_TEXTURES { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, sub_textures)==72, "Check TEXTURE_SUB_TEXTURES offset"); } }
namespace { namespace check_SUB_TEXTURE_TEXTURE_NAME { using lc_type=SubTexture; static_assert(__builtin_offsetof(lc_type, texture_name)==8, "Check SUB_TEXTURE_TEXTURE_NAME offset"); } }
namespace { namespace check_TEXTURE_GL_BUFFER_ID { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, gl_buffer_id)==68, "Check TEXTURE_GL_BUFFER_ID offset"); } }
namespace { namespace check_TEXTURE_NAME { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, name)==8, "Check TEXTURE_NAME offset"); } }
namespace { namespace check_TEXTURE_REF_COUNT { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, ref_count)==156, "Check TEXTURE_REF_COUNT offset"); } }
namespace { namespace check_TEXTURE_SIZE { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, size)==52, "Check TEXTURE_SIZE offset"); } }
namespace { namespace check_TEXTURE_INTERNAL_FORMAT { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, internal_format)==168, "Check TEXTURE_INTERNAL_FORMAT offset"); } }
namespace { namespace check_TEXTURE_WIDTH { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, width)==40, "Check TEXTURE_WIDTH offset"); } }
namespace { namespace check_TEXTURE_HEIGHT { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, height)==44, "Check TEXTURE_HEIGHT offset"); } }
namespace { namespace check_TEXTURE_FORMAT { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, format)==172, "Check TEXTURE_FORMAT offset"); } }
namespace { namespace check_TEXTURE_WRAP_S { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, wrap_s)==100, "Check TEXTURE_WRAP_S offset"); } }
namespace { namespace check_TEXTURE_WRAP_T { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, wrap_t)==96, "Check TEXTURE_WRAP_T offset"); } }
namespace { namespace check_TEXTURE_MIN_FILTER { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, min_filter)==104, "Check TEXTURE_MIN_FILTER offset"); } }
namespace { namespace check_TEXTURE_MAG_FILTER { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, mag_filter)==108, "Check TEXTURE_MAG_FILTER offset"); } }
namespace { namespace check_TEXTURE_USE_SRGB { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, use_srgb)==162, "Check TEXTURE_USE_SRGB offset"); } }
namespace { namespace check_TEXTURE_NO_MIPMAP { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, no_mipmap)==160, "Check TEXTURE_NO_MIPMAP offset"); } }
namespace { namespace check_TEXTURES_PROCESS_POOL { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, process_pool)==0, "Check TEXTURES_PROCESS_POOL offset"); } }
namespace { namespace check_TEXTURES_TEXTURE_MUTEX { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, texture_mutex)==56, "Check TEXTURES_TEXTURE_MUTEX offset"); } }
namespace { namespace check_TEXTURES_BOUND_TEXTURE { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, bound_texture)==112, "Check TEXTURES_BOUND_TEXTURE offset"); } }
namespace { namespace check_TEXTURES_M_WRAP_T { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, m_wrap_t)==96, "Check TEXTURES_M_WRAP_T offset"); } }
namespace { namespace check_TEXTURES_M_WRAP_S { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, m_wrap_s)==100, "Check TEXTURES_M_WRAP_S offset"); } }
namespace { namespace check_TEXTURES_MIN_FILTER { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, min_filter)==104, "Check TEXTURES_MIN_FILTER offset"); } }
namespace { namespace check_TEXTURES_MAG_FILTER { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, mag_filter)==108, "Check TEXTURES_MAG_FILTER offset"); } }
namespace { namespace check_TEXTURES_ACTIVE_TEXTURE { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, active_texture)==1368, "Check TEXTURES_ACTIVE_TEXTURE offset"); } }
namespace { namespace check_TEXTURES_CONVERT_FILE_TYPE { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, convert_file_type)==1376, "Check TEXTURES_CONVERT_FILE_TYPE offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_TEXTURE_GL_SAMPLER_SCENE { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, gl_sampler_scene)==152, "Check TEXTURE_GL_SAMPLER_SCENE offset"); } }
namespace { namespace check_TEXTURE_NO_REDUCE { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, no_reduce)==161, "Check TEXTURE_NO_REDUCE offset"); } }
namespace { namespace check_TEXTURE_NO_LIVE_UPDATE { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, no_live_update)==163, "Check TEXTURE_NO_LIVE_UPDATE offset"); } }
namespace { namespace check_TEXTURE_FLAGS { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, flags)==164, "Check TEXTURE_FLAGS offset"); } }
namespace { namespace check_TEXTURE_NOTIFY_ON_DISPOSE { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, notify_on_dispose)==0, "Check TEXTURE_NOTIFY_ON_DISPOSE offset"); } }
namespace { namespace check_SUB_TEXTURE_TEXTURE_DATA { using lc_type=SubTexture; static_assert(__builtin_offsetof(lc_type, texture_data)==0, "Check SUB_TEXTURE_TEXTURE_DATA offset"); } }
namespace { namespace check_TEXTURES_FREE_SPACES { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, free_spaces)==32, "Check TEXTURES_FREE_SPACES offset"); } }
namespace { namespace check_TEXTURES_BLANK_TEXTURE_REF { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, blank_texture_ref)==1304, "Check TEXTURES_BLANK_TEXTURE_REF offset"); } }
namespace { namespace check_TEXTURES_BLANK_NORMAL_TEXTURE_REF { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, blank_normal_texture_ref)==1320, "Check TEXTURES_BLANK_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_TEXTURES_DETAIL_COLOR_TEXTURE_REF { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, detail_color_texture_ref)==1336, "Check TEXTURES_DETAIL_COLOR_TEXTURE_REF offset"); } }
namespace { namespace check_TEXTURES_DETAIL_NORMAL_TEXTURE_REF { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, detail_normal_texture_ref)==1340, "Check TEXTURES_DETAIL_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_TEXTURES_SAMPLER_CACHE { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, sampler_cache)==1408, "Check TEXTURES_SAMPLER_CACHE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<SamplerState, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==36, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SUB_TEXTURE_LOAD_NAME { using lc_type=SubTexture; static_assert(__builtin_offsetof(lc_type, load_name)==40, "Check SUB_TEXTURE_LOAD_NAME offset"); } }
namespace { namespace check_SUB_TEXTURE_ORIG_MODIFIED { using lc_type=SubTexture; static_assert(__builtin_offsetof(lc_type, orig_modified)==80, "Check SUB_TEXTURE_ORIG_MODIFIED offset"); } }
namespace { namespace check_TEXTURE_REF_ID { using lc_type=TextureRef; static_assert(__builtin_offsetof(lc_type, id)==0, "Check TEXTURE_REF_ID offset"); } }
namespace { namespace check_SAMPLER_STATE_MIN_FILTER { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, min_filter)==0, "Check SAMPLER_STATE_MIN_FILTER offset"); } }
namespace { namespace check_SAMPLER_STATE_MAG_FILTER { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, mag_filter)==4, "Check SAMPLER_STATE_MAG_FILTER offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_S { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_s)==8, "Check SAMPLER_STATE_WRAP_S offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_T { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_t)==12, "Check SAMPLER_STATE_WRAP_T offset"); } }
namespace { namespace check_SAMPLER_STATE_WRAP_R { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, wrap_r)==16, "Check SAMPLER_STATE_WRAP_R offset"); } }
namespace { namespace check_SAMPLER_STATE_COMPARE_MODE { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, compare_mode)==20, "Check SAMPLER_STATE_COMPARE_MODE offset"); } }
namespace { namespace check_SAMPLER_STATE_COMPARE_FUNC { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, compare_func)==24, "Check SAMPLER_STATE_COMPARE_FUNC offset"); } }
namespace { namespace check_SAMPLER_STATE_LOD_BIAS { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, lod_bias)==28, "Check SAMPLER_STATE_LOD_BIAS offset"); } }
namespace { namespace check_SAMPLER_STATE_MAX_ANISOTROPY { using lc_type=SamplerState; static_assert(__builtin_offsetof(lc_type, max_anisotropy)==32, "Check SAMPLER_STATE_MAX_ANISOTROPY offset"); } }
namespace { namespace check_TEXTURES_UNIT_SAMPLER { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, unit_sampler_)==1168, "Check TEXTURES_UNIT_SAMPLER offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<SamplerState, unsigned int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_TEXTURES_SCENE_LOD_BIAS { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, scene_lod_bias_)==1296, "Check TEXTURES_SCENE_LOD_BIAS offset"); } }
namespace { namespace check_TEXTURES_MIP_VIEWS { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, mip_views)==1432, "Check TEXTURES_MIP_VIEWS offset"); } }
namespace { namespace check_MIP_VIEW_PARENT { using lc_type=Textures::MipView; static_assert(__builtin_offsetof(lc_type, parent)==0, "Check MIP_VIEW_PARENT offset"); } }
namespace { namespace check_MIP_VIEW_LEVEL { using lc_type=Textures::MipView; static_assert(__builtin_offsetof(lc_type, level)==8, "Check MIP_VIEW_LEVEL offset"); } }
namespace { namespace check_MIP_VIEW_NUM_LEVELS { using lc_type=Textures::MipView; static_assert(__builtin_offsetof(lc_type, num_levels)==12, "Check MIP_VIEW_NUM_LEVELS offset"); } }
namespace { namespace check_MIP_VIEW_PARENT_GL { using lc_type=Textures::MipView; static_assert(__builtin_offsetof(lc_type, parent_gl)==4, "Check MIP_VIEW_PARENT_GL offset"); } }
namespace { namespace check_MIP_VIEW_VIEW { using lc_type=Textures::MipView; static_assert(__builtin_offsetof(lc_type, view)==16, "Check MIP_VIEW_VIEW offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_TEXTURES_DEFERRED_DELETE_TEXTURES { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, deferred_delete_textures)==1344, "Check TEXTURES_DEFERRED_DELETE_TEXTURES offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_TEXTURE_DEPTH { using lc_type=Texture; static_assert(__builtin_offsetof(lc_type, depth)==48, "Check TEXTURE_DEPTH offset"); } }
namespace { namespace check_SUB_TEXTURE_MODSOURCE { using lc_type=SubTexture; static_assert(__builtin_offsetof(lc_type, modsource)==72, "Check SUB_TEXTURE_MODSOURCE offset"); } }
namespace { namespace check_TEXTURE_ASSET_ID { using lc_type=TextureAsset; static_assert(__builtin_offsetof(lc_type, id)==56, "Check TEXTURE_ASSET_ID offset"); } }
namespace { namespace check_TEXTURES_UNIT_TEXTURE { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, unit_texture_)==240, "Check TEXTURES_UNIT_TEXTURE offset"); } }
namespace { namespace check_DIGEST_NAME { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, name)==0, "Check DIGEST_NAME offset"); } }
namespace { namespace check_DIGEST_WIDTH { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, width)==32, "Check DIGEST_WIDTH offset"); } }
namespace { namespace check_DIGEST_HEIGHT { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, height)==36, "Check DIGEST_HEIGHT offset"); } }
namespace { namespace check_DIGEST_LAYERS { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, layers)==40, "Check DIGEST_LAYERS offset"); } }
namespace { namespace check_DIGEST_FORMAT { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, format)==44, "Check DIGEST_FORMAT offset"); } }
namespace { namespace check_DIGEST_HASH { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, hash)==48, "Check DIGEST_HASH offset"); } }
namespace { namespace check_TEXTURES_FRAME_RING_TEXEL_UNIT { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, frame_ring_texel_unit_)==1456, "Check TEXTURES_FRAME_RING_TEXEL_UNIT offset"); } }
namespace { namespace check_TEXTURES_PINNED_UNIT { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, pinned_unit_)==1136, "Check TEXTURES_PINNED_UNIT offset"); } }
namespace { namespace check_TEXTURES_SCENE_SAMPLERS_BIAS { using lc_type=Textures; static_assert(__builtin_offsetof(lc_type, scene_samplers_bias_)==1300, "Check TEXTURES_SCENE_SAMPLERS_BIAS offset"); } }
static_assert(sizeof(glad_glCreateTextures) == 8, "Global layout of glad_glCreateTextures");
static_assert(
    sizeof(SamplerState)==36 &&
    __builtin_offsetof(SamplerState,min_filter)==0 &&
    sizeof(decltype(SamplerState::min_filter))==4 &&
    __builtin_offsetof(SamplerState,mag_filter)==4 &&
    sizeof(decltype(SamplerState::mag_filter))==4 &&
    __builtin_offsetof(SamplerState,wrap_s)==8 &&
    sizeof(decltype(SamplerState::wrap_s))==4 &&
    __builtin_offsetof(SamplerState,wrap_t)==12 &&
    sizeof(decltype(SamplerState::wrap_t))==4 &&
    __builtin_offsetof(SamplerState,wrap_r)==16 &&
    sizeof(decltype(SamplerState::wrap_r))==4 &&
    __builtin_offsetof(SamplerState,compare_func)==24 &&
    sizeof(decltype(SamplerState::compare_func))==4 &&
    __builtin_offsetof(SamplerState,max_anisotropy)==32 &&
    sizeof(decltype(SamplerState::max_anisotropy))==4, "Check sampler_state defaults");
static_assert(sizeof(ProcessPool)==272 && alignof(ProcessPool)<=alignof(long double), "Check ProcessPool allocation");
static_assert(sizeof(glad_glGetTextureSubImage) == 8, "Global layout of glad_glGetTextureSubImage");
static_assert(sizeof(glad_glTextureSubImage3D) == 8, "Global layout of glad_glTextureSubImage3D");
static_assert(sizeof(glad_glDeleteSamplers) == 8, "Global layout of glad_glDeleteSamplers");
static_assert(sizeof(conversion_num) == 4, "Global layout of conversion_num");
static_assert(sizeof(glad_glGenerateTextureMipmap) == 8, "Global layout of glad_glGenerateTextureMipmap");
static_assert(sizeof(glad_glTextureParameteri) == 8, "Global layout of glad_glTextureParameteri");
static_assert(sizeof(glad_glTextureParameterf) == 8, "Global layout of glad_glTextureParameterf");
static_assert(sizeof(glad_glBindSampler) == 8, "Global layout of glad_glBindSampler");
static_assert(sizeof(glad_glCreateSamplers) == 8, "Global layout of glad_glCreateSamplers");
static_assert(sizeof(glad_glSamplerParameteri) == 8, "Global layout of glad_glSamplerParameteri");
static_assert(sizeof(glad_glSamplerParameterf) == 8, "Global layout of glad_glSamplerParameterf");
static_assert(sizeof(glad_glGetTextureLevelParameteriv) == 8, "Global layout of glad_glGetTextureLevelParameteriv");
static_assert(sizeof(glad_glGenTextures) == 8, "Global layout of glad_glGenTextures");
static_assert(sizeof(glad_glTextureView) == 8, "Global layout of glad_glTextureView");
static_assert(sizeof(glad_glTextureSubImage2D) == 8, "Global layout of glad_glTextureSubImage2D");
static_assert(sizeof(glad_glCompressedTextureSubImage2D) == 8, "Global layout of glad_glCompressedTextureSubImage2D");
static_assert(sizeof(glad_glDeleteTextures) == 8, "Global layout of glad_glDeleteTextures");
static_assert(sizeof(glad_glTextureStorage3D) == 8, "Global layout of glad_glTextureStorage3D");
static_assert(sizeof(glad_glTextureStorage2D) == 8, "Global layout of glad_glTextureStorage2D");
static_assert(sizeof(glad_glCompressedTextureSubImage3D) == 8, "Global layout of glad_glCompressedTextureSubImage3D");
static_assert(sizeof(glad_glTextureStorage2DMultisample) == 8, "Global layout of glad_glTextureStorage2DMultisample");
static_assert(sizeof(glad_glGenBuffers) == 8, "Global layout of glad_glGenBuffers");
static_assert(sizeof(glad_glBufferData) == 8, "Global layout of glad_glBufferData");
static_assert(sizeof(glad_glTextureBuffer) == 8, "Global layout of glad_glTextureBuffer");
static_assert(sizeof(glad_glBindTextureUnit) == 8, "Global layout of glad_glBindTextureUnit");
static_assert(sizeof(glad_glActiveTexture) == 8, "Global layout of glad_glActiveTexture");
static_assert(sizeof(glad_glBindTexture) == 8, "Global layout of glad_glBindTexture");
static_assert(sizeof(glad_glGetTextureImage) == 8, "Global layout of glad_glGetTextureImage");
static_assert(sizeof(glad_glGetCompressedTextureImage) == 8, "Global layout of glad_glGetCompressedTextureImage");
static_assert(
    sizeof(Textures::Digest)==56 &&
    __builtin_offsetof(Textures::Digest,name)==0 &&
    std::is_same<decltype(Textures::Digest::name),std::string>::value, "Check Textures::Digest destruction");
static_assert(
    sizeof(Textures::Digest)==56 &&
    __builtin_offsetof(Textures::Digest,name)==0 &&
    sizeof(decltype(Textures::Digest::name))==32, "Check digest defaults");
static_assert(sizeof(glad_glIsTexture) == 8, "Global layout of glad_glIsTexture");
static_assert(sizeof(glad_glIsBuffer) == 8, "Global layout of glad_glIsBuffer");
static_assert(sizeof(glad_glDeleteBuffers) == 8, "Global layout of glad_glDeleteBuffers");
static_assert(sizeof(ProcessPool)==272, "Check process_pool delete");
static_assert(sizeof(glad_glMapBufferRange) == 8, "Global layout of glad_glMapBufferRange");
static_assert(sizeof(glad_glUnmapBuffer) == 8, "Global layout of glad_glUnmapBuffer");
static_assert(sizeof(glad_glBufferSubData) == 8, "Global layout of glad_glBufferSubData");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<std::pair<SamplerState, unsigned int>>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<Textures::Digest>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(SubTexture)==96, "Rust element width");
static_assert(sizeof(Texture)==184, "Rust element width");
static_assert(sizeof(Textures::Digest)==56, "Rust element width");
static_assert(sizeof(Textures::MipView)==20, "Rust element width");
static_assert(sizeof(std::pair<SamplerState, unsigned int>)==40, "Rust element width");
using LcPair0 = std::pair<SamplerState, unsigned int>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==36, "pair construction layout");

static_assert(sizeof(unsigned int)==4, "Rust element width");
static_assert(sizeof(ModID) == 4 && alignof(ModID) <= 16 &&
              std::is_trivially_copy_constructible<ModID>::value && std::is_trivially_destructible<ModID>::value);

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");
static_assert(sizeof(SamplerState) == 36 && std::is_trivially_copyable<SamplerState>::value, "Rust value assignment");

static_assert(__builtin_offsetof(TextureData, m_colorSpace) == 216 && sizeof(((TextureData*)nullptr)->m_colorSpace) == 4, "Check TEXTURE_DATA_M_COLOR_SPACE view");
